//! A columnar cactus with arms: `cactus_a`.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::{nearest, real};
use crate::prop::{Prop, PropSize};
use crate::shape::tube;

use super::cactus_stem::{ribbed, spines, stem};
use super::dice::Dice;
use super::mix::mixed;
use super::parts::Parts;

/// The size of the cactus: a saguaro (Carnegiea gigantea), a ribbed column that grows
/// its first arms at 3–5 m and can pass 12 m. 4.0 m at the catalog's 0.7–1.4 gives
/// 2.8–5.6 m, a saguaro of sixty to a hundred years with its first arms. (The browser
/// version's was 3.2 m.)
pub(super) const SIZE: PropSize = PropSize {
  reference_height: 4.0,
  real_range: (2.5, 12.0),
  catalog_scale: (0.7, 1.4),
};

/// Radius of what the game's collision takes the cactus for, in metres at scale 1. Same
/// value as `cactus` in `GIRTH` in `renderer/prop-colliders.js`.
const GIRTH: f64 = 0.3;

/// Radius of the trunk over its ribs, in metres: a saguaro's trunk is 0.3–0.75 m
/// through, and this one is just inside the collision's circle.
const TRUNK_RADIUS: f64 = 0.28;

/// Radius of an arm, as a share of the trunk's. Same proportion as the 0.15 to 0.24 of
/// `renderer/models/props/cactus.js`.
const ARM_SHARE: f64 = 0.62;

/// Ribs round a stem: a saguaro has 12 to 30, more as it thickens.
const RIBS: usize = 16;

/// Points each rib is drawn with up close: crest, flank, groove, flank.
const RIB_CUT: usize = 4;

/// Sides of a stem from far off, where the ribs no longer show, as it would have up
/// close: a quarter of them are built from far off, an eighth on the horizon.
const ROUND_SIDES: usize = 32;

/// Distance between the spine clusters along a rib up close, in metres. A saguaro's
/// areoles are 2–3 cm apart; these are drawn every 12 cm, a fifth as many, each with
/// longer spines, to keep the cactus under fifteen thousand triangles.
const AREOLE_PITCH: f64 = 0.12;

/// Spines to a cluster, their length and their width at the root, in metres: a
/// saguaro's central spines reach 7 cm; 2.5 mm wide so they show.
const SPINES: (usize, f64, f64) = (4, 0.06, 0.0025);

/// How many steps round off the top of the trunk and of each arm up close.
const DOME_STEPS: usize = 6;

/// How many steps turn an arm from level to upright up close.
const ELBOW_STEPS: usize = 7;

/// Radius of an arm's elbow, in metres, measured to the arm's middle line.
const ELBOW_RADIUS: f64 = 0.38;

/// The fewest steps an elbow is turned in short of the horizon.
const FEWEST_ELBOW: usize = 2;

/// How far an arm runs level before it turns up, beyond the trunk's surface, in metres.
/// Same reach as the 0.78 m of cactus.js, less the elbow.
const ARM_REACH: f64 = 0.12;

/// How thin an arm is where it leaves the trunk, as a share of its thickness: a
/// saguaro's arm is pinched at its joint.
const NECK: f64 = 0.72;

/// The lowest and highest an arm leaves the trunk, as shares of the cactus's height.
/// Same values as the two arms of cactus.js.
const ARM_FROM: (f64, f64) = (0.4, 0.6);

/// The lowest and highest an arm's top reaches, as shares of the height: never over the
/// trunk.
const ARM_TOP: (f64, f64) = (0.68, 0.93);

/// The most arms a cactus has; the fewest is one.
const MOST_ARMS: usize = 3;

/// How far an arm's bearing strays from an even spacing round the trunk, in radians.
const ARM_JITTER: f64 = 0.4;

/// Colour of the cactus. Same value as in cactus.js.
const GREEN: [u8; 3] = [0x5d, 0x8a, 0x4a];

/// Colour of the spines: the bleached grey of old saguaro spines.
const SPINE: [u8; 3] = [0xd9, 0xd2, 0xba];

/// The share of spine in the colour of the skin from where the spines are not drawn:
/// four spines of 6 cm by 2.5 mm to an areole, an areole to each 12 cm of each rib,
/// 5 cm of skin wide, cover a tenth of it, and more than half of that stands clear of the skin.
const SPINE_BLUR: f64 = 0.04;

/// How much darker the underside is. Same value as the trunk's `shade` in cactus.js.
const UNDERSIDE: f64 = 0.3;

/// How far the foot of the trunk goes below the ground, in metres. Same value as the
/// 0.05 m every prop was sunk by in `renderer/chunk-props.js`, doubled for slopes.
const SUNK: f64 = 0.1;

/// How much one cactus's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.08;

/// Sets a cactus's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 701;

/// A saguaro: a ribbed column with one to three arms that leave it level, pinched at
/// the joint, and turn up; a cluster of spines at every areole along each rib.
pub(super) fn cactus(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = SIZE.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let fluted = detail.shows(TRUNK_RADIUS * RIB_SHOWS);
  let (outline, cut) = if fluted {
    let cut = detail.bands(RIB_CUT).max(2);

    (ribbed(RIBS, cut), cut)
  } else {
    (ribbed(detail.sides(ROUND_SIDES), 1), 1)
  };
  let dome = detail.bands(DOME_STEPS);
  // Short of the horizon an elbow keeps two steps: cut in one, it is a chord across
  // the bend that takes off an eighth of what an arm covers seen from the side.
  let elbow = if detail.lod == Lod::Horizon {
    detail.bands(ELBOW_STEPS)
  } else {
    detail.bands(ELBOW_STEPS).max(FEWEST_ELBOW)
  };
  // Up close a stem is cut wherever spines stand; farther off only where it bends.
  let pitch = if detail.lod == Lod::Near {
    AREOLE_PITCH * (detail.coarsening() / detail.quality).sqrt()
  } else {
    f64::INFINITY
  };
  let straight = |from: Vec3, to: Vec3, radius: f64, path: &mut Vec<(Vec3, f64)>| {
    let steps = nearest((to - from).length() / pitch).max(1);

    path.extend((1..=steps).map(|step| (from.lerp(to, real(step) / real(steps)), radius)));
  };
  // Beyond the near level the spines are not drawn and the skin takes the colour they
  // and it blur to.
  let paint = if detail.lod == Lod::Near {
    Paint::new(GREEN, Surface::Plain)
  } else {
    Paint::linear(mixed(GREEN, SPINE, SPINE_BLUR), Surface::Plain)
  }
  .shaded(UNDERSIDE);
  let mut stems = Vec::new();
  let mut trunk = vec![(Vec3::new(0.0, -SUNK, 0.0), TRUNK_RADIUS)];

  straight(
    Vec3::new(0.0, -SUNK, 0.0),
    Vec3::new(0.0, height, 0.0),
    TRUNK_RADIUS,
    &mut trunk,
  );
  stems.push(stem(&outline, cut, &trunk, dome, Vec3::Z));

  let arms = 1 + dice.below(MOST_ARMS);
  let first = dice.angle();

  for arm in 0..arms {
    // Arms leave on roughly opposite sides, as the browser version's two did.
    let turn = first + TAU * real(arm) / real(arms) + dice.between(-ARM_JITTER, ARM_JITTER);
    let out = Vec3::Z.turned_y(turn);
    let leaves_at = height * dice.between(ARM_FROM.0, ARM_FROM.1);
    let top = height * dice.between(ARM_TOP.0, ARM_TOP.1);
    let radius = TRUNK_RADIUS * ARM_SHARE;
    let start = Vec3::new(0.0, leaves_at, 0.0);
    let turn_from = start + out * (TRUNK_RADIUS + ARM_REACH);
    // The arm starts inside the trunk, pinched, and swells to its thickness.
    let mut path = vec![(start, radius * NECK)];

    if detail.lod != Lod::Horizon {
      path.push((turn_from, radius));
    }

    for step in 1..=elbow {
      let angle = FRAC_PI_2 * real(step) / real(elbow);

      path.push((
        turn_from
          + out * (ELBOW_RADIUS * angle.sin())
          + Vec3::Y * (ELBOW_RADIUS * (1.0 - angle.cos())),
        radius,
      ));
    }

    let knee = turn_from + out * ELBOW_RADIUS + Vec3::Y * ELBOW_RADIUS;
    let rise = (top - leaves_at).max(ELBOW_RADIUS + radius * 2.0);

    straight(
      knee,
      turn_from + out * ELBOW_RADIUS + Vec3::Y * rise,
      radius,
      &mut path,
    );
    if detail.lod == Lod::Horizon {
      // On the horizon an arm is a bare three-sided bar.
      parts.solid(tube(&path, HORIZON_ARM_SIDES), paint, Shading::Soft, false);
    } else {
      stems.push(stem(&outline, cut, &path, dome, Vec3::Y));
    }
  }

  for built in stems {
    if detail.lod == Lod::Near {
      parts.sheet(
        spines(&built.areoles, SPINES.0, SPINES.1, SPINES.2),
        Paint::new(SPINE, Surface::Plain),
        false,
      );
    }

    parts.solid(built.skin, paint, Shading::Soft, false);
  }

  let mut model = parts.grown_to(height);

  model
    .colliders
    .push(Collider::round(0.0, 0.0, GIRTH, height));
  model
}

/// The depth of a stem's grooves as a share of the trunk's radius, which a level must
/// show for the ribs to be built: the grooves are 0.2 of the radius deep.
const RIB_SHOWS: f64 = 0.2;

/// Sides of an arm's stand-in on the horizon: the fewest that enclose a volume.
const HORIZON_ARM_SIDES: usize = 3;
