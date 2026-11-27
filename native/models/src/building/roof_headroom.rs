//! Where a pitched roof comes down too low over a top storey's floor to stand under.

use crate::math::Vec3;
use crate::model::{Collider, ColliderShape};
use crate::number::real;

use super::building_plan::BuildingPlan;
use super::gable_frame::GableFrame;
use super::roof_timbers::RAFTER;
use super::solids::WALKER_HEIGHT;

/// The least height under a roof's timbers that is standing room, in metres: a walker's
/// own height.
pub const LEAST_HEADROOM: f64 = WALKER_HEIGHT;

/// How many strips the floor under the low part of a slope is cut into, each with the
/// roof's height over it: three follow the slope closely enough that a chest fits where
/// a chest would and a cupboard does not.
const STRIPS: usize = 3;

/// How tall each strip's outline is, in metres: the roof's own thickness and more, so it
/// stops whatever reaches it.
const STRIP_HEIGHT: f64 = 1.0;

impl BuildingPlan {
  /// The undersides of a gabled roof's slopes over the top storey's floor, where they
  /// are lower than [`LEAST_HEADROOM`]: along each eaves wall, a few strips of floor
  /// each with an outline that begins at the height of the rafters' undersides at the
  /// strip's lower (wall) side. A walker is kept out from under them; a pallet or a
  /// chest lower than the roof there stands under them. Empty where the eaves walls are
  /// a head high or the roof is not gabled.
  ///
  /// The strips are the floor the roof is low over. A walker's head is at its middle, so
  /// its middle may come to a strip's edge, not a shoulder's width short of it:
  /// [`BuildingPlan::standing_room`] grows these by nothing, and
  /// [`BuildingPlan::solids`], whose outlines a walker's whole width is kept clear of,
  /// holds them drawn back by a walker's radius.
  #[must_use]
  pub fn eaves_strips(&self) -> Vec<Collider> {
    self.eaves_strips_short_by(0.0)
  }

  /// As [`BuildingPlan::eaves_strips`], each side's strips ending `short` metres nearer
  /// the wall.
  pub(super) fn eaves_strips_short_by(&self, short: f64) -> Vec<Collider> {
    let Some(frame) = self.gable_frame() else {
      return Vec::new();
    };
    let top = self.storeys.len().saturating_sub(1);
    let floor = self.floor_level(top);
    let (slope, wall) = (frame.slope(), self.wall_thickness);
    let under = |inward: f64| self.under_rafters(&frame, inward);
    let deep = (LEAST_HEADROOM - under(0.0)) / slope - short;
    let mut strips = Vec::new();

    if deep <= 0.0 {
      return strips;
    }

    let inside = frame.half_span - wall;
    let half_length = frame.half_length - wall;

    for side in [-1.0, 1.0] {
      for strip in 0..STRIPS {
        let (near, far) = (
          deep * real(strip) / real(STRIPS),
          deep * real(strip + 1) / real(STRIPS),
        );
        let middle = frame.across * (side * (inside - f64::midpoint(near, far)));
        let along_x = frame.along == Vec3::X;
        let (half_width, half_depth) = if along_x {
          (half_length, (far - near) / 2.0)
        } else {
          ((far - near) / 2.0, half_length)
        };

        strips.push(Collider {
          x: middle.x,
          z: middle.z,
          turn: 0.0,
          shape: ColliderShape::Rect {
            half_width,
            half_depth,
          },
          base: floor + under(near),
          height: STRIP_HEIGHT,
        });
      }
    }

    strips
  }

  /// Height of a gabled roof's rafters' undersides above the top storey's floor,
  /// `inward` metres in from the inside face of an eaves wall.
  fn under_rafters(&self, frame: &GableFrame, inward: f64) -> f64 {
    let top = self.storeys.len().saturating_sub(1);
    let walls = self.storeys.get(top).copied().unwrap_or(0.0);

    walls + (inward + self.wall_thickness) * frame.slope() - RAFTER.1 / frame.pitch.cos()
  }

  /// Height above the floor of `storey` of the underside of the roof's rafters over the
  /// point (`x`, `z`), in metres; `None` where no pitched roof comes down over that
  /// storey (a lower storey, or a roof that is not gabled). What anything stood or hung
  /// in a garret must stay under, or it shows through the roof.
  #[must_use]
  pub fn roof_over(&self, storey: usize, x: f64, z: f64) -> Option<f64> {
    let frame = self.gable_frame()?;

    if storey + 1 != self.storeys.len() {
      return None;
    }

    let from_ridge = Vec3::new(x, 0.0, z).dot(frame.across).abs();
    let inward = frame.half_span - self.wall_thickness - from_ridge;

    Some(self.under_rafters(&frame, inward))
  }
}
