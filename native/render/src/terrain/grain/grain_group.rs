//! The ground's grain on the GPU.

use rules::textures::painted;

use super::detail_map::{DETAIL_MAP_CHANNELS, DETAIL_MAP_TEXELS, detail_map};
use super::rock_grain::rock_grain_pixel;
use super::soil_grain::soil_grain_pixel;
use crate::gpu::Gpu;
use crate::render_error::RenderError;
use crate::water::painted_texture;

/// A gray texel's one byte.
const GRAY_CHANNELS: usize = 1;

/// Group 2 of the pipeline that draws the ground: the map of the grass's grain, its slopes
/// and the sand's grain (`detail_map`), and the grains the browser version paints on a
/// canvas for rock and for soil, each with its smaller copies. The sampler all are read
/// through is in group 1 (`crate::water::SeaGroup`), which the foam at the shore reads the
/// grass's grain from by itself.
pub(crate) struct GrainGroup {
  /// The layout of the group, for building the pipeline.
  pub(crate) layout: wgpu::BindGroupLayout,
  /// The group itself, for drawing.
  pub(crate) bind_group: wgpu::BindGroup,
}

impl GrainGroup {
  /// Paints the three maps and makes the layout and the group.
  ///
  /// # Errors
  ///
  /// [`RenderError::TextureBytes`] if a painting is not the size its texture is.
  pub(crate) fn new(gpu: &Gpu) -> Result<Self, RenderError> {
    let device = &gpu.device;
    let gray = |label, bytes: &[u8]| {
      painted_texture(
        gpu,
        label,
        wgpu::TextureFormat::R8Unorm,
        DETAIL_MAP_TEXELS,
        GRAY_CHANNELS,
        bytes,
      )
    };
    // The three are painted side by side, each on a thread of its own, since each is a
    // million texels or more of noise. The rock's and the soil's are drawn as finely as the
    // map (`DETAIL_MAP_TEXELS`), not at the browser's 256.
    let (map, rock, soil) = std::thread::scope(|scope| {
      let rock = scope.spawn(|| painted(DETAIL_MAP_TEXELS, |u, v| [rock_grain_pixel(u, v)]));
      let soil = scope.spawn(|| painted(DETAIL_MAP_TEXELS, |u, v| [soil_grain_pixel(u, v)]));
      let map = detail_map();

      (
        map,
        rock.join().unwrap_or_default(),
        soil.join().unwrap_or_default(),
      )
    });
    let views = [
      painted_texture(
        gpu,
        "ground detail map",
        wgpu::TextureFormat::Rgba8Unorm,
        DETAIL_MAP_TEXELS,
        DETAIL_MAP_CHANNELS,
        &map,
      )?,
      gray("rock grain", &rock)?,
      gray("soil grain", &soil)?,
    ];
    let entries: Vec<wgpu::BindGroupLayoutEntry> = (0_u32..)
      .zip(&views)
      .map(|(binding, _)| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
          sample_type: wgpu::TextureSampleType::Float { filterable: true },
          view_dimension: wgpu::TextureViewDimension::D2,
          multisampled: false,
        },
        count: None,
      })
      .collect();
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("ground grain layout"),
      entries: &entries,
    });
    let bound: Vec<wgpu::BindGroupEntry<'_>> = (0_u32..)
      .zip(&views)
      .map(|(binding, view)| wgpu::BindGroupEntry {
        binding,
        resource: wgpu::BindingResource::TextureView(view),
      })
      .collect();
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("ground grain"),
      layout: &layout,
      entries: &bound,
    });

    Ok(Self { layout, bind_group })
  }
}
