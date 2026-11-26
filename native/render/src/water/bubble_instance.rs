//! One bubble as its vertex buffer stores it.

use rules::ShownBubble;
use world::wrap::nearest_wrapped_delta;

use crate::camera::Camera;
use crate::narrow::narrow;

/// One bubble to draw, laid out exactly as the instance buffer stores it. The fields are
/// the attributes of `BubbleInput` in bubbles.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct BubbleInstance {
  /// Middle of the bubble relative to the camera's place on the map, in meters: east, up
  /// from sea level and south.
  pub center: [f32; 3],
  /// Its radius, in meters.
  pub radius: f32,
}

impl BubbleInstance {
  /// Where each field goes in the shader. Location 0 there is the ball's corner.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![1 => Float32x3, 2 => Float32];

  /// The bubbles of `bubbles` that are in the water, each at its copy nearest `camera` on
  /// a map `map_meters` wide and deep. A bubble with no radius is left out.
  #[must_use]
  pub fn shown(bubbles: &[ShownBubble], camera: &Camera, (width, depth): (f64, f64)) -> Vec<Self> {
    bubbles
      .iter()
      .filter(|bubble| bubble.radius > 0.0)
      .map(|bubble| Self {
        center: [
          narrow(nearest_wrapped_delta(bubble.x, camera.east_meters, width)),
          narrow(bubble.y),
          narrow(nearest_wrapped_delta(bubble.z, camera.south_meters, depth)),
        ],
        radius: narrow(bubble.radius),
      })
      .collect()
  }
}
