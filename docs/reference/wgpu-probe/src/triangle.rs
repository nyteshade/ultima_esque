//! One coloured triangle: a render pipeline and its vertex buffer.

use wgpu::util::DeviceExt;

/// One corner of the triangle, laid out exactly as the vertex buffer stores it.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
  /// Position in clip space: x and y from -1 (left, bottom) to 1 (right, top).
  position: [f32; 2],
  /// Linear RGB colour, each channel 0 to 1.
  color: [f32; 3],
}

/// Corners in the triangle.
const VERTEX_COUNT: u32 = 3;

/// How far the triangle reaches from the centre, in clip-space units where 1 is the edge of
/// the target. 0.7 leaves a border of background on every side, so a picture that is all
/// triangle or all background is recognisably wrong.
const REACH: f32 = 0.7;

/// The corners, counter-clockwise (wgpu's default front face): top in red, bottom-left in
/// green, bottom-right in blue. Three different pure colours show both that interpolation
/// works and which way up the picture is.
const VERTICES: [Vertex; VERTEX_COUNT as usize] = [
  Vertex {
    position: [0.0, REACH],
    color: [1.0, 0.0, 0.0],
  },
  Vertex {
    position: [-REACH, -REACH],
    color: [0.0, 1.0, 0.0],
  },
  Vertex {
    position: [REACH, -REACH],
    color: [0.0, 0.0, 1.0],
  },
];

/// Where each `Vertex` field goes in the shader. The location numbers must match
/// `VertexInput` in triangle.wgsl.
const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
  wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x3];

/// Bytes from one vertex to the next in the vertex buffer.
const VERTEX_STRIDE: wgpu::BufferAddress = size_of::<Vertex>() as wgpu::BufferAddress;

/// The colour the target is cleared to before the triangle is drawn: a dark blue-grey, in
/// linear RGB, opaque. Dark so the three corner colours stand out, and not black so a target
/// that was never drawn to (all zero) can be told from one that was cleared.
const CLEAR_COLOR: wgpu::Color = wgpu::Color {
  r: 0.02,
  g: 0.02,
  b: 0.05,
  a: 1.0,
};

/// Something to draw: one triangle with a colour per corner.
pub struct Triangle {
  /// The shader and fixed-function state the triangle is drawn with.
  pipeline: wgpu::RenderPipeline,
  /// The three corners, on the GPU.
  vertices: wgpu::Buffer,
}

impl Triangle {
  /// Build the pipeline and upload the corners. `target_format` is the format of the view the
  /// triangle will be drawn into; a pipeline only works with the format it was built for.
  #[must_use]
  pub fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
    let shader = device.create_shader_module(wgpu::include_wgsl!("triangle.wgsl"));

    let vertex_layout = wgpu::VertexBufferLayout {
      array_stride: VERTEX_STRIDE,
      step_mode: wgpu::VertexStepMode::Vertex,
      attributes: &ATTRIBUTES,
    };

    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
      label: Some("triangle pipeline"),
      // `None` derives the layout from the shader. Pipelines that share bind groups need an
      // explicit layout instead.
      layout: None,
      vertex: wgpu::VertexState {
        module: &shader,
        entry_point: Some("vs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        buffers: &[Some(vertex_layout)],
      },
      fragment: Some(wgpu::FragmentState {
        module: &shader,
        entry_point: Some("fs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        targets: &[Some(target_format.into())],
      }),
      primitive: wgpu::PrimitiveState::default(),
      depth_stencil: None,
      multisample: wgpu::MultisampleState::default(),
      multiview_mask: None,
      cache: None,
    });

    let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
      label: Some("triangle vertices"),
      contents: bytemuck::bytes_of(&VERTICES),
      usage: wgpu::BufferUsages::VERTEX,
    });

    Self { pipeline, vertices }
  }

  /// Clear `target` and draw the triangle into it, as one render pass. `timestamp_writes`
  /// times the pass when given (see `PassTimer`).
  pub fn draw(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
  ) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("triangle pass"),
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: target,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Clear(CLEAR_COLOR),
          store: wgpu::StoreOp::Store,
        },
      })],
      depth_stencil_attachment: None,
      timestamp_writes,
      occlusion_query_set: None,
      multiview_mask: None,
    });
    pass.set_pipeline(&self.pipeline);
    // `slice(..)` of a whole buffer cannot be out of bounds, the one case where it panics.
    pass.set_vertex_buffer(0, self.vertices.slice(..));
    pass.draw(0..VERTEX_COUNT, 0..1);
  }
}
