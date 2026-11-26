//! One ring on the water as its vertex buffer stores it.

use rules::ShownRing;
use world::wrap::nearest_wrapped_delta;

use crate::camera::Camera;
use crate::narrow::narrow;

/// One ring to draw, laid out exactly as the instance buffer stores it. The fields are the
/// attributes of `RingInput` in rings.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct RingInstance {
  /// Middle of the ring relative to the camera's place on the map, in meters east and
  /// south. Its height is not kept: the shader sets each corner on the sea's surface.
  pub center: [f32; 2],
  /// Its outer radius, in meters.
  pub radius: f32,
  /// How bright it is: what it adds to each colour of the picture.
  pub glow: f32,
}

impl RingInstance {
  /// Where each field goes in the shader. Location 0 there is the ring mesh's corner.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![1 => Float32x2, 2 => Float32, 3 => Float32];

  /// The rings of `rings` that show, each at its copy nearest `camera` on a map
  /// `map_meters` wide and deep. A ring that has faded to nothing, or has no size, is left
  /// out.
  #[must_use]
  pub fn shown(rings: &[ShownRing], camera: &Camera, (width, depth): (f64, f64)) -> Vec<Self> {
    rings
      .iter()
      .filter(|ring| ring.glow > 0.0 && ring.radius > 0.0)
      .map(|ring| Self {
        center: [
          narrow(nearest_wrapped_delta(ring.x, camera.east_meters, width)),
          narrow(nearest_wrapped_delta(ring.z, camera.south_meters, depth)),
        ],
        radius: narrow(ring.radius),
        glow: narrow(ring.glow),
      })
      .collect()
  }
}
