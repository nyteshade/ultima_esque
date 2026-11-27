//! The view a frame's farthest-surface picture was drawn from, as the culling shader reads it.

use crate::camera::{Camera, NEAR_METERS};
use crate::narrow::narrow;

/// The view whose depth the farthest-surface picture (`HiZ`) holds, and how this frame's
/// place on the map lies from it: what a copy chosen this frame is looked for in. Laid out
/// as `Previous` in cull.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct SeenFrom {
  /// xyz: unit vector to the right of that view. w is unused.
  pub(crate) right: [f32; 4],
  /// xyz: unit vector toward the top of its picture. w is unused.
  pub(crate) up: [f32; 4],
  /// xyz: unit vector along it. w is unused.
  pub(crate) forward: [f32; 4],
  /// xyz: where its camera was, relative to its own place on the map. w is unused.
  pub(crate) position: [f32; 4],
  /// x, y: tangents of half the angles it spans across and up and down. z: the nearest
  /// distance it drew, in meters. w: 1 when the farthest-surface picture holds this view
  /// and may be read, 0 when nothing is to be culled.
  pub(crate) lens: [f32; 4],
  /// xy: how far this frame's place on the map is east and south of that view's, in
  /// meters, across the map's seams the short way. zw: the farthest-surface picture's
  /// width and height at its finest, in texels.
  pub(crate) shift_size: [f32; 4],
  /// x: how many sizes the farthest-surface picture has. y: how many copies are looked
  /// for. zw are unused.
  pub(crate) counts: [u32; 4],
}

impl SeenFrom {
  /// The view of `camera` in a picture `aspect` wide over its height, with nothing shifted
  /// and nothing to read yet.
  pub(crate) fn of(camera: &Camera, aspect: f64) -> Self {
    let padded = |[x, y, z]: [f64; 3]| [narrow(x), narrow(y), narrow(z), 0.0];
    let (across, up_and_down) = Camera::half_extents(aspect);

    Self {
      right: padded(camera.right()),
      up: padded(camera.up()),
      forward: padded(camera.forward()),
      position: [0.0, narrow(camera.height_meters), 0.0, 0.0],
      lens: [
        narrow(across),
        narrow(up_and_down),
        narrow(NEAR_METERS),
        0.0,
      ],
      shift_size: [0.0; 4],
      counts: [0; 4],
    }
  }
}
