//! The flat disc one oval of a gate is drawn as.

use std::f64::consts::TAU;

use crate::narrow::narrow;

/// A disc one meter across standing upright, ready to upload: a fan of triangles round its
/// middle. Plain data, built without a GPU. Each oval of a gate is this, made as wide and
/// as tall as the gate. The same shape as the `CircleGeometry(0.5, …)` of
/// waystone-gate-lights.js.
#[derive(Debug, Clone, PartialEq)]
pub struct OvalMesh {
  /// The corners: the middle first, then the rim, each as across and up from the middle,
  /// the rim half a meter out.
  pub corners: Vec<[f32; 2]>,
  /// The triangles, three corners each, one to a side.
  pub indices: Vec<u16>,
}

impl OvalMesh {
  /// How far the rim is from the middle: half the disc's width of one. Same value as the
  /// `0.5` of `CircleGeometry(0.5, 40)` in waystone-gate-lights.js.
  pub const RADIUS: f64 = 0.5;

  /// How many straight sides the rim of a gate's oval has. Same value as the `40` of
  /// `CircleGeometry(0.5, 40)` in waystone-gate-lights.js.
  pub const SIDES: u32 = 40;

  /// A disc with `sides` straight sides. Fewer than three sides make no disc, and so an
  /// empty mesh; so do more than a 16-bit index can name the corners of.
  #[must_use]
  pub fn build(sides: u32) -> Self {
    let mut mesh = Self {
      corners: Vec::new(),
      indices: Vec::new(),
    };
    // One corner to a side, and the middle.
    let Some(sides) = u16::try_from(sides)
      .ok()
      .filter(|sides| (3..u16::MAX).contains(sides))
    else {
      return mesh;
    };

    mesh.corners.push([0.0, 0.0]);

    for side in 0..sides {
      let (up, across) = (f64::from(side) / f64::from(sides) * TAU).sin_cos();
      // The rim's corners follow the middle, and the last side joins the first.
      let (here, next) = (side + 1, (side + 1) % sides + 1);

      mesh
        .corners
        .push([narrow(across * Self::RADIUS), narrow(up * Self::RADIUS)]);
      mesh.indices.extend([0, here, next]);
    }

    mesh
  }
}
