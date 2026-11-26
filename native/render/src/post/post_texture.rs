//! The pictures the last steps of a frame are worked out in, and how they are bound.

/// The WGSL of the one triangle every step draws, for
/// [`crate::shader_source::shader_module`] to put ahead of each step's shader.
pub(super) const WHOLE_PICTURE_WGSL: &str = include_str!("whole_picture.wgsl");

/// Corners of that triangle. Same value as the three corners `vs_whole_picture` places.
pub(super) const COVERING_CORNERS: u32 = 3;

/// A side of a picture that is `share` of a side of `full` pixels: rounded down as three.js
/// rounds its half-size pictures, and never less than one pixel.
pub(crate) fn scaled(full: u32, share: f64) -> u32 {
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a share from 0 to 1 of a u32, rounded down, is a whole number that fits a u32"
  )]
  let side = (f64::from(full) * share).floor() as u32;

  side.max(1)
}

/// A picture to draw into in one step and read in a later one.
pub(super) fn post_texture(
  device: &wgpu::Device,
  label: &str,
  format: wgpu::TextureFormat,
  (width, height): (u32, u32),
) -> wgpu::TextureView {
  device
    .create_texture(&wgpu::TextureDescriptor {
      label: Some(label),
      size: wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
    })
    .create_view(&wgpu::TextureViewDescriptor::default())
}

/// A sampler that blends between the texels round a point and holds the edge texel's colour
/// beyond the picture's edge.
pub(super) fn post_sampler(device: &wgpu::Device) -> wgpu::Sampler {
  device.create_sampler(&wgpu::SamplerDescriptor {
    label: Some("post sampler"),
    mag_filter: wgpu::FilterMode::Linear,
    min_filter: wgpu::FilterMode::Linear,
    ..Default::default()
  })
}

/// The layout entry of a picture a fragment shader reads with a blending sampler.
pub(super) fn picture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
  wgpu::BindGroupLayoutEntry {
    binding,
    visibility: wgpu::ShaderStages::FRAGMENT,
    ty: wgpu::BindingType::Texture {
      sample_type: wgpu::TextureSampleType::Float { filterable: true },
      view_dimension: wgpu::TextureViewDimension::D2,
      multisampled: false,
    },
    count: None,
  }
}

/// The layout entry of the blending sampler.
pub(super) fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
  wgpu::BindGroupLayoutEntry {
    binding,
    visibility: wgpu::ShaderStages::FRAGMENT,
    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
    count: None,
  }
}

/// A pipeline that draws the one covering triangle with `shader`'s `fs_main` into a picture
/// of `format`, replacing what was there.
pub(super) fn covering_pipeline(
  device: &wgpu::Device,
  label: &str,
  shader: &wgpu::ShaderModule,
  layouts: &[Option<&wgpu::BindGroupLayout>],
  format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
  let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
    label: Some(label),
    bind_group_layouts: layouts,
    immediate_size: 0,
  });

  device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
    label: Some(label),
    layout: Some(&layout),
    vertex: wgpu::VertexState {
      module: shader,
      entry_point: Some("vs_whole_picture"),
      compilation_options: wgpu::PipelineCompilationOptions::default(),
      buffers: &[],
    },
    fragment: Some(wgpu::FragmentState {
      module: shader,
      entry_point: Some("fs_main"),
      compilation_options: wgpu::PipelineCompilationOptions::default(),
      targets: &[Some(format.into())],
    }),
    primitive: wgpu::PrimitiveState::default(),
    depth_stencil: None,
    multisample: wgpu::MultisampleState::default(),
    multiview_mask: None,
    cache: None,
  })
}

/// Begins a pass that draws over the whole of `target`. Nothing of what was there is kept:
/// every step here writes every pixel.
pub(super) fn covering_pass<'encoder>(
  encoder: &'encoder mut wgpu::CommandEncoder,
  label: &str,
  target: &wgpu::TextureView,
  timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
) -> wgpu::RenderPass<'encoder> {
  encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
    label: Some(label),
    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
      view: target,
      depth_slice: None,
      resolve_target: None,
      ops: wgpu::Operations {
        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
        store: wgpu::StoreOp::Store,
      },
    })],
    depth_stencil_attachment: None,
    timestamp_writes,
    occlusion_query_set: None,
    multiview_mask: None,
  })
}
