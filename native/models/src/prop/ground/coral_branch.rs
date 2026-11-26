//! A branching coral: `coral_a`.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::prop::{Prop, PropSize};
use crate::shape::{Shape, frustum, tube};

use super::dice::Dice;
use super::parts::Parts;

/// The size of the coral. A staghorn coral colony stands 0.3–2 m; 1.0 m at the
/// catalog's 0.6–1.6 gives 0.6–1.6 m. (The browser version's stood 1.6 m.)
pub(super) const SIZE: PropSize = PropSize {
  reference_height: 1.0,
  real_range: (0.3, 2.0),
  catalog_scale: (0.6, 1.6),
};

/// Colour of the coral. Same value as `coral_a` in `renderer/models/props/index.js`.
const PINK: [u8; 3] = [0xe8, 0x69, 0x7a];

/// How much paler the growing tips are than the branches under them: staghorn tips are
/// nearly white.
const TIP_TONE: f64 = 1.3;

/// How much darker the underside is. Same value as the fingers' `shade` in
/// `renderer/models/props/coral.js`.
const UNDERSIDE: f64 = 0.35;

/// Radius of the stub the colony grows from, in metres. Same value as the foot of
/// coral.js's base, halved for a colony of this height.
const BASE_RADIUS: f64 = 0.1;

/// Length of the first branches, in metres.
const FIRST_LENGTH: f64 = 0.36;

/// How much shorter each branching makes a branch.
const SHORTER: f64 = 0.74;

/// How much thinner each branching makes a branch.
const THINNER: f64 = 0.7;

/// How far a branch's direction strays from its parent's, as a share: wide, so the
/// colony spreads like antlers.
const STRAY: f64 = 0.85;

/// How strongly every branch is drawn upward, toward the light.
const UPWARD: f64 = 0.45;

/// How many times a branch divides up close.
const DEPTH: u32 = 4;

/// Sides of a branch up close.
const SIDES: usize = 6;

/// The most branches one branch divides into; the fewest is two.
const MOST_FORKS: usize = 3;

/// Sides of the stand-in on the horizon.
const HORIZON_SIDES: usize = 4;

/// Width of the colony's top, as a share of its height, for the horizon's stand-in: a
/// staghorn thicket is about as wide as it is tall.
const TOP_SPREAD: f64 = 0.5;

/// How much one colony's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.1;

/// Sets a coral's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 809;

/// A branch waiting to be grown.
#[derive(Debug, Clone, Copy)]
struct Bud {
  /// Where it starts.
  from: Vec3,
  /// The way it grows, one metre long.
  toward: Vec3,
  /// Its length, in metres.
  length: f64,
  /// Its radius at its start, in metres.
  radius: f64,
  /// How many more times it divides.
  left: u32,
}

/// A branching coral: a stub that divides again and again into pale-tipped antlers.
pub(super) fn coral_branch(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = SIZE.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let paint = Paint::new(PINK, Surface::Plain).shaded(UNDERSIDE);

  if detail.lod == Lod::Horizon {
    let stand_in = frustum(BASE_RADIUS, height * TOP_SPREAD, height, HORIZON_SIDES);

    parts.solid(stand_in, paint, Shading::Soft, false);

    return parts.grown_to(height);
  }

  let depth = detail.cuts(DEPTH).max(1);
  let sides = detail.sides(SIDES);
  let (mut limbs, mut tips) = (Shape::new(), Shape::new());
  let mut buds = vec![Bud {
    from: Vec3::ZERO,
    toward: Vec3::Y,
    length: STUB_LENGTH,
    radius: BASE_RADIUS,
    left: depth,
  }];

  while let Some(bud) = buds.pop() {
    let end = bud.from + bud.toward * bud.length;

    if bud.left == 0 {
      // A growing tip is blunt, not a spike.
      tips.merge(&tube(
        &[(bud.from, bud.radius), (end, bud.radius * TIP_BLUNT)],
        sides,
      ));

      continue;
    }

    let knee = bud.from.lerp(end, KNEE_AT) + dice.direction() * (bud.length * KINK);
    let first = bud.left == depth;

    limbs.merge(&tube(
      &[
        (bud.from, bud.radius),
        (knee, bud.radius * KNEE_TAPER),
        (end, bud.radius * THINNER),
      ],
      sides,
    ));

    for _ in 0..if first {
      MOST_FORKS
    } else {
      2 + dice.below(MOST_FORKS - 1)
    } {
      let aim = (bud.toward + dice.direction() * STRAY + Vec3::Y * UPWARD).unit_or(Vec3::Y);
      let length = if first {
        FIRST_LENGTH
      } else {
        bud.length * SHORTER
      };

      buds.push(Bud {
        from: end,
        toward: aim,
        length: length * dice.between(1.0 - LENGTH_SPREAD, 1.0 + LENGTH_SPREAD),
        radius: bud.radius * THINNER,
        left: bud.left - 1,
      });
    }
  }

  parts.solid(limbs, paint, Shading::Soft, false);
  parts.solid(tips, paint.toned(TIP_TONE), Shading::Soft, false);
  parts.grown_to(height)
}

/// How far a branch's middle is knocked off its line, as a share of its length.
const KINK: f64 = 0.08;

/// A branch's radius at its middle, as a share of its radius at its start.
const KNEE_TAPER: f64 = 0.85;

/// Where along a branch its middle station is, as a share of its length.
const KNEE_AT: f64 = 0.5;

/// Height of the stub the colony grows from, in metres: it divides almost at the seabed.
const STUB_LENGTH: f64 = 0.1;

/// Radius of a tip's blunt end, as a share of its radius where it starts.
const TIP_BLUNT: f64 = 0.45;

/// How much one branch's length differs from another's, as a share either way.
const LENGTH_SPREAD: f64 = 0.2;
