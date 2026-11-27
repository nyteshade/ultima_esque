//! The ground kept clear before a door.

use crate::building::{BuildingPlan, DOOR_APPROACH};
use crate::math::Vec3;

use super::patch::Patch;

/// The clear ground kept in front of every building's door, in metres beyond the point
/// where someone stands before going in: room to walk up to it and for the door to be
/// seen. Same value as the second of `APRON` in the game's `site_fitter.rs`.
pub(super) const DOOR_GROUND: f64 = 1.5;

/// How wide the ground kept clear before a door is, in metres: the widest gate here
/// (3 m) and a walker's width each side. Same value as the first of `APRON` in the
/// game's `site_fitter.rs`.
pub(super) const DOOR_WIDTH_KEPT: f64 = 4.0;

/// How nearly along an axis a door must face for the ground before it to be held to
/// the width of its own wall, as the cosine's shortfall from one: only doors in the
/// straight walls of buildings standing square to the settlement.
const SQUARE_ON: f64 = 1e-6;

/// The ground kept clear before one outside door: a rectangle that begins at the
/// doorway and reaches out the way the door faces, which for a tower on a corner of a
/// wall is along the diagonal. The rule is that of `aprons_of` in the game's
/// `site_fitter.rs` (from the doorway's frame outward by the approach and
/// [`DOOR_GROUND`], [`DOOR_WIDTH_KEPT`] wide), but no wider than the door's own wall: a
/// door near the end of its wall keeps its own front clear, not its neighbour's, so
/// houses can be built wall to wall in a row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Apron {
  /// Its four corners in order round it, as (x, z) in the settlement.
  corners: [(f64, f64); 4],
}

impl Apron {
  /// The ground before each outside door of a building of `plan` standing at
  /// (`x`, `z`) turned by `turn`, whose outline there is `ground`.
  pub(super) fn all_of(
    plan: &BuildingPlan,
    ground: &Patch,
    x: f64,
    z: f64,
    turn: f64,
  ) -> Vec<Self> {
    plan
      .entrances()
      .filter_map(|opening| plan.opening_frame(opening))
      .map(|frame| {
        let reach = DOOR_APPROACH + DOOR_GROUND;
        let place = |local: Vec3| {
          let turned = Vec3::new(local.x, 0.0, local.z).turned_y(turn);

          (x + turned.x, z + turned.z)
        };
        let across = frame.x * (DOOR_WIDTH_KEPT / 2.0);
        let mut corners = [
          place(frame.origin - across),
          place(frame.origin + across),
          place(frame.origin + across + frame.z * reach),
          place(frame.origin - across + frame.z * reach),
        ];
        let out = Vec3::new(frame.z.x, 0.0, frame.z.z).turned_y(turn);

        if !plan.footprint.is_round() {
          for corner in &mut corners {
            if out.z.abs() > 1.0 - SQUARE_ON {
              corner.0 = corner.0.clamp(ground.west, ground.east);
            } else if out.x.abs() > 1.0 - SQUARE_ON {
              corner.1 = corner.1.clamp(ground.north, ground.south);
            }
          }
        }

        Self { corners }
      })
      .collect()
  }

  /// The least and greatest of the corners' places along a direction.
  fn span(corners: &[(f64, f64); 4], along: (f64, f64)) -> (f64, f64) {
    corners
      .iter()
      .map(|corner| corner.0 * along.0 + corner.1 * along.1)
      .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), at| {
        (low.min(at), high.max(at))
      })
  }

  /// True when the apron and a rectangle of ground overlap by more than `slack`
  /// metres. Two rectangles are apart exactly when their shadows are apart along one
  /// of their sides' directions (the separating axis test).
  pub(super) fn overlaps(&self, patch: &Patch, slack: f64) -> bool {
    let other = [
      (patch.west, patch.north),
      (patch.east, patch.north),
      (patch.east, patch.south),
      (patch.west, patch.south),
    ];
    let side = |from: (f64, f64), to: (f64, f64)| {
      let (x, z) = (to.0 - from.0, to.1 - from.1);
      let length = x.hypot(z);

      (length > 0.0).then(|| (x / length, z / length))
    };
    let [first, second, third, _] = self.corners;
    let axes = [
      Some((1.0, 0.0)),
      Some((0.0, 1.0)),
      side(first, second),
      side(second, third),
    ];

    axes.into_iter().flatten().all(|axis| {
      let (mine, theirs) = (Self::span(&self.corners, axis), Self::span(&other, axis));

      mine.0 < theirs.1 - slack && theirs.0 < mine.1 - slack
    })
  }
}
