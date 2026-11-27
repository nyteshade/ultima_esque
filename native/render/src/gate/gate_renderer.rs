//! The gates at the waystones on the GPU.

use rules::waystone_gates::{GATE_HEIGHT, GATE_WIDTH};

use super::gate_instance::GateInstance;
use super::gate_oval::GateOval;
use super::oval_mesh::OvalMesh;
use crate::camera::Camera;
use crate::gpu::Gpu;
use crate::narrow::narrow;
use crate::scene::{DepthBuffer, FRAME_WGSL, FrameUniform, HdrTarget};
use crate::shader_source::{WgslConstant, shader_module};
use crate::shadow::ShadowMaps;
use crate::water::{InstanceBuffer, MeshBuffers};

/// How many ovals the instance buffer has room for to begin with: two to a gate for the
/// eight gates of one ring of `rules::waystone_gates::GATE_MONTH` stones. More in sight
/// makes more room.
const OVALS_AT_FIRST: usize = 16;

/// Draws the open gates as light: both faces of each oval, added to what is there, hidden
/// by what stands nearer and leaving the depth as it was, as the browser version's
/// material does (`AdditiveBlending`, `depthWrite: false`, `DoubleSide`).
pub(crate) struct GateRenderer {
  /// Draws the ovals.
  pipeline: wgpu::RenderPipeline,
  /// The disc every oval is drawn as.
  oval: MeshBuffers,
  /// This frame's ovals.
  ovals: InstanceBuffer,
}

impl GateRenderer {
  /// Builds the pipeline and uploads the disc.
  pub(crate) fn new(gpu: &Gpu, frame: &FrameUniform) -> Self {
    let device = &gpu.device;
    let oval = OvalMesh::build(OvalMesh::SIDES);
    let shader = shader_module(
      device,
      "gate shader",
      &[
        ShadowMaps::count_constant(),
        // The disc is one meter across, so these are its width and height in meters.
        WgslConstant::F32("GATE_WIDTH", narrow(GATE_WIDTH)),
        WgslConstant::F32("GATE_HEIGHT", narrow(GATE_HEIGHT)),
      ],
      &[FRAME_WGSL, include_str!("gates.wgsl")],
    );
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some("gate pipeline"),
      bind_group_layouts: &[Some(&frame.layout)],
      immediate_size: 0,
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
      label: Some("gate pipeline"),
      layout: Some(&layout),
      vertex: wgpu::VertexState {
        module: &shader,
        entry_point: Some("vs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        buffers: &[
          Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<[f32; 2]>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x2],
          }),
          Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<GateInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &GateInstance::ATTRIBUTES,
          }),
        ],
      },
      fragment: Some(wgpu::FragmentState {
        module: &shader,
        entry_point: Some("fs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        targets: &[Some(wgpu::ColorTargetState {
          format: HdrTarget::FORMAT,
          blend: Some(wgpu::BlendState::ADDITIVE),
          write_mask: wgpu::ColorWrites::ALL,
        })],
      }),
      primitive: wgpu::PrimitiveState {
        cull_mode: None,
        ..Default::default()
      },
      depth_stencil: Some(DepthBuffer::seen_through()),
      multisample: HdrTarget::multisample(),
      multiview_mask: None,
      cache: None,
    });

    Self {
      pipeline,
      oval: MeshBuffers::new(gpu, "gate oval", &oval.corners, &oval.indices),
      ovals: InstanceBuffer::new::<GateInstance>(gpu, "gate ovals", OVALS_AT_FIRST),
    }
  }

  /// Gets the gates ready for the next frame: places the ovals of `gates` relative to
  /// `camera` on a map `map_meters` wide and deep. Returns how many triangles they will be
  /// drawn from.
  pub(crate) fn prepare(
    &mut self,
    gpu: &Gpu,
    camera: &Camera,
    gates: &[GateOval],
    map_meters: (f64, f64),
  ) -> u64 {
    self
      .ovals
      .show(gpu, &GateInstance::shown(gates, camera, map_meters));

    u64::from(self.oval.triangles()) * u64::from(self.ovals.count())
  }

  /// Draws the gates into `pass`, which must already have the frame's group bound as
  /// group 0 and hold the depth of everything solid. With no gate open nothing is drawn.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    if self.ovals.count() == 0 {
      return;
    }

    pass.set_pipeline(&self.pipeline);
    pass.set_vertex_buffer(1, self.ovals.slice());
    self.oval.draw(pass, self.ovals.count());
  }
}
