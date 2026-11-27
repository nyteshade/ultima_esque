//! One puff of chimney smoke as its vertex buffer stores it.

use world::wrap::nearest_wrapped_delta;

use super::scene_smoke::SmokePuff;
use crate::camera::Camera;
use crate::narrow::narrow;

/// One puff to draw, laid out exactly as the instance buffer stores it. The fields are the
/// attributes of `PuffInput` in smoke.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct PuffInstance {
  /// The puff's middle relative to the camera's place on the map, in meters east and
  /// south, and its height in meters.
  pub place: [f32; 3],
  /// How far across it is, in meters.
  pub size: f32,
}

impl PuffInstance {
  /// Where each field goes in the shader.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32];

  /// The puffs of `puffs`, each at its copy nearest `camera` on a map `map_meters` wide and
  /// deep, the farthest from the camera first: each is laid over what is behind it, so
  /// the nearer must come after.
  #[must_use]
  pub fn shown<'puff>(
    puffs: impl IntoIterator<Item = &'puff SmokePuff>,
    camera: &Camera,
    (width, depth): (f64, f64),
  ) -> Vec<Self> {
    let mut placed: Vec<(f64, Self)> = puffs
      .into_iter()
      .map(|puff| {
        let [east, up, south] = puff.at;
        let across = nearest_wrapped_delta(east, camera.east_meters, width);
        let along = nearest_wrapped_delta(south, camera.south_meters, depth);
        let rise = up - camera.height_meters;

        (
          across * across + rise * rise + along * along,
          Self {
            place: [narrow(across), narrow(up), narrow(along)],
            size: narrow(puff.size),
          },
        )
      })
      .collect();

    placed.sort_by(|(nearer, _), (farther, _)| farther.total_cmp(nearer));

    placed.into_iter().map(|(_, puff)| puff).collect()
  }
}
