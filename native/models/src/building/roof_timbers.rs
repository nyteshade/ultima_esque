//! The carpentry of a gabled roof: rafters, purlins, a ridge piece, wall plates, barge
//! boards and the trusses that carry them.

use crate::mesh::{Mesh, Shading};
use crate::number::{nearest, real, whole};

use super::building_plan::BuildingPlan;
use super::gable_frame::GableFrame;
use super::lay::Grained;
use super::stairwell::STAIR_HEADROOM;

/// Spacing of the pairs of common rafters, in metres: 18 inches, usual from the middle
/// ages to now.
const RAFTER_SPACING: f64 = 0.45;

/// Width and depth of a common rafter, in metres: a 4-by-5-inch timber.
pub(super) const RAFTER: (f64, f64) = (0.1, 0.12);

/// Side of a wall plate, the timber along the top of the wall the rafters sit on, in
/// metres.
const PLATE: f64 = 0.12;

/// Width and depth of a purlin, in metres: 6 by 8 inches.
const PURLIN: (f64, f64) = (0.15, 0.2);

/// The longest a rafter runs between supports, in metres, measured level: about 7 feet,
/// which is where a 5-inch rafter under tile begins to sag.
const PURLIN_SPACING: f64 = 2.2;

/// Width and depth of the ridge piece, in metres.
const RIDGE_PIECE: (f64, f64) = (0.1, 0.2);

/// Thickness and depth of a barge board, in metres: the board that covers the roof's
/// edge at a gable.
const BARGEBOARD: (f64, f64) = (0.04, 0.22);

/// Spacing of the trusses along the building, in metres: a bay of 10 feet. Same value as
/// the roof beams in `renderer/interiors/room-shell.js`.
const TRUSS_SPACING: f64 = 3.0;

/// Side of a tie beam or a collar, in metres: an 8-inch timber.
const TIE_BEAM: f64 = 0.2;

/// Width and depth of a truss's principal rafter, in metres.
const PRINCIPAL: (f64, f64) = (0.15, 0.25);

/// Side of a king post, in metres.
const KING_POST: f64 = 0.15;

/// The least half-span a roof must have for its trusses to have king posts and struts,
/// in metres: a cottage's 16-foot span is carried by ties and rafters alone.
const KING_FROM: f64 = 3.2;

/// Depth of a strut, in metres, measured plumb.
const STRUT: f64 = 0.14;

/// Where along a collar's or tie's half a strut meets the principal, as a share.
const STRUT_SHARE: f64 = 0.55;

/// The lowest a collar is lifted, as a share of the roof's rise: a collar is set a
/// third of the way up the rafters, where it still ties them.
const COLLAR_SHARE: f64 = 1.0 / 3.0;

/// The least height of the eaves above the top storey's floor for arched braces under
/// the tie beams, in metres: their feet stand 1.2 m below the plate and must clear a
/// head and the furniture against the wall.
const BRACED_FROM: f64 = 4.0;

/// How far down the wall and along the tie beam an arched brace reaches, in metres.
const BRACE_REACH: f64 = 1.2;

/// Depth of an arched brace, in metres.
const BRACE: f64 = 0.2;

impl BuildingPlan {
  /// How far above the eaves the tops of a gabled roof's tie beams are, in metres. A tie
  /// beam lies across the tops of the walls. Where the top storey's walls are lower than
  /// a stair's headroom (a garret behind knee walls) a tie there would cross the room at
  /// chest height, so it is lifted to a collar: at least a third of the way up the
  /// rafters, and high enough to leave that headroom under it.
  pub(super) fn tie_lift(&self, rise: f64) -> f64 {
    let top = self.storeys.last().copied().unwrap_or(0.0);

    if top >= STAIR_HEADROOM {
      0.0
    } else {
      (rise * COLLAR_SHARE).max(STAIR_HEADROOM + TIE_BEAM - top)
    }
  }

  /// The timbers of a gabled roof: common rafters at their real spacing with their feet
  /// showing under the eaves, purlins and a ridge piece whose ends show under the
  /// verges, wall plates, a truss every bay and, with `barges`, barge boards. The
  /// rafters' feet are cut `cut` metres short of the eaves' edge, so the covering
  /// oversails them.
  pub(super) fn gable_timbers(&self, frame: &GableFrame, barges: bool, cut: f64, mesh: &mut Mesh) {
    let mut timbers = Grained::new();
    // Each timber is a bar of the frame, grained the way it runs.
    let mut bar = |outline: &[(f64, f64)], from: f64, to: f64| {
      timbers.put(
        &frame.bar(outline, from, to),
        frame.way_of(outline, from, to),
      );
    };
    let inside = frame.half_length - self.wall_thickness;
    let span = frame.half_span - self.wall_thickness;
    let plumb = |depth: f64| depth / frame.pitch.cos();
    // A timber lying under the slope between two places across, `below` the rafters'
    // tops and `depth` deep (both plumb), for each side of the ridge.
    let sloped = |from: f64, to: f64, below: f64, depth: f64, side: f64| {
      [
        (side * from, frame.under(from) - below),
        (side * to, frame.under(to) - below),
        (side * to, frame.under(to) - below - depth),
        (side * from, frame.under(from) - below - depth),
      ]
    };
    let pairs = nearest(inside * 2.0 / RAFTER_SPACING).max(1);
    let foot = frame.reach() - cut;

    for pair in 0..pairs {
      let middle = -inside + inside * 2.0 * (real(pair) + 0.5) / real(pairs);

      for side in [-1.0, 1.0] {
        bar(
          &sloped(0.0, foot, 0.0, plumb(RAFTER.1), side),
          middle - RAFTER.0 / 2.0,
          middle + RAFTER.0 / 2.0,
        );
      }
    }

    let ends = frame.half_roof() - BARGEBOARD.0;
    let purlins = whole(span / PURLIN_SPACING);
    let under = plumb(RAFTER.1);

    for side in [-1.0, 1.0] {
      for purlin in 1..=purlins {
        let across = span * real(purlin) / real(purlins + 1);
        let (near, far) = (across - PURLIN.0 / 2.0, across + PURLIN.0 / 2.0);

        bar(&sloped(near, far, under, PURLIN.1, side), -ends, ends);
      }

      let (inner, outer) = (side * span, side * (span + PLATE));

      bar(
        &[(inner, 0.0), (outer, 0.0), (outer, PLATE), (inner, PLATE)],
        -inside,
        inside,
      );
    }

    let (half, top) = (RIDGE_PIECE.0 / 2.0, frame.under(RIDGE_PIECE.0 / 2.0));

    bar(
      &[
        (-half, top - RIDGE_PIECE.1),
        (half, top - RIDGE_PIECE.1),
        (half, top),
        (-half, top),
      ],
      -ends,
      ends,
    );

    if barges {
      for end in [-1.0, 1.0] {
        let (near, far) = (end * ends, end * frame.half_roof());

        for side in [-1.0, 1.0] {
          bar(
            &sloped(0.0, frame.reach(), 0.0, BARGEBOARD.1, side),
            near.min(far),
            near.max(far),
          );
        }
      }
    }

    self.trusses(frame, &mut timbers);
    timbers.paint(mesh, &self.materials.timber, Shading::Flat);
  }

  /// A truss every bay: a tie beam across the walls (or a collar, see
  /// [`BuildingPlan::tie_lift`]), a principal rafter each side, and on wider roofs a
  /// king post with two struts; under the ties of a tall hall, arched braces down to the
  /// walls.
  fn trusses(&self, frame: &GableFrame, timbers: &mut Grained) {
    let inside = frame.half_length - self.wall_thickness;
    let span = frame.half_span - self.wall_thickness;
    let lift = self.tie_lift(frame.rise());
    let plumb = PRINCIPAL.1 / frame.pitch.cos();
    // A collar reaches from principal to principal; a tie from wall to wall.
    let reach = if lift > 0.0 {
      (frame.rise() - lift) / frame.slope()
    } else {
      span + PLATE
    };
    let top_storey = self.storeys.last().copied().unwrap_or(0.0);
    let count = nearest(inside * 2.0 / TRUSS_SPACING).max(1);

    for truss in 0..count {
      let middle = -inside + inside * 2.0 * (real(truss) + 0.5) / real(count);
      let mut bar = |outline: &[(f64, f64)], width: f64| {
        let (from, to) = (middle - width / 2.0, middle + width / 2.0);

        timbers.put(
          &frame.bar(outline, from, to),
          frame.way_of(outline, from, to),
        );
      };

      bar(
        &[
          (-reach, lift - TIE_BEAM),
          (reach, lift - TIE_BEAM),
          (reach, lift),
          (-reach, lift),
        ],
        TIE_BEAM,
      );

      for side in [-1.0, 1.0] {
        bar(
          &[
            (0.0, frame.under(0.0)),
            (side * span, frame.under(span)),
            (side * span, frame.under(span) - plumb),
            (0.0, frame.under(0.0) - plumb),
          ],
          PRINCIPAL.0,
        );

        if frame.half_span >= KING_FROM {
          let (near, far) = (KING_POST / 2.0, reach * STRUT_SHARE);
          let head = frame.under(far) - plumb;

          bar(
            &[
              (side * near, lift),
              (side * far, head - STRUT),
              (side * far, head),
              (side * near, lift + STRUT),
            ],
            KING_POST,
          );
        }

        if lift == 0.0 && top_storey >= BRACED_FROM {
          bar(
            &[
              (side * span, -BRACE_REACH - BRACE),
              (side * (span - BRACE_REACH), -TIE_BEAM - BRACE),
              (side * (span - BRACE_REACH), -TIE_BEAM),
              (side * span, -BRACE_REACH),
            ],
            PRINCIPAL.0,
          );
        }
      }

      if frame.half_span >= KING_FROM {
        let half = KING_POST / 2.0;

        bar(
          &[
            (-half, lift),
            (half, lift),
            (half, frame.under(half) - plumb),
            (-half, frame.under(half) - plumb),
          ],
          KING_POST,
        );
      }
    }
  }
}
