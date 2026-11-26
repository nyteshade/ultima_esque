//! The shadow maps on the GPU.

use glam::Mat4;
use rules::lighting::ShadowCover;

use super::shadow_cascade::ShadowCascade;
use super::shadow_cascades::CASCADE_COUNT;
use crate::narrow::narrow;
use crate::pass_timer::{FrameTiming, SpanPart, TimedPass, writes_of};
use crate::shader_source::WgslConstant;

/// The WGSL declaration of what a shadow-casting shader is told, for
/// [`crate::shader_source::shader_module`] to put ahead of each one.
pub(crate) const CASTER_WGSL: &str = include_str!("caster.wgsl");

/// Texels along one side of each shadow map: half the side of the browser version's one
/// map (`ShadowCover::MAP_SIZE`, 4096), so the four together hold as many texels as it does.
const MAP_TEXELS: u32 = 2048;

/// Depth of a shadow map where nothing was drawn: the far end, so everything is nearer the
/// sun than it and nothing is shadowed by it.
const NOTHING_CASTS: f32 = 1.0;

/// How far from a point's own place in the map its shadow is looked up, in texels: four
/// lookups half a texel out on each diagonal, each of which the GPU blends over the four
/// texels round it, so they reach one and a half texels and weigh the nine texels round
/// the point as a tent does. Same as `SHADOW_TAP_TEXELS` in lit.wgsl.
const TAP_TEXELS: f32 = 0.5;

/// A caster is pushed away from the sun by this many times its own slope across one texel.
/// A lookup reaches 1.5 texels from the point (see [`TAP_TEXELS`]) and the point may be
/// anywhere in its texel, half a texel more: over those 2 texels a surface's depth changes
/// by twice its slope, and that is what would otherwise shadow the surface with itself.
const SLOPE_BIAS: f32 = 2.0;

/// And by this many of the smallest steps the depth buffer can tell apart: one for the
/// rounding of the depth that was stored and one for the depth it is compared with.
const CONSTANT_BIAS: i32 = 2;

/// How wide the band at a map's edge is over which it hands over to the next map out (or,
/// for the largest, to no shadow at all), as a share of the way from its edge to its
/// middle. A tenth: wide enough that the change of sharpness is not seen as a line, narrow
/// enough that nine tenths of every map is used at its own sharpness.
const EDGE_SHARE: f32 = 0.1;

/// What a shadow-casting shader is told, laid out as its uniform buffer stores it. Must
/// match `Caster` in caster.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct CasterValues {
  /// Takes a point relative to the camera's place to the map's clip space.
  to_clip: [[f32; 4]; 4],
  /// The camera's place on the map, as `Frame::place`.
  place: [f32; 4],
  /// The wind as leaves feel it, as `Frame::wind`.
  wind: [f32; 4],
}

/// What a shader that reads the shadow maps is told, laid out as its uniform buffer stores
/// it. Must match `Shadows` in scene/frame.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct ShadowValues {
  /// For each map, takes a point relative to the camera's place to the map as it is read.
  to_map: [[[f32; 4]; 4]; CASCADE_COUNT],
  /// For each map, the side of one texel, in meters.
  texel_meters: [f32; CASCADE_COUNT],
}

/// The four shadow maps: one depth texture of four layers, what draws into each and what
/// reads them all.
pub(crate) struct ShadowMaps {
  /// One view per layer, for drawing into.
  layers: Vec<wgpu::TextureView>,
  /// All the layers, for reading.
  pub(crate) all_layers: wgpu::TextureView,
  /// Compares a depth with the map's: the answer is how much of the sun gets through.
  pub(crate) sampler: wgpu::Sampler,
  /// What the reading shaders are told: [`ShadowValues`].
  pub(crate) uniform: wgpu::Buffer,
  /// For each map, what its casting shaders are told: [`CasterValues`].
  caster_uniforms: Vec<wgpu::Buffer>,
  /// The layout of a casting pipeline's group 0.
  pub(crate) caster_layout: wgpu::BindGroupLayout,
  /// For each map, group 0 of its casting pipelines.
  caster_groups: Vec<wgpu::BindGroup>,
}

impl ShadowMaps {
  /// The depth format of the maps: a 32-bit float, which keeps a kilometer-long column's
  /// depths apart to a fraction of a millimeter.
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

  /// Texels along one side of each map, as a number for fitting the maps.
  pub(crate) fn map_texels() -> f64 {
    f64::from(MAP_TEXELS)
  }

  /// The constants the reading shaders need, to go ahead of their text.
  pub(crate) fn wgsl_constants() -> Vec<WgslConstant> {
    vec![
      Self::count_constant(),
      WgslConstant::F32("SHADOW_MAP_TEXELS", narrow(Self::map_texels())),
      WgslConstant::F32("SHADOW_TAP_TEXELS", TAP_TEXELS),
      WgslConstant::F32("SHADOW_EDGE_SHARE", EDGE_SHARE),
      WgslConstant::F32(
        "SHADOW_NORMAL_OFFSET_TEXELS",
        narrow(ShadowCover::NORMAL_BIAS_TEXELS),
      ),
    ]
  }

  /// The one constant scene/frame.wgsl itself needs, for a shader that reads the frame's
  /// group but not the shadow maps: how many maps the group declares.
  pub(crate) fn count_constant() -> WgslConstant {
    // Four maps: the count fits any integer type.
    WgslConstant::U32("SHADOW_MAPS", u32::try_from(CASCADE_COUNT).unwrap_or(1))
  }

  /// What a casting pipeline puts in `depth_stencil`: nearer the sun wins, and each caster
  /// is pushed a little away from the sun (see [`SLOPE_BIAS`] and [`CONSTANT_BIAS`]).
  pub(crate) fn caster_depth() -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
      format: Self::FORMAT,
      depth_write_enabled: Some(true),
      depth_compare: Some(wgpu::CompareFunction::Less),
      stencil: wgpu::StencilState::default(),
      bias: wgpu::DepthBiasState {
        constant: CONSTANT_BIAS,
        slope_scale: SLOPE_BIAS,
        clamp: 0.0,
      },
    }
  }

  /// What a casting pipeline puts in `primitive`: only the faces turned away from the sun
  /// are drawn. Such a face is never lit, so no lit surface is in a map to shadow itself,
  /// and a shadow begins exactly where the surface turns away. Every mesh here winds its
  /// triangles counter-clockwise seen from outside.
  pub(crate) fn caster_faces() -> wgpu::PrimitiveState {
    wgpu::PrimitiveState {
      front_face: wgpu::FrontFace::Ccw,
      cull_mode: Some(wgpu::Face::Front),
      ..Default::default()
    }
  }

  /// Creates the maps, their sampler and the buffers the shaders read.
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    // Four maps: the count fits any integer type.
    let layer_count = u32::try_from(CASCADE_COUNT).unwrap_or(1);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("shadow maps"),
      size: wgpu::Extent3d {
        width: MAP_TEXELS,
        height: MAP_TEXELS,
        depth_or_array_layers: layer_count,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: Self::FORMAT,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
    });
    let layers = (0..layer_count)
      .map(|layer| {
        texture.create_view(&wgpu::TextureViewDescriptor {
          label: Some("shadow map layer"),
          dimension: Some(wgpu::TextureViewDimension::D2),
          base_array_layer: layer,
          array_layer_count: Some(1),
          ..Default::default()
        })
      })
      .collect();
    let all_layers = texture.create_view(&wgpu::TextureViewDescriptor {
      label: Some("shadow maps"),
      dimension: Some(wgpu::TextureViewDimension::D2Array),
      ..Default::default()
    });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
      label: Some("shadow comparison"),
      mag_filter: wgpu::FilterMode::Linear,
      min_filter: wgpu::FilterMode::Linear,
      // A point at the same depth as the map's, or nearer the sun, is in the open.
      compare: Some(wgpu::CompareFunction::LessEqual),
      ..Default::default()
    });
    let buffer = |label, size: usize| {
      device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: size as wgpu::BufferAddress,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
      })
    };
    let caster_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("shadow caster layout"),
      entries: &[wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::VERTEX,
        ty: wgpu::BindingType::Buffer {
          ty: wgpu::BufferBindingType::Uniform,
          has_dynamic_offset: false,
          min_binding_size: None,
        },
        count: None,
      }],
    });
    let caster_uniforms: Vec<wgpu::Buffer> = (0..CASCADE_COUNT)
      .map(|_| buffer("shadow caster", size_of::<CasterValues>()))
      .collect();
    let caster_groups = caster_uniforms
      .iter()
      .map(|uniform| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
          label: Some("shadow caster"),
          layout: &caster_layout,
          entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform.as_entire_binding(),
          }],
        })
      })
      .collect();

    Self {
      layers,
      all_layers,
      sampler,
      uniform: buffer("shadow maps uniform", size_of::<ShadowValues>()),
      caster_uniforms,
      caster_layout,
      caster_groups,
    }
  }

  /// Sends this frame's four columns to the GPU, for the casting and the reading shaders,
  /// with the camera's `place` on the map and the `wind` as the frame's own shaders are told
  /// them (`FrameUniform::write`), for the casters that sway.
  pub(crate) fn write(
    &self,
    queue: &wgpu::Queue,
    cascades: &[ShadowCascade; CASCADE_COUNT],
    place: [f32; 4],
    wind: [f32; 4],
  ) {
    let values = ShadowValues {
      to_map: cascades.map(|cascade| cascade.to_map().to_cols_array_2d()),
      texel_meters: cascades.map(|cascade| narrow(cascade.texel_meters())),
    };

    queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&values));

    for (uniform, cascade) in self.caster_uniforms.iter().zip(cascades) {
      let to_clip: Mat4 = cascade.to_clip();

      queue.write_buffer(
        uniform,
        0,
        bytemuck::bytes_of(&CasterValues {
          to_clip: to_clip.to_cols_array_2d(),
          place,
          wind,
        }),
      );
    }
  }

  /// Begins the pass that draws map `cascade`, cleared to "nothing casts", with its casting
  /// group bound as group 0. `None` for a map there is not.
  pub(crate) fn begin_pass<'encoder>(
    &self,
    encoder: &'encoder mut wgpu::CommandEncoder,
    cascade: usize,
    timing: Option<&FrameTiming<'_>>,
  ) -> Option<wgpu::RenderPass<'encoder>> {
    let layer = self.layers.get(cascade)?;
    let group = self.caster_groups.get(cascade)?;
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("shadow map pass"),
      color_attachments: &[],
      depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
        view: layer,
        depth_ops: Some(wgpu::Operations {
          load: wgpu::LoadOp::Clear(NOTHING_CASTS),
          store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
      }),
      timestamp_writes: writes_of(timing, TimedPass::Shadow(cascade), SpanPart::Whole),
      occlusion_query_set: None,
      multiview_mask: None,
    });

    pass.set_bind_group(0, group, &[]);

    Some(pass)
  }
}
