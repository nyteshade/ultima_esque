//! One corner of a curtain of the aurora, as its vertex buffer stores it.

use rules::weather::{
  CURTAIN_HEIGHT, CURTAIN_LENGTH, CURTAIN_STRIPS, CURTAINS, curtain_fold, curtain_place,
};

use crate::narrow::narrow;

/// One corner of a curtain, laid out exactly as the vertex buffer stores it. The fields are
/// the attributes of `AuroraInput` in aurora.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct AuroraVertex {
  /// Where the corner is from the eye, in meters east, up and south: the aurora follows
  /// the eye, as aurora.js keeps its group on the camera.
  pub offset: [f32; 3],
  /// Where it is on the curtain's picture: 0 to 1 along the curtain, and 0 at its top to 1
  /// at its bottom.
  pub on_picture: [f32; 2],
  /// Which curtain it belongs to, counted from 0.
  pub curtain: u32,
}

impl AuroraVertex {
  /// Where each field goes in the shader.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Uint32];

  /// Every corner of every curtain, as a list of triangles: each curtain a flat sheet
  /// `CURTAIN_LENGTH` long and `CURTAIN_HEIGHT` tall in `CURTAIN_STRIPS` upright strips,
  /// folded toward and away from the eye along its length (`curtain_fold`), turned to lie
  /// across the line of sight and hung where `curtain_place` says. Mirrors the
  /// `PlaneGeometry` and the placing of `createAurora` in aurora.js.
  #[must_use]
  pub fn curtains() -> Vec<Self> {
    let mut corners = Vec::new();
    let strips = f64::from(CURTAIN_STRIPS);

    for (curtain, look) in (0_u32..).zip(CURTAINS.iter()) {
      let place = curtain_place(look);
      let (sin, cos) = place.turn.sin_cos();
      // The corner `strip` strips along and at the top or the bottom, folded and placed.
      let corner = |strip: u32, top: bool| {
        let along = f64::from(strip) / strips;
        let x = (along - 0.5) * CURTAIN_LENGTH;
        let y = if top { 0.5 } else { -0.5 } * CURTAIN_HEIGHT;
        let z = curtain_fold(x / CURTAIN_LENGTH, curtain);

        // Turned about the upright axis as three.js turns a mesh by `rotation.y`.
        Self {
          offset: [
            narrow(place.x + x * cos + z * sin),
            narrow(place.y + y),
            narrow(place.z - x * sin + z * cos),
          ],
          on_picture: [narrow(along), if top { 0.0 } else { 1.0 }],
          curtain,
        }
      };

      for strip in 0..CURTAIN_STRIPS {
        let [top_left, bottom_left, top_right, bottom_right] = [
          corner(strip, true),
          corner(strip, false),
          corner(strip + 1, true),
          corner(strip + 1, false),
        ];

        corners.extend([
          top_left,
          bottom_left,
          top_right,
          top_right,
          bottom_left,
          bottom_right,
        ]);
      }
    }

    corners
  }
}
