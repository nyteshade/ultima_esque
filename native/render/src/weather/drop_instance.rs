//! One drop or flake as its vertex buffer stores it.

use rules::weather::ShownDrop;
use world::wrap::nearest_wrapped_delta;

use crate::camera::Camera;
use crate::narrow::narrow;

/// One drop to draw, laid out exactly as the instance buffer stores it. The fields are the
/// attributes of `DropInput` in precipitation.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct DropInstance {
  /// Where the drop is relative to the camera's place on the map, in meters east and south,
  /// and its height in meters.
  pub place: [f32; 3],
  /// Its size as a share of its kind's width and length, 0–1: a drop nearer the eye than
  /// `rules::weather::FULL_SIZE_FROM` is drawn smaller, so none looms.
  pub size: f32,
}

impl DropInstance {
  /// Where each field goes in the shader.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32];

  /// The drops of `drops` that can be seen, each at its copy nearest `camera` on a map
  /// `map_meters` wide and deep. A drop of no size is left out.
  #[must_use]
  pub fn shown(drops: &[ShownDrop], camera: &Camera, (width, depth): (f64, f64)) -> Vec<Self> {
    drops
      .iter()
      .filter(|drop| drop.size > 0.0)
      .map(|drop| Self {
        place: [
          narrow(nearest_wrapped_delta(drop.x, camera.east_meters, width)),
          narrow(drop.y),
          narrow(nearest_wrapped_delta(drop.z, camera.south_meters, depth)),
        ],
        size: narrow(drop.size),
      })
      .collect()
  }
}
