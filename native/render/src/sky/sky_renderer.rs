//! The sky on the GPU.

use rules::sky::{SkyLook, star_field};
use wgpu::util::DeviceExt;

use super::sky_constants::sky_constants;
use super::sky_values::SkyValues;
use super::star_instance::StarInstance;
use crate::gpu::Gpu;
use crate::scene::{DepthBuffer, FRAME_WGSL, FrameUniform, HdrTarget, SceneAir};
use crate::shader_source::shader_module;
use crate::shadow::ShadowMaps;
use crate::srgb::SRGB_WGSL;

/// The WGSL the sky's three shaders share.
const SKY_WGSL: &str = include_str!("sky.wgsl");

/// Corners of the one triangle that covers the whole picture. Same value as
/// `COVERING_CORNERS` in sky.wgsl.
const COVERING_CORNERS: u32 = 3;

/// Corners of the quad each star is drawn as, sent as a triangle strip.
const QUAD_CORNERS: u32 = 4;

/// Adds what is drawn to what is there: for light, such as a star's.
const ADDED: wgpu::BlendState = wgpu::BlendState {
  color: wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::One,
    dst_factor: wgpu::BlendFactor::One,
    operation: wgpu::BlendOperation::Add,
  },
  alpha: wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::Zero,
    dst_factor: wgpu::BlendFactor::One,
    operation: wgpu::BlendOperation::Add,
  },
};

/// Lays what is drawn over what is there, for a colour that comes already weighed by how
/// much it hides.
const LAID_OVER: wgpu::BlendState = wgpu::BlendState {
  color: wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::One,
    dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
    operation: wgpu::BlendOperation::Add,
  },
  alpha: wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::Zero,
    dst_factor: wgpu::BlendFactor::One,
    operation: wgpu::BlendOperation::Add,
  },
};

/// Draws the sky wherever nothing nearer was drawn: the dome, then the stars added to it,
/// then the haze, the sun, the moon and the overcast laid over both.
pub(crate) struct SkyRenderer {
  /// Draws the dome.
  back: wgpu::RenderPipeline,
  /// Draws the stars.
  stars: wgpu::RenderPipeline,
  /// Draws what stands in front of them.
  front: wgpu::RenderPipeline,
  /// What the shaders are told each frame: [`SkyValues`].
  uniform: wgpu::Buffer,
  /// Group 1: the uniform.
  bind_group: wgpu::BindGroup,
  /// One [`StarInstance`] per star.
  star_instances: wgpu::Buffer,
  /// How many stars there are.
  star_count: u32,
  /// Whether the stars show at all this frame.
  stars_out: bool,
}

impl SkyRenderer {
  /// Builds the three pipelines, the uniform and the stars.
  pub(crate) fn new(gpu: &Gpu, frame: &FrameUniform) -> Self {
    let device = &gpu.device;
    let mut constants = sky_constants();

    constants.push(ShadowMaps::count_constant());

    let shader = |label, own: &str| {
      shader_module(
        device,
        label,
        &constants,
        &[FRAME_WGSL, SRGB_WGSL, SKY_WGSL, own],
      )
    };
    let uniform = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("sky uniform"),
      size: size_of::<SkyValues>() as wgpu::BufferAddress,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let sky_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("sky layout"),
      entries: &[wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer {
          ty: wgpu::BufferBindingType::Uniform,
          has_dynamic_offset: false,
          min_binding_size: None,
        },
        count: None,
      }],
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("sky"),
      layout: &sky_layout,
      entries: &[wgpu::BindGroupEntry {
        binding: 0,
        resource: uniform.as_entire_binding(),
      }],
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some("sky pipeline layout"),
      bind_group_layouts: &[Some(&frame.layout), Some(&sky_layout)],
      immediate_size: 0,
    });
    let pipeline = |label,
                    module: &wgpu::ShaderModule,
                    vertex_entry,
                    buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
                    topology,
                    blend| {
      device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
          module,
          entry_point: Some(vertex_entry),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          buffers,
        },
        fragment: Some(wgpu::FragmentState {
          module,
          entry_point: Some("fs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          targets: &[Some(wgpu::ColorTargetState {
            format: HdrTarget::FORMAT,
            blend,
            write_mask: wgpu::ColorWrites::ALL,
          })],
        }),
        // Flat shapes that face the eye either way round: nothing is culled.
        primitive: wgpu::PrimitiveState {
          topology,
          cull_mode: None,
          ..Default::default()
        },
        depth_stencil: Some(DepthBuffer::behind_everything()),
        multisample: HdrTarget::multisample(),
        multiview_mask: None,
        cache: None,
      })
    };
    let stars: Vec<StarInstance> = star_field().iter().map(StarInstance::of).collect();

    Self {
      back: pipeline(
        "sky dome pipeline",
        &shader("sky dome shader", include_str!("sky_back.wgsl")),
        "vs_whole_picture",
        &[],
        wgpu::PrimitiveTopology::TriangleList,
        None,
      ),
      stars: pipeline(
        "sky stars pipeline",
        &shader("sky stars shader", include_str!("sky_stars.wgsl")),
        "vs_main",
        &[Some(wgpu::VertexBufferLayout {
          array_stride: size_of::<StarInstance>() as wgpu::BufferAddress,
          step_mode: wgpu::VertexStepMode::Instance,
          attributes: &StarInstance::ATTRIBUTES,
        })],
        wgpu::PrimitiveTopology::TriangleStrip,
        Some(ADDED),
      ),
      front: pipeline(
        "sky front pipeline",
        &shader("sky front shader", include_str!("sky_front.wgsl")),
        "vs_whole_picture",
        &[],
        wgpu::PrimitiveTopology::TriangleList,
        Some(LAID_OVER),
      ),
      uniform,
      bind_group,
      star_instances: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("stars"),
        contents: bytemuck::cast_slice(&stars),
        usage: wgpu::BufferUsages::VERTEX,
      }),
      // 5200 stars: the count fits any integer type.
      star_count: u32::try_from(stars.len()).unwrap_or(0),
      stars_out: false,
    }
  }

  /// Sends the sky of this frame to the GPU: what `rules::sky` says shows under `air`.
  pub(crate) fn prepare(&mut self, queue: &wgpu::Queue, air: &SceneAir) {
    let look = SkyLook::of(&air.daylight, air.gray, air.air.haze);

    self.stars_out = look.stars_visible;
    queue.write_buffer(
      &self.uniform,
      0,
      bytemuck::bytes_of(&SkyValues::of(&look, &air.daylight)),
    );
  }

  /// Draws the sky into `pass`, which must already have the frame's group bound as group 0
  /// and hold the depth of everything nearer.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    pass.set_bind_group(1, &self.bind_group, &[]);
    pass.set_pipeline(&self.back);
    pass.draw(0..COVERING_CORNERS, 0..1);

    if self.stars_out && self.star_count > 0 {
      pass.set_pipeline(&self.stars);
      // `slice(..)` of a whole buffer cannot be out of bounds, and the buffer is not empty
      // when there are stars to draw.
      pass.set_vertex_buffer(0, self.star_instances.slice(..));
      pass.draw(0..QUAD_CORNERS, 0..self.star_count);
    }

    pass.set_pipeline(&self.front);
    pass.draw(0..COVERING_CORNERS, 0..1);
  }
}
