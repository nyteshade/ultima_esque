//! A dome coral: `coral_b`.

use std::f64::consts::FRAC_PI_2;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::real;
use crate::prop::{Prop, PropSize};
use crate::shape::lathe;

use super::dice::Dice;
use super::parts::Parts;

/// The size of the coral. A brain coral's dome stands 0.2–1.8 m; 0.7 m at the catalog's
/// 0.6–1.6 gives 0.42–1.12 m. Same height as `domeCoral` in
/// `renderer/models/props/coral.js`, near enough (0.75 m).
pub(super) const SIZE: PropSize = PropSize {
  reference_height: 0.7,
  real_range: (0.2, 1.8),
  catalog_scale: (0.6, 1.6),
};

/// Colour of the coral. Same value as `coral_b` in `renderer/models/props/index.js`.
const VIOLET: [u8; 3] = [0xb5, 0x8a, 0xd6];

/// How much darker the underside is. Same value as the `shade` in coral.js.
const UNDERSIDE: f64 = 0.4;

/// Radius of the dome on the seabed, as a multiple of its height. Same proportion as
/// coral.js, whose 0.7 m ball squashed to 0.65 stood 0.75 m high.
const SPREAD: f64 = 0.95;

/// Sides round the dome up close.
const SIDES: usize = 64;

/// Bands from the seabed to the crown up close.
const BANDS: usize = 20;

/// How deep the grooves between the ridges are, as a share of the dome's radius.
const GROOVE: f64 = 0.05;

/// How many ridges run down the dome, counted round it: a whole number, so they close.
/// Sixteen leaves each ridge four faces wide.
const RIDGES: f64 = 16.0;

/// How far the ridges wander from straight, in radians of their own wave: about a third
/// of a ridge's spacing either way, which is what makes them meander like a brain's
/// folds.
const MEANDER: f64 = 2.2;

/// How many times a ridge wanders from side to side for each radian it climbs.
const MEANDERS: f64 = 3.5;

/// How far the whole dome swells out of round, as a share of its radius.
const SWELL: f64 = 0.06;

/// How far the foot of the dome goes below the seabed, as a share of its height.
const SUNK: f64 = 0.08;

/// How much one dome's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.1;

/// Sets a dome coral's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 907;

/// A dome coral: a low dome crossed by meandering ridges.
pub(super) fn coral_dome(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = SIZE.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let radius = height * SPREAD;
  let (sides, bands) = match detail.lod {
    Lod::Horizon => (HORIZON_SIDES, FEWEST_BANDS),
    _ => (detail.sides(SIDES), detail.bands(BANDS).max(FEWEST_BANDS)),
  };
  let mut profile = vec![(radius, -height * SUNK)];

  for band in 0..=bands {
    let angle = FRAC_PI_2 * real(band) / real(bands);

    profile.push((radius * angle.cos(), height * angle.sin()));
  }

  let (phase, wander, swell) = (dice.angle(), dice.angle(), dice.angle());
  // Grooves finer than the mesh would only make noise, so they stay up close.
  let groove = if detail.is_near() { GROOVE } else { 0.0 };
  let dome = lathe(&profile, sides).bent(|point| {
    if point.y <= 0.0 {
      return point;
    }

    let outward = Vec3::new(point.x / radius, point.y / height, point.z / radius);
    // The ridges run down the dome from its crown, wandering from side to side as they
    // go, so they follow the mesh's own lines and each is several faces wide.
    let (bearing, climb) = (outward.z.atan2(outward.x), outward.y.clamp(0.0, 1.0).asin());
    let ridge = (RIDGES * bearing + MEANDER * (MEANDERS * climb + wander).sin() + phase).sin();
    let bulge = (BULGES * outward.x + swell).sin() * (BULGES * outward.z + phase).cos();
    // Fade the relief out toward the seabed, so the foot stays a clean ring, and toward
    // the crown, where the ridges would crowd into a point.
    let fade =
      (point.y / (height * FADE_OVER)).min(1.0) * ((1.0 - outward.y) / CROWN_FADE).clamp(0.0, 1.0);

    point * (1.0 + fade * groove * ridge + SWELL * bulge * (point.y / height).min(1.0))
  });

  parts.solid(
    dome,
    Paint::new(VIOLET, Surface::Plain).shaded(UNDERSIDE),
    Shading::Round,
    false,
  );
  parts.grown_to(height)
}

/// Sides of the stand-in on the horizon.
const HORIZON_SIDES: usize = 6;

/// The height over which the dome's relief fades in above the seabed, as a share of its
/// height.
const FADE_OVER: f64 = 0.25;

/// How many swellings lie across the dome, as the rate their wave turns per radius.
const BULGES: f64 = 2.0;

/// The share of the dome's height below its crown over which the ridges fade out.
const CROWN_FADE: f64 = 0.3;

/// The fewest bands from the seabed to the crown: two, so the stand-in is still a dome
/// and not a cone.
const FEWEST_BANDS: usize = 2;
