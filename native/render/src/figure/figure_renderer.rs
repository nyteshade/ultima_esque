//! The figure on the GPU.

use glam::{Mat4, Vec3};
use rules::character::JOINTS;
use wgpu::util::DeviceExt;
use world::wrap::nearest_wrapped_delta;

use super::figure_mesh::FigureMesh;
use super::figure_placement::FigurePlacement;
use super::figure_vertex::FigureVertex;
use super::joint_transforms::joint_transforms;
use crate::gpu::Gpu;
use crate::life::LifeRenderer;
use crate::narrow::narrow;
use crate::render_error::RenderError;
use crate::scene::{
  DepthBuffer, FRAME_WGSL, FrameUniform, GLOSSY_WGSL, HdrTarget, LIT_WGSL, SceneFrame, TargetShape,
  gloss_constants,
};
use crate::shader_source::{WgslConstant, shader_module};
use crate::shadow::{CASTER_WGSL, GroundSpan, ShadowMaps};

/// The WGSL declaration of the joints, which both of the figure's shaders read.
const JOINTS_WGSL: &str = include_str!("joints.wgsl");

/// Indices that draw one triangle.
const INDICES_PER_TRIANGLE: u32 = 3;

/// One joint's matrix as the uniform buffer stores it.
type JointMatrix = [[f32; 4]; 4];

/// Draws the jointed figure of the traveller, and with it everyone and everything else
/// alive (`LifeRenderer`), which a frame lists beside the avatar.
pub(crate) struct FigureRenderer {
  /// Everyone and everything else alive.
  life: LifeRenderer,
  /// The shader and fixed-function state the figure is drawn into the picture with.
  pipeline: wgpu::RenderPipeline,
  /// The same for drawing it into a shadow map.
  shadow_pipeline: wgpu::RenderPipeline,
  /// The furthest any vertex is from the joint it moves with, in meters: however the
  /// figure is posed, no part of it is further than this from one of its joints.
  reach_meters: f64,
  /// The figure's vertices.
  vertices: wgpu::Buffer,
  /// Its triangles.
  indices: wgpu::Buffer,
  /// How many indices `indices` holds.
  index_count: u32,
  /// One matrix per joint, written each frame.
  joints: wgpu::Buffer,
  /// Group 1: the joints.
  bind_group: wgpu::BindGroup,
  /// The map's width and depth, in meters, for placing the figure at its copy nearest the
  /// camera.
  map_meters: (f64, f64),
  /// Whether [`FigureRenderer::prepare`] was given a figure for this frame.
  shown: bool,
}

impl FigureRenderer {
  /// Builds the traveller's mesh, the pipeline and the joints' buffer. `map_meters` is the
  /// map's width and depth, in meters.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`] if the figure's mesh cannot be built.
  pub(crate) fn new(
    gpu: &Gpu,
    frame: &FrameUniform,
    shadows: &ShadowMaps,
    map_meters: (f64, f64),
  ) -> Result<Self, RenderError> {
    let mesh = FigureMesh::traveller()?;
    // Ten joints: the count fits any integer type.
    let joint_count = WgslConstant::U32("JOINT_COUNT", u32::try_from(JOINTS.len()).unwrap_or(1));
    let mut constants = ShadowMaps::wgsl_constants();

    constants.extend(gloss_constants());
    constants.push(joint_count.clone());

    let shader = shader_module(
      &gpu.device,
      "figure shader",
      &constants,
      &[
        FRAME_WGSL,
        LIT_WGSL,
        GLOSSY_WGSL,
        JOINTS_WGSL,
        include_str!("figure.wgsl"),
      ],
    );
    let shadow_shader = shader_module(
      &gpu.device,
      "figure shadow shader",
      &[joint_count],
      &[CASTER_WGSL, JOINTS_WGSL, include_str!("figure_shadow.wgsl")],
    );
    let joints = gpu.device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("figure joints"),
      size: (JOINTS.len() * size_of::<JointMatrix>()) as wgpu::BufferAddress,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let joints_layout = gpu
      .device
      .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("figure joints layout"),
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
    let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("figure joints"),
      layout: &joints_layout,
      entries: &[wgpu::BindGroupEntry {
        binding: 0,
        resource: joints.as_entire_binding(),
      }],
    });
    let layout = gpu
      .device
      .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("figure layout"),
        bind_group_layouts: &[Some(&frame.layout), Some(&joints_layout)],
        immediate_size: 0,
      });
    let pipeline = gpu
      .device
      .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("figure pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
          module: &shader,
          entry_point: Some("vs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          buffers: &[Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<FigureVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &FigureVertex::ATTRIBUTES,
          })],
        },
        fragment: Some(wgpu::FragmentState {
          module: &shader,
          entry_point: Some("fs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          targets: &[Some(HdrTarget::FORMAT.into())],
        }),
        // Every solid is wound counter-clockwise seen from outside, and all but the hair's
        // cap are closed, so the inside is left out.
        primitive: wgpu::PrimitiveState {
          front_face: wgpu::FrontFace::Ccw,
          cull_mode: Some(wgpu::Face::Back),
          ..Default::default()
        },
        depth_stencil: Some(DepthBuffer::nearer_wins()),
        multisample: HdrTarget::multisample(),
        multiview_mask: None,
        cache: None,
      });
    let shadow_layout = gpu
      .device
      .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("figure shadow layout"),
        bind_group_layouts: &[Some(&shadows.caster_layout), Some(&joints_layout)],
        immediate_size: 0,
      });
    let shadow_pipeline = gpu
      .device
      .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("figure shadow pipeline"),
        layout: Some(&shadow_layout),
        vertex: wgpu::VertexState {
          module: &shadow_shader,
          entry_point: Some("vs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          buffers: &[Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<FigureVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &FigureVertex::ATTRIBUTES,
          })],
        },
        fragment: None,
        primitive: ShadowMaps::caster_faces(),
        depth_stencil: Some(ShadowMaps::caster_depth()),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
      });
    let reach_meters = mesh
      .vertices
      .iter()
      .map(|vertex| f64::from(Vec3::from(vertex.position).length()))
      .fold(0.0, f64::max);
    let vertices = gpu
      .device
      .create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("figure vertices"),
        contents: bytemuck::cast_slice(&mesh.vertices),
        usage: wgpu::BufferUsages::VERTEX,
      });
    let indices = gpu
      .device
      .create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("figure indices"),
        contents: bytemuck::cast_slice(&mesh.indices),
        usage: wgpu::BufferUsages::INDEX,
      });

    Ok(Self {
      life: LifeRenderer::new(gpu, frame, shadows, map_meters)?,
      pipeline,
      shadow_pipeline,
      reach_meters,
      vertices,
      indices,
      index_count: u32::try_from(mesh.indices.len()).unwrap_or(0),
      joints,
      bind_group,
      map_meters,
      shown: false,
    })
  }

  /// Whether the last [`FigureRenderer::prepare`] was given a figure, so that there is
  /// something for [`FigureRenderer::draw`] to draw.
  pub(crate) fn is_shown(&self) -> bool {
    self.shown && self.index_count > 0
  }

  /// Gets the avatar and everyone else alive in `frame` ready for the next frame, seen in
  /// a picture of `shape`. Returns how many triangles they will be drawn from, and `span`
  /// widened to hold them: the avatar may stand above the ground when it flies.
  pub(crate) fn prepare(
    &mut self,
    gpu: &Gpu,
    frame: &SceneFrame<'_>,
    shape: TargetShape,
    span: GroundSpan,
  ) -> (u64, GroundSpan) {
    let (avatar, span) = self.prepare_avatar(gpu, frame.camera, frame.figure, span);
    let (others, span) =
      self
        .life
        .prepare(gpu, frame.camera, (shape, &frame.air.fog), frame.life, span);

    (avatar + others, span)
  }

  /// How many draws everyone alive takes this frame, the avatar's included.
  pub(crate) fn draw_count(&self) -> u32 {
    self.life.draw_count() + u32::from(self.is_shown())
  }

  /// Sets how far off each step of detail of the living is kept (`Scene::set_detail`).
  pub(crate) fn set_detail(&mut self, detail: f64) {
    self.life.set_detail(detail);
  }

  /// Gets the avatar ready for the next frame: posed and placed relative to `camera`, at
  /// its copy nearest the camera, or left out when `figure` is `None`. Returns how many
  /// triangles it will be drawn from (none when it is left out), and `span` widened to
  /// hold it.
  fn prepare_avatar(
    &mut self,
    gpu: &Gpu,
    camera: &crate::camera::Camera,
    figure: Option<&FigurePlacement>,
    span: GroundSpan,
  ) -> (u64, GroundSpan) {
    self.shown = figure.is_some();

    let Some(figure) = figure else {
      return (0, span);
    };
    let (width, depth) = self.map_meters;
    // Like the ground, the figure is given relative to the camera's place on the map, which
    // keeps single precision exact however far from the map's corner the two are.
    let placed = Mat4::from_translation(Vec3::new(
      narrow(nearest_wrapped_delta(
        figure.east_meters,
        camera.east_meters,
        width,
      )),
      narrow(figure.height_meters),
      narrow(nearest_wrapped_delta(
        figure.south_meters,
        camera.south_meters,
        depth,
      )),
    )) * Mat4::from_rotation_y(narrow(figure.heading));
    let joints: Vec<Mat4> = joint_transforms(&figure.pose)
      .iter()
      .map(|joint| placed * *joint)
      .collect();
    let matrices: Vec<JointMatrix> = joints.iter().map(Mat4::to_cols_array_2d).collect();
    // No part is further than `reach_meters` from the joint it moves with.
    let span = joints.iter().fold(span, |span, joint| {
      let height = f64::from(joint.w_axis.y);

      span.with(height - self.reach_meters, height + self.reach_meters)
    });

    gpu
      .queue
      .write_buffer(&self.joints, 0, bytemuck::cast_slice(&matrices));

    (u64::from(self.index_count / INDICES_PER_TRIANGLE), span)
  }

  /// Sets the figure's buffers and draws it with whichever pipeline is already set.
  fn draw_mesh(&self, pass: &mut wgpu::RenderPass<'_>) {
    pass.set_bind_group(1, &self.bind_group, &[]);
    // `slice(..)` of a whole buffer cannot be out of bounds, and neither buffer is empty
    // when there are indices to draw.
    pass.set_vertex_buffer(0, self.vertices.slice(..));
    pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
    pass.draw_indexed(0..self.index_count, 0, 0..1);
  }

  /// Draws the figure, if there is one this frame, into `pass`, which must be a shadow
  /// map's own pass (`ShadowMaps::begin_pass`).
  pub(crate) fn draw_caster(&self, pass: &mut wgpu::RenderPass<'_>) {
    self.life.draw_casters(pass);

    if !self.is_shown() {
      return;
    }

    pass.set_pipeline(&self.shadow_pipeline);
    self.draw_mesh(pass);
  }

  /// Draws the figure, if the last [`FigureRenderer::prepare`] was given one, into `pass`,
  /// which must already have the frame's group bound as group 0.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    self.life.draw(pass);

    if !self.is_shown() {
      return;
    }

    pass.set_pipeline(&self.pipeline);
    self.draw_mesh(pass);
  }
}
