//! How one person of a plan is keeping their day.

use crate::interiors::furnishing::Point;

/// One of the people a plan puts in a place, as they are now. Mirrors the `ResidentDay`
/// typedef in `renderer/interiors/resident-days.js`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResidentDay {
  /// Where they stand or sit, along x, in meters.
  pub x: f64,
  /// Where they stand or sit, along z, in meters.
  pub z: f64,
  /// Their post.
  pub trade: Option<&'static str>,
  /// Height of the seat they sit on, in meters; `None` for someone standing. A sitter
  /// is drawn `sitting`, with the figure placed for a seat of this height.
  pub seat: Option<f64>,
  /// True while they are somewhere else.
  pub away: bool,
  /// True while they are in bed.
  pub asleep: bool,
  /// True while they are drawn lying in their bed, at [`ResidentDay::bed_at`], flat on
  /// their back with their head toward -z.
  pub lying: bool,
  /// Where they lie while `lying`, in meters; `None` for someone with no bed.
  pub bed_at: Option<Point>,
  /// Which way they face, in radians about the vertical axis.
  pub facing: f64,
  /// Half the width of floor they block now, in meters: their girth, or a negative size
  /// that can't be hit while they are away or abed.
  pub hw: f64,
  /// Which way they face when left alone, in radians.
  pub(super) home: f64,
  /// The hours between which they are here at all.
  pub(super) hours: Option<(f64, f64)>,
  /// Half the width of floor they take up when they are there, in meters.
  pub(super) girth: f64,
  /// Which of the plan's colliders is theirs, counted among the items that have one.
  pub(super) collider: Option<usize>,
}
