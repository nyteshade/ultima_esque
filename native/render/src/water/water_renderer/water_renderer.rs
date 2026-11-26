//! The water on the GPU: the surface, a diver's bubbles and the rings on the water.

use rules::{BUBBLE_COUNT, RING_BAND, RING_COUNT, RING_SIDES};

use super::mesh_buffers::MeshBuffers;
use super::pipelines::{bubble_pipeline, ring_pipeline, surface_pipeline};
use crate::camera::Camera;
use crate::gpu::Gpu;
use crate::render_error::RenderError;
use crate::scene::{FrameUniform, SceneWater};
use crate::water::bubble_instance::BubbleInstance;
use crate::water::bubble_mesh::BubbleMesh;
use crate::water::instance_buffer::InstanceBuffer;
use crate::water::ring_instance::RingInstance;
use crate::water::ring_mesh::RingMesh;
use crate::water::sea_figures::SeaFigures;
use crate::water::sea_group::SeaGroup;
use crate::water::water_mesh::WaterMesh;

/// Draws everything of the water that is see-through, in the order the browser version
/// draws it: the bubbles, then the surface over them, then the rings added on top.
///
/// The surface is one flat grid a little wider than the view, set down each frame at the
/// corner of its own cells nearest the camera and lifted by the swell and the tide in its
/// shader. Nothing here writes depth: the seabed stays the surface the soft shadow is
/// worked out from, as in the browser.
pub(crate) struct WaterRenderer {
  /// Draws the surface.
  surface_pipeline: wgpu::RenderPipeline,
  /// Draws the bubbles.
  bubble_pipeline: wgpu::RenderPipeline,
  /// Draws the rings.
  ring_pipeline: wgpu::RenderPipeline,
  /// The grid the surface is drawn as.
  surface: MeshBuffers,
  /// The ball every bubble is drawn as.
  bubble: MeshBuffers,
  /// The band every ring is drawn as.
  ring: MeshBuffers,
  /// This frame's bubbles.
  bubbles: InstanceBuffer,
  /// This frame's rings.
  rings: InstanceBuffer,
}

impl WaterRenderer {
  /// Builds the three pipelines and uploads the three meshes for the sea `figures`
  /// describes.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`] if the surface's grid has more corners than its
  /// indices can name.
  pub(crate) fn new(
    gpu: &Gpu,
    frame: &FrameUniform,
    sea: &SeaGroup,
    figures: &SeaFigures,
  ) -> Result<Self, RenderError> {
    let device = &gpu.device;
    let surface = WaterMesh::build(&figures.grid)?;
    let bubble = BubbleMesh::build();
    let ring = RingMesh::build(RING_BAND, RING_SIDES);

    Ok(Self {
      surface_pipeline: surface_pipeline(device, frame, sea, figures),
      bubble_pipeline: bubble_pipeline(device, frame),
      ring_pipeline: ring_pipeline(device, frame, sea, figures),
      surface: MeshBuffers::new(gpu, "water surface", &surface.corners, &surface.indices),
      bubble: MeshBuffers::new(gpu, "bubble", &bubble.corners, &bubble.indices),
      ring: MeshBuffers::new(gpu, "ring", &ring.corners, &ring.indices),
      // Room for as many as the rules ever show at once; more makes more room.
      bubbles: InstanceBuffer::new::<BubbleInstance>(gpu, "bubbles", BUBBLE_COUNT),
      rings: InstanceBuffer::new::<RingInstance>(gpu, "rings", RING_COUNT),
    })
  }

  /// Gets the water ready for the next frame: places the rings and the bubbles of `water`
  /// relative to `camera`. Returns how many triangles the water will be drawn from.
  pub(crate) fn prepare(
    &mut self,
    gpu: &Gpu,
    figures: &SeaFigures,
    camera: &Camera,
    water: &SceneWater<'_>,
  ) -> u64 {
    self.bubbles.show(
      gpu,
      &BubbleInstance::shown(water.bubbles, camera, figures.map_meters),
    );
    self.rings.show(
      gpu,
      &RingInstance::shown(water.rings, camera, figures.map_meters),
    );

    u64::from(self.surface.triangles())
      + u64::from(self.bubble.triangles()) * u64::from(self.bubbles.count())
      + u64::from(self.ring.triangles()) * u64::from(self.rings.count())
  }

  /// Draws the water into `pass`, which must already have the frame's group bound as
  /// group 0 and hold the depth of the ground and the avatar.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, sea: &SeaGroup) {
    if self.bubbles.count() > 0 {
      pass.set_pipeline(&self.bubble_pipeline);
      pass.set_vertex_buffer(1, self.bubbles.slice());
      self.bubble.draw(pass, self.bubbles.count());
    }

    pass.set_pipeline(&self.surface_pipeline);
    pass.set_bind_group(1, &sea.bind_group, &[]);
    self.surface.draw(pass, 1);

    // The rings read the sea's group too, which the surface has just bound.
    if self.rings.count() > 0 {
      pass.set_pipeline(&self.ring_pipeline);
      pass.set_vertex_buffer(1, self.rings.slice());
      self.ring.draw(pass, self.rings.count());
    }
  }
}
