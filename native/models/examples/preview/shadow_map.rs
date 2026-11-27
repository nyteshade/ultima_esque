//! What the sun can see: the depth of the scene from the sun's side, to shadow by.

use models::Vec3;

use crate::camera::Camera;
use crate::scan::scan;
use crate::scene::{Kind, Scene};

/// Side of the shadow map, in cells. At 4096 a 120 m town has a cell every 3 cm, finer
/// than a pixel of the picture shows of it.
const MAP_SIDE: usize = 4096;

/// The most cells to the metre the map is drawn at: a small model does not need more
/// than a cell a millimetre.
const MOST_CELLS_PER_METRE: f64 = 1000.0;

/// How far a point is lifted off its surface before it is looked up, in cells of the
/// map: a cell and a half, so a surface does not shadow itself through the map's own
/// rounding.
const LIFT_CELLS: f64 = 1.5;

/// How much nearer the sun something must be than a point to shadow it, in cells of the
/// map: the same rounding, along the sun's ray.
const DEPTH_SLACK_CELLS: f64 = 2.0;

/// How many cells each side of a point are averaged, to soften the shadow's edge: one
/// each side makes a 3 by 3 patch.
const SOFTEN_CELLS: isize = 1;

/// The scene's depth seen from the sun.
pub(crate) struct ShadowMap {
  /// The sun's own flat camera.
  camera: Camera,
  /// Depth of the nearest thing to the sun in each cell; infinite where there is none.
  depth: Vec<f64>,
}

impl ShadowMap {
  /// The map of `scene` lit from `toward_sun`, with everything above `cut` left out as
  /// the picture leaves it out.
  pub(crate) fn cast(scene: &Scene, toward_sun: Vec3, cut: f64) -> Self {
    let into = -toward_sun;
    let right = into.any_square();
    let camera = Camera::fitted(
      (right, right.cross(into), into),
      scene.box_corners(cut),
      (MAP_SIDE, MAP_SIDE),
      1.0,
      MOST_CELLS_PER_METRE,
    )
    .cut_at(cut);
    let mut depth = vec![f64::INFINITY; MAP_SIDE * MAP_SIDE];

    for face in scene.faces.iter().filter(|face| face.kind != Kind::Ground) {
      scan(&camera, face.corners, |at, seen, shares| {
        let height = face.corners[0].y * shares[0]
          + face.corners[1].y * shares[1]
          + face.corners[2].y * shares[2];

        if height <= cut && seen < depth[at] {
          depth[at] = seen;
        }
      });
    }

    Self { camera, depth }
  }

  /// The share of the sun that reaches a point whose surface faces `normal`: 1 in full
  /// sun, 0 in shadow, between at a shadow's edge. A point outside the map is in sun.
  pub(crate) fn sun_share(&self, point: Vec3, normal: Vec3) -> f64 {
    let cell = 1.0 / self.camera.scale().max(f64::MIN_POSITIVE);
    let Some((at, seen)) = self.camera.spot(point + normal * (cell * LIFT_CELLS)) else {
      return 1.0;
    };
    let (row, column) = (at / MAP_SIDE, at % MAP_SIDE);
    let (mut lit, mut all) = (0.0, 0.0);

    for down in -SOFTEN_CELLS..=SOFTEN_CELLS {
      for across in -SOFTEN_CELLS..=SOFTEN_CELLS {
        let (Some(row), Some(column)) = (
          row.checked_add_signed(down).filter(|&row| row < MAP_SIDE),
          column
            .checked_add_signed(across)
            .filter(|&column| column < MAP_SIDE),
        ) else {
          continue;
        };

        all += 1.0;

        if self.depth[row * MAP_SIDE + column] >= seen - cell * DEPTH_SLACK_CELLS {
          lit += 1.0;
        }
      }
    }

    if all == 0.0 { 1.0 } else { lit / all }
  }
}
