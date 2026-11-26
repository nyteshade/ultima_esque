//! A fern: `fern_a`.

use std::f64::consts::TAU;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::real;
use crate::prop::{Prop, PropSize};
use crate::shape::{Shape, ball};

use super::arc::{Arc, ArcPoint};
use super::blade::blade;
use super::dice::Dice;
use super::parts::Parts;

/// The size of the fern. Bracken and male fern fronds stand 0.5–2 m; 0.9 m at the
/// catalog's 0.7–1.4 gives 0.63–1.26 m. (The browser version's fronds reached 1.3 m out
/// but rose only 0.7 m.)
pub(super) const SIZE: PropSize = PropSize {
  reference_height: 0.9,
  real_range: (0.5, 2.0),
  catalog_scale: (0.7, 1.4),
};

/// The two greens of the fronds, used in turn. Same values as in
/// `renderer/models/props/fern.js`.
const GREENS: [[u8; 3]; 2] = [[0x4f, 0x90, 0x38], [0x3f, 0x7a, 0x2e]];

/// Colour of the root crown. Same value as in fern.js.
const CROWN: [u8; 3] = [0x3a, 0x2c, 0x1c];

/// How many fronds the fern has up close. The browser version's eight, and two more so
/// the shuttlecock closes.
const FRONDS: usize = 10;

/// Fronds at the middle distance, each one broad blade.
const MIDDLE_FRONDS: usize = 6;

/// Fronds from far off and on the horizon, each one triangle.
const FAR_FRONDS: usize = 3;

/// Length of a frond, as a multiple of the fern's height: it arches, so it is longer
/// than the fern is tall.
const FROND_LENGTH: f64 = 1.5;

/// How far from upright the upright fronds leave the crown, in radians. The browser
/// version's alternate fronds rose at 0.55 radians above level, which is 1.02 from
/// upright; a shuttlecock fern holds its inner ring steeper.
const UPRIGHT_LEAN: f64 = 0.45;

/// How far from upright the outer, older fronds leave the crown, in radians.
const SPREADING_LEAN: f64 = 0.85;

/// How much further a frond has turned by its tip, in radians: it arches over to about
/// level and a little past.
const ARCH: f64 = 0.95;

/// Pairs of leaflets along a frond up close. A bracken frond has twenty or more; sixteen
/// keeps a frond near a hundred triangles.
const LEAFLET_PAIRS: usize = 16;

/// Where along the frond the first leaflets grow, as a share of its length: the stalk
/// below is bare.
const BARE_STALK: f64 = 0.15;

/// Length of the longest leaflet, as a share of the frond's length.
const LEAFLET_LENGTH: f64 = 0.22;

/// Width of a leaflet where it is widest, as a share of its own length.
const LEAFLET_WIDTH: f64 = 0.3;

/// How far along a leaflet it is widest, as a share of its length.
const LEAFLET_SHOULDER: f64 = 0.4;

/// How far a leaflet sweeps toward the frond's tip, as a share of its length.
const LEAFLET_SWEEP: f64 = 0.3;

/// How far a leaflet's tip hangs below its root, as a share of its length.
const LEAFLET_HANG: f64 = 0.25;

/// Width of the midrib, in metres: a stalk a few millimetres thick, drawn at eight so it
/// shows.
const MIDRIB_WIDTH: f64 = 0.008;

/// Radius of the root crown, in metres: a fist of old frond bases. The browser
/// version's was 0.12 for a larger fern.
const CROWN_RADIUS: f64 = 0.07;

/// How much one fern's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.1;

/// Sets a fern's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 307;

/// One leaflet as a lance of three triangles, growing from the midrib at `joint` to the
/// side `hand` (1 or -1), `length` metres long.
fn leaflet(shape: &mut Shape, joint: &ArcPoint, hand: f64, length: f64) {
  let half = joint.along * (length * LEAFLET_WIDTH / 2.0);
  let reach = joint.across * (hand * length) + joint.along * (length * LEAFLET_SWEEP);
  let hang = joint.over * (-length * LEAFLET_HANG);
  let shoulder = joint.at + reach * LEAFLET_SHOULDER + hang * (LEAFLET_SHOULDER * LEAFLET_SHOULDER);
  let low = shape.point(joint.at - half * LEAFLET_SHOULDER);
  let high = shape.point(joint.at + half * LEAFLET_SHOULDER);
  let wide_low = shape.point(shoulder - half);
  let wide_high = shape.point(shoulder + half);
  let tip = shape.point(joint.at + reach + hang);

  shape.quad(low, wide_low, wide_high, high);
  shape.triangle(wide_low, tip, wide_high);
}

/// One frond up close: a midrib with leaflets in pairs, longest a third of the way up.
fn frond(arc: &Arc) -> Shape {
  let mut shape = blade(arc, MIDRIB_WIDTH, 0.0, MIDRIB_STEPS);
  let mut leaflets = Shape::new();
  // Two points of the curve per pair, so each side's leaflets are staggered.
  let spine = arc.points(LEAFLET_PAIRS * 2);

  for (at, joint) in spine.iter().enumerate() {
    if joint.share < BARE_STALK || at + 1 == spine.len() {
      continue;
    }

    // A frond is widest low down and narrows to its tip.
    let along = (joint.share - BARE_STALK) / (1.0 - BARE_STALK);
    let taper = (1.0 - along).sqrt() * (along * LEAFLET_GROWTH + FIRST_LEAFLET).min(1.0);
    let hand = if at % 2 == 0 { 1.0 } else { -1.0 };

    leaflet(
      &mut leaflets,
      joint,
      hand,
      arc.length * LEAFLET_LENGTH * taper.max(LEAST_LEAFLET),
    );
  }

  shape.merge(&leaflets);
  shape
}

/// How fast the leaflets reach their full length above the bare stalk: within the first
/// eighth of the leafy part.
const LEAFLET_GROWTH: f64 = 8.0;

/// Length of the lowest leaflets, as a share of the longest.
const FIRST_LEAFLET: f64 = 0.4;

/// Length of the last leaflets before the tip, as a share of the longest: never so
/// short that a leaflet has no area.
const LEAST_LEAFLET: f64 = 0.1;

/// Steps the midrib is cut into up close: enough to follow the frond's arch.
const MIDRIB_STEPS: usize = 4;

/// Steps a frond is cut into at the middle distance.
const MIDDLE_STEPS: usize = 3;

/// How far a frond's bearing strays from an even spacing, as a share of the spacing.
const TURN_JITTER: f64 = 0.2;

/// How far a frond's lean strays from its ring's, in radians.
const LEAN_JITTER: f64 = 0.1;

/// The shortest frond, as a share of the longest.
const SHORTEST_FROND: f64 = 0.8;

/// A fern: a shuttlecock of arching fronds from a root crown.
pub(super) fn fern(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = SIZE.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let count = match detail.lod {
    Lod::Near => detail.count(FRONDS).max(MIDDLE_FRONDS),
    Lod::Middle => MIDDLE_FRONDS,
    Lod::Far | Lod::Horizon => FAR_FRONDS,
  };
  let start = dice.angle();

  for at in 0..count {
    let turn = start + TAU * (real(at) + dice.between(-TURN_JITTER, TURN_JITTER)) / real(count);
    let lean = if at % 2 == 0 {
      UPRIGHT_LEAN
    } else {
      SPREADING_LEAN
    } + dice.between(-LEAN_JITTER, LEAN_JITTER);
    let arc = Arc {
      root: Vec3::new(0.0, CROWN_RADIUS, 0.0),
      out: Vec3::Z.turned_y(turn),
      length: height * FROND_LENGTH * dice.between(SHORTEST_FROND, 1.0),
      lean,
      bend: ARCH,
    };
    let green = GREENS.get(at % GREENS.len()).copied().unwrap_or(GREENS[0]);
    let paint = Paint::new(green, Surface::Leaf);
    // Away from the near level a frond is one blade as wide as its leaflets reached.
    let broad = arc.length * LEAFLET_LENGTH * 2.0;
    let shape = match detail.lod {
      Lod::Near => frond(&arc),
      Lod::Middle => blade(&arc, broad, broad * LEAFLET_HANG, MIDDLE_STEPS),
      Lod::Far | Lod::Horizon => blade(&arc, broad * real(FRONDS) / real(FAR_FRONDS) / 2.0, 0.0, 1),
    };

    parts.sheet(shape, paint, true);
  }

  if detail.shows(CROWN_RADIUS * 2.0) {
    let crown = ball(CROWN_RADIUS, 0).moved(Vec3::new(0.0, CROWN_RADIUS / 2.0, 0.0));

    parts.solid(
      crown,
      Paint::new(CROWN, Surface::Bark),
      Shading::Flat,
      false,
    );
  }

  parts.grown_to(height)
}
