//! A stand of kelp: `kelp_a`.

use std::f64::consts::{PI, TAU};

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::real;
use crate::prop::{Prop, PropSize};
use crate::shape::{lathe, lump, tube};

use super::arc::Arc;
use super::blade::{blade, lance};
use super::dice::Dice;
use super::parts::Parts;

/// The size of the kelp. Giant kelp reaches 45 m and bull kelp 20 m, but the stands that
/// fringe a shore in a few metres of water are 2–10 m; 6.0 m at the catalog's 0.7–1.6
/// gives 4.2–9.6 m. (The browser version's stood 5 m.)
pub(super) const SIZE: PropSize = PropSize {
  reference_height: 6.0,
  real_range: (2.0, 45.0),
  catalog_scale: (0.7, 1.6),
};

/// The two colours of the blades, used in turn. Same values as in
/// `renderer/models/props/kelp.js`.
const OLIVES: [[u8; 3]; 2] = [[0x6f, 0x8a, 0x3a], [0x59, 0x75, 0x2f]];

/// Colour of the holdfast. Same value as in kelp.js.
const HOLDFAST: [u8; 3] = [0x4a, 0x4a, 0x36];

/// How many stipes rise from the holdfast up close. The browser version had six fronds.
const STIPES: usize = 5;

/// Stipes from far off, each one broad ribbon.
const FAR_STIPES: usize = 3;

/// Radius of a stipe at the holdfast, in metres: a giant kelp's stipe is a finger thick.
const STIPE_RADIUS: f64 = 0.022;

/// How far a stipe sways to either side as it rises, as a share of its height.
const SWAY: f64 = 0.11;

/// How far the top of a stipe is carried off by the current, as a share of its height.
/// Same lean as the 0.18 of kelp.js.
const DRIFT: f64 = 0.18;

/// Steps a stipe is cut into up close: one for each pair of blades, as giant kelp
/// carries a blade every hand or two along its length.
const STIPE_STEPS: usize = 8;

/// Sides of a stipe up close.
const STIPE_SIDES: usize = 3;

/// Length of a blade, in metres: giant kelp's blades are 0.3–1 m.
const BLADE_LENGTH: f64 = 1.0;

/// Width of a blade, in metres: about a hand's breadth.
const BLADE_WIDTH: f64 = 0.2;

/// How far from upright a blade leaves the stipe, in radians: it streams out sideways.
const BLADE_LEAN: f64 = 1.3;

/// How much a blade turns back upward along its length, in radians: its float lifts it.
const BLADE_LIFT: f64 = -0.35;

/// Radius of the gas bladder at the foot of each blade, in metres.
const BLADDER_RADIUS: f64 = 0.022;

/// Length of a bladder, in metres: a giant kelp's pneumatocyst is a few centimetres.
const BLADDER_LENGTH: f64 = 0.07;

/// Radius of the holdfast, in metres. Same value as in kelp.js.
const HOLDFAST_RADIUS: f64 = 0.3;

/// Height of the holdfast, as a share of its radius. Same value as the `sy` of 0.5 in
/// kelp.js.
const HOLDFAST_FLAT: f64 = 0.5;

/// The shortest stipe, as a share of the tallest. Same value as the `0.6` in kelp.js.
const SHORTEST_SHARE: f64 = 0.6;

/// Sets a kelp's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 1009;

/// A stand of kelp: stipes swaying up from a holdfast, each hung with floated blades.
/// The wind weight stands for the pull of the current.
pub(super) fn kelp(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = SIZE.reference_height;
  let near = detail.is_near();
  let coarse = matches!(detail.lod, Lod::Far | Lod::Horizon);
  let stipes = if coarse { FAR_STIPES } else { STIPES };
  let steps = detail.bands(STIPE_STEPS).max(FEWEST_STEPS);
  let current = Vec3::Z.turned_y(dice.angle());
  let stalk = Paint::new(HOLDFAST, Surface::Plain);
  // Fewer, larger blades cover what the many did: twice the size for a quarter as many.
  let larger = detail.spread().sqrt();

  for stipe in 0..stipes {
    let turn = TAU * (real(stipe) + dice.between(-TURN_JITTER, TURN_JITTER)) / real(stipes);
    let out = Vec3::Z.turned_y(turn);
    let tall = height * dice.between(SHORTEST_SHARE, 1.0);
    let (waves, phase) = (dice.between(FEWEST_WAVES, MOST_WAVES), dice.angle());
    let drift = DRIFT * dice.between(LEAST_DRIFT, 1.0);
    let root = out * (HOLDFAST_RADIUS * ROOT_SHARE);
    let at = |share: f64| {
      root
        + Vec3::Y * (tall * share)
        + out * (tall * SWAY * (PI * waves * share + phase).sin() * share)
        + current * (tall * drift * share * share)
    };
    let olive = OLIVES
      .get(stipe % OLIVES.len())
      .copied()
      .unwrap_or(HOLDFAST);
    let green = Paint::new(olive, Surface::Leaf);

    if coarse {
      // One broad ribbon stands for the stipe and everything on it.
      let ribbon = Arc {
        root,
        out: (out + current).unit_or(out),
        length: tall,
        lean: drift,
        bend: drift,
      };

      parts.sheet(blade(&ribbon, BLADE_LENGTH, 0.0, 1), green, true);

      continue;
    }

    let path: Vec<(Vec3, f64)> = (0..=steps)
      .map(|step| {
        let share = real(step) / real(steps);

        (at(share), STIPE_RADIUS * (1.0 - share * TOP_TAPER))
      })
      .collect();

    parts.solid(
      tube(&path, detail.sides(STIPE_SIDES)),
      stalk,
      Shading::Soft,
      true,
    );

    for step in 1..=steps {
      let joint = at(real(step) / real(steps));
      let first = dice.angle();

      // A blade to each side of the stipe at every joint.
      for side in [0.0, PI] {
        let aside = Vec3::Z.turned_y(first + side);
        let strap = Arc {
          root: joint,
          out: aside,
          length: BLADE_LENGTH * dice.between(SHORTEST_BLADE, 1.0) * larger,
          lean: BLADE_LEAN,
          bend: BLADE_LIFT,
        };
        let blade_steps = if near { BLADE_STEPS } else { 1 };

        parts.sheet(
          lance(&strap, BLADE_WIDTH * larger, blade_steps, false),
          green,
          true,
        );

        if near && side == 0.0 {
          let along = (aside + Vec3::Y * BLADDER_TILT).unit_or(Vec3::Y);
          let bladder = lathe(
            &[
              (0.0, 0.0),
              (BLADDER_RADIUS, BLADDER_LENGTH / 2.0),
              (0.0, BLADDER_LENGTH),
            ],
            BLADDER_SIDES,
          )
          .placed(&Frame::along(along, joint));

          parts.solid(bladder, green, Shading::Soft, true);
        }
      }
    }
  }

  if detail.shows(HOLDFAST_RADIUS) {
    let reach = Vec3::new(
      HOLDFAST_RADIUS,
      HOLDFAST_RADIUS * HOLDFAST_FLAT,
      HOLDFAST_RADIUS,
    );
    let lift = Vec3::new(0.0, HOLDFAST_RADIUS * HOLDFAST_FLAT * HOLDFAST_LIFT, 0.0);
    let foot = lump(1.0, detail.cuts(1), HOLDFAST_LUMPINESS, prop.seed())
      .placed(&Frame::IDENTITY.scaled(reach).moved(lift));

    parts.solid(foot, stalk, Shading::Round, false);
  }

  parts.grown_to(height)
}

/// How far a stipe's bearing strays from an even spacing, as a share of the spacing.
const TURN_JITTER: f64 = 0.3;

/// The fewest times a stipe sways from side to side over its height.
const FEWEST_WAVES: f64 = 1.5;

/// The most times a stipe sways from side to side over its height.
const MOST_WAVES: f64 = 3.5;

/// The least a stipe is carried off by the current, as a share of the most: the stipes
/// of one stand fan out down-current.
const LEAST_DRIFT: f64 = 0.4;

/// How far from the middle of the holdfast a stipe roots, as a share of its radius.
const ROOT_SHARE: f64 = 0.6;

/// How much thinner a stipe is at its top, as a share of its radius at the holdfast.
const TOP_TAPER: f64 = 0.5;

/// The shortest blade, as a share of the longest.
const SHORTEST_BLADE: f64 = 0.7;

/// Steps a blade is cut into up close: enough to show it turn up along its length.
const BLADE_STEPS: usize = 3;

/// How steeply a bladder points upward for each metre it points out.
const BLADDER_TILT: f64 = 0.4;

/// Sides of a bladder: the fewest that enclose a volume, for a thing a thumb long.
const BLADDER_SIDES: usize = 3;

/// How high the middle of the holdfast sits, as a share of its half height: mostly
/// above the seabed, its skirt sunk in.
const HOLDFAST_LIFT: f64 = 0.4;

/// How far out of round the holdfast is pushed.
const HOLDFAST_LUMPINESS: f64 = 0.2;

/// The fewest steps a stipe is cut into: two, so it still sways.
const FEWEST_STEPS: usize = 2;
