//! The grain of every surface on the GPU.

use models::Surface;

use super::surface_grain::{GRAIN_CHANNELS, GRAIN_TEXELS, grain_picture};
use crate::gpu::Gpu;
use crate::render_error::RenderError;
use crate::water::mip_chain;

/// How many times finer a surface seen at a slant is read along its long direction. A
/// wall seen along a street is stretched four or more times one way on screen; without
/// this its courses blur to gray a few meters off. Four keeps them to about 15 degrees
/// from edge-on at a quarter of the cost of the sixteen a GPU allows.
const SLANT_SAMPLES: u16 = 4;

/// Group 1 of the pipelines that draw things into the picture: one layer of grain for
/// each `models::Surface`, at the surface's own number, and what reads them.
pub(crate) struct GrainGroup {
  /// The layout of the group, for building pipelines.
  pub(crate) layout: wgpu::BindGroupLayout,
  /// The group itself, for drawing.
  pub(crate) bind_group: wgpu::BindGroup,
}

impl GrainGroup {
  /// Paints every surface's grain and uploads it, with every smaller copy.
  ///
  /// # Errors
  ///
  /// [`RenderError::TextureBytes`] if a picture is not the size it was painted for.
  pub(crate) fn new(gpu: &Gpu) -> Result<Self, RenderError> {
    let device = &gpu.device;
    // Sixteen surfaces.
    let layers = u32::try_from(Surface::ALL.len()).unwrap_or(1);
    let pictures: Vec<Vec<Vec<u8>>> = Surface::ALL
      .iter()
      .map(|surface| mip_chain(GRAIN_TEXELS, GRAIN_CHANNELS, &grain_picture(*surface)))
      .collect::<Result<_, _>>()?;
    let level_count = pictures
      .first()
      .map_or(1, |levels| u32::try_from(levels.len()).unwrap_or(1));
    let texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("surface grain"),
      size: wgpu::Extent3d {
        width: GRAIN_TEXELS,
        height: GRAIN_TEXELS,
        depth_or_array_layers: layers,
      },
      mip_level_count: level_count,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Rgba8Unorm,
      usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
      view_formats: &[],
    });
    let channels = u32::try_from(GRAIN_CHANNELS).unwrap_or(u32::MAX);

    for (layer, levels) in (0_u32..).zip(&pictures) {
      for (level, bytes) in (0_u32..).zip(levels) {
        // Each level is half the side of the one before, as `mip_chain` makes them.
        let side = GRAIN_TEXELS.checked_shr(level).unwrap_or(0).max(1);

        // Bytes that do not fill the level are refused by wgpu and reported, not raised.
        gpu.queue.write_texture(
          wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: level,
            origin: wgpu::Origin3d {
              x: 0,
              y: 0,
              z: layer,
            },
            aspect: wgpu::TextureAspect::All,
          },
          bytes,
          wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(side.saturating_mul(channels)),
            rows_per_image: Some(side),
          },
          wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
          },
        );
      }
    }

    let view = texture.create_view(&wgpu::TextureViewDescriptor {
      label: Some("surface grain"),
      dimension: Some(wgpu::TextureViewDimension::D2Array),
      ..Default::default()
    });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
      label: Some("surface grain"),
      // Every picture repeats over its surface.
      address_mode_u: wgpu::AddressMode::Repeat,
      address_mode_v: wgpu::AddressMode::Repeat,
      mag_filter: wgpu::FilterMode::Linear,
      min_filter: wgpu::FilterMode::Linear,
      mipmap_filter: wgpu::MipmapFilterMode::Linear,
      anisotropy_clamp: SLANT_SAMPLES,
      ..Default::default()
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("surface grain layout"),
      entries: &[
        wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2Array,
            multisampled: false,
          },
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 1,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
          count: None,
        },
      ],
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("surface grain"),
      layout: &layout,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: wgpu::BindingResource::TextureView(&view),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: wgpu::BindingResource::Sampler(&sampler),
        },
      ],
    });

    Ok(Self { layout, bind_group })
  }
}
