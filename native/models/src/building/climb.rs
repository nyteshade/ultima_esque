//! A way up from one storey to the next, as whoever walks it needs it.

use crate::math::Vec3;
use crate::model::Collider;

use super::stairwell::Stairwell;

/// What kind of way up a [`Climb`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClimbKind {
  /// A straight stair: walked, a tread at a time.
  Stair,
  /// A stair winding up the inside of a round tower's wall: walked, a tread at a time.
  Spiral,
  /// A ladder to a loft: too steep to walk. Whoever climbs it is carried along its
  /// line, hands and feet on the rungs.
  Ladder,
}

/// One way up from a storey to the next: everything a walker needs to climb it.
///
/// A stair's `treads` are solid up to each tread's top, so a walker who steps onto
/// anything knee-high climbs it by walking: on each tread the
/// next two are within a knee of its feet. Its `guards` are its balustrade and the
/// rail round the hole in the floor above. Both are already among
/// [`BuildingPlan::solids`]; they are listed here for whoever needs a stair's own.
///
/// [`BuildingPlan::solids`]: super::BuildingPlan::solids
#[derive(Debug, Clone, PartialEq)]
pub struct Climb {
  /// What kind of way up it is.
  pub kind: ClimbKind,
  /// The storey it climbs from; it arrives on the next.
  pub from_storey: usize,
  /// How many steps or rungs it has.
  pub steps: usize,
  /// The rise of each, in metres.
  pub rise: f64,
  /// The going of each along the walking line, in metres.
  pub going: f64,
  /// How wide it is between its strings or between the wall and its rail, in metres.
  pub width: f64,
  /// The line a walker follows, in the building's own space: the landing at its foot
  /// (on the lower floor), the middle of each tread in turn (at the tread's height),
  /// and the landing at its head (on the upper floor).
  pub line: Vec<Vec3>,
  /// Each tread, lowest first: a straight stair's as a solid from the lower floor up to
  /// the tread's top; a winding stair's as the slab it is, open beneath.
  pub treads: Vec<Collider>,
  /// Its balustrade, and the guard round its hole in the floor above.
  pub guards: Vec<Collider>,
  /// The hole it comes up through, in the floor of the storey it arrives at.
  pub well: Stairwell,
}

impl Climb {
  /// Height of the walking line above the ground at `share` of the way along it, 0 at
  /// the foot's landing and 1 at the head's; with it, where that is on the floor, as
  /// (x, z). For carrying a climber up a ladder.
  #[must_use]
  pub fn along(&self, share: f64) -> Vec3 {
    let lengths: Vec<f64> = self
      .line
      .windows(2)
      .map(|pair| {
        let step = pair[1] - pair[0];

        step.x.hypot(step.z)
      })
      .collect();
    let whole: f64 = lengths.iter().sum();
    let mut left = share.clamp(0.0, 1.0) * whole;

    for (pair, length) in self.line.windows(2).zip(&lengths) {
      if left <= *length && *length > 0.0 {
        return pair[0].lerp(pair[1], left / length);
      }

      left -= length;
    }

    self.line.last().copied().unwrap_or(Vec3::ZERO)
  }
}
