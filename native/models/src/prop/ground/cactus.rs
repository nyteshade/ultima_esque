//! A columnar cactus with arms: `cactus_a`.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::prop::{Prop, PropSize};
use crate::shape::{Shape, Station, circle_outline, sweep};

use super::dice::Dice;
use super::parts::Parts;

/// The size of the cactus. A saguaro grows its first arms at about 3 m and reaches 12 m
/// or more; 4.0 m at the catalog's 0.7–1.4 gives 2.8–5.6 m. (The browser version's was
/// 3.2 m.)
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

/// Ribs round the trunk up close: a saguaro has 12 to 30.
const RIBS: usize = 14;

/// How deep the grooves between ribs are, as a share of the radius.
const FLUTE: f64 = 0.2;

/// Sides of the trunk at the middle distance, where the ribs no longer show.
const MIDDLE_SIDES: usize = 8;

/// Sides of the trunk from far off.
const FAR_SIDES: usize = 5;

/// Sides of the trunk on the horizon: the fewest that enclose a volume.
const HORIZON_SIDES: usize = 3;

/// How many steps round off the top of the trunk and of each arm up close.
const DOME_STEPS: usize = 4;

/// How many steps turn an arm from level to upright up close.
const ELBOW_STEPS: usize = 5;

/// Radius of an arm's elbow, in metres, measured to the arm's middle line.
const ELBOW_RADIUS: f64 = 0.38;

/// How far an arm runs level before it turns up, beyond the trunk's surface, in metres.
/// Same reach as the 0.78 m of cactus.js, less the elbow.
const ARM_REACH: f64 = 0.12;

/// The lowest an arm leaves the trunk, as a share of the cactus's height. Same value as
/// the lower arm of cactus.js.
const LOWEST_ARM: f64 = 0.4;

/// The highest an arm leaves the trunk, as a share of the height. Same value as the
/// upper arm of cactus.js, rounded up.
const HIGHEST_ARM: f64 = 0.6;

/// The lowest an arm's top reaches, as a share of the height.
const SHORTEST_ARM_TOP: f64 = 0.68;

/// The highest an arm's top reaches, as a share of the height: never over the trunk.
const TALLEST_ARM_TOP: f64 = 0.93;

/// The most arms a cactus has; the fewest is one.
const MOST_ARMS: usize = 3;

/// Colour of the cactus. Same value as in cactus.js.
const GREEN: [u8; 3] = [0x5d, 0x8a, 0x4a];

/// How much darker the underside is. Same value as the trunk's `shade` in cactus.js.
const UNDERSIDE: f64 = 0.3;

/// How far the foot of the trunk goes below the ground, in metres. Same value as the
/// 0.05 m every prop was sunk by in `renderer/chunk-props.js`, doubled for slopes.
const SUNK: f64 = 0.1;

/// How much one cactus's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.08;

/// Sets a cactus's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 701;

/// The outline of a ribbed stem of radius one: a star of `ribs` points whose grooves are
/// [`FLUTE`] deep.
fn ribbed(ribs: usize) -> Vec<(f64, f64)> {
  (0..ribs * 2)
    .map(|at| {
      let angle = TAU * real(at) / real(ribs * 2);
      let radius = if at % 2 == 0 { 1.0 } else { 1.0 - FLUTE };

      (radius * angle.cos(), radius * angle.sin())
    })
    .collect()
}

/// A stem along `path`, `radius` metres thick, rounded off over its last `radius` metres
/// into a dome of `dome` steps. The path's last point is the very top.
fn stem(outline: &[(f64, f64)], path: &[Vec3], radius: f64, dome: usize, hint: Vec3) -> Shape {
  let mut stations: Vec<Station> = path
    .iter()
    .map(|&at| Station { at, scale: radius })
    .collect();
  let (Some(top), Some(below)) = (stations.pop(), stations.last().copied()) else {
    return Shape::new();
  };
  let up = (top.at - below.at).unit_or(Vec3::Y);
  let base = top.at - up * radius;

  // The straight part stops a radius short of the top; the dome is a quarter circle.
  stations.push(Station {
    at: base,
    scale: radius,
  });

  for step in 1..dome {
    let angle = FRAC_PI_2 * real(step) / real(dome);

    stations.push(Station {
      at: base + up * (radius * angle.sin()),
      scale: radius * angle.cos(),
    });
  }

  stations.push(Station {
    at: top.at,
    scale: 0.0,
  });
  sweep(outline, &stations, hint, false)
}

/// A cactus: a ribbed column with one to three arms that leave it level and turn up.
pub(super) fn cactus(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = SIZE.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let outline = match detail.lod {
    Lod::Near => ribbed(detail.sides(RIBS)),
    Lod::Middle => circle_outline(1.0, MIDDLE_SIDES),
    Lod::Far => circle_outline(1.0, FAR_SIDES),
    Lod::Horizon => circle_outline(1.0, HORIZON_SIDES),
  };
  let dome = detail.bands(DOME_STEPS);
  let elbow = detail.bands(ELBOW_STEPS);
  let paint = Paint::new(GREEN, Surface::Plain).shaded(UNDERSIDE);
  let trunk = [Vec3::new(0.0, -SUNK, 0.0), Vec3::new(0.0, height, 0.0)];

  parts.solid(
    stem(&outline, &trunk, TRUNK_RADIUS, dome, Vec3::Z),
    paint,
    Shading::Soft,
    false,
  );

  let arms = 1 + dice.below(MOST_ARMS);
  let first = dice.angle();

  for arm in 0..arms {
    // Arms leave on roughly opposite sides, as the browser version's two did.
    let turn = first + TAU * real(arm) / real(arms) + dice.between(-ARM_JITTER, ARM_JITTER);
    let out = Vec3::Z.turned_y(turn);
    let leaves_at = height * dice.between(LOWEST_ARM, HIGHEST_ARM);
    let top = height * dice.between(SHORTEST_ARM_TOP, TALLEST_ARM_TOP);
    let radius = TRUNK_RADIUS * ARM_SHARE;
    let start = Vec3::new(0.0, leaves_at, 0.0);
    let turn_from = start + out * (TRUNK_RADIUS + ARM_REACH);
    // On the horizon an arm is two straight pieces: out to the corner, and up.
    let mut path = if detail.lod == Lod::Horizon {
      vec![start]
    } else {
      vec![start, turn_from]
    };

    for step in 1..=elbow {
      let angle = FRAC_PI_2 * real(step) / real(elbow);

      path.push(
        turn_from
          + out * (ELBOW_RADIUS * angle.sin())
          + Vec3::Y * (ELBOW_RADIUS * (1.0 - angle.cos())),
      );
    }

    path.push(
      turn_from + out * ELBOW_RADIUS + Vec3::Y * (top - leaves_at).max(ELBOW_RADIUS + radius * 2.0),
    );
    parts.solid(
      stem(&outline, &path, radius, dome, Vec3::Y),
      paint,
      Shading::Soft,
      false,
    );
  }

  let mut model = parts.grown_to(height);

  model
    .colliders
    .push(Collider::round(0.0, 0.0, GIRTH, height));
  model
}

/// How far an arm's bearing strays from an even spacing round the trunk, in radians.
const ARM_JITTER: f64 = 0.4;
