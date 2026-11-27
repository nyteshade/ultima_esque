//! A stand of kelp: `kelp_a`.

use std::f64::consts::TAU;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::{nearest, real};
use crate::prop::{Prop, PropSize};
use crate::shape::tube;

use super::arc::{Arc, ArcPoint};
use super::blade::crossed;
use super::dice::Dice;
use super::kelp_blade::{bladder, frilled_blade, rolled};
use super::kelp_holdfast::{HOLDFAST_HEIGHT, HOLDFAST_RADIUS, holdfast};
use super::mix::mean;
use super::parts::Parts;
use super::thinning::{rung, thinned};

/// The size of the kelp: giant kelp (Macrocystis pyrifera), which reaches 45 m in deep
/// water; the plants that fringe a rocky shore in a few metres of water are 2–10 m.
/// 6.0 m at the catalog's 0.7–1.6 gives 4.2–9.6 m. (The browser version's stood 5 m.)
pub(super) const SIZE: PropSize = PropSize {
  reference_height: 6.0,
  real_range: (2.0, 45.0),
  catalog_scale: (0.7, 1.6),
};

/// The two colours of the blades, used in turn: the golden olive and the olive brown of
/// giant kelp. The browser version's olive greens of `renderer/models/props/kelp.js`
/// turned toward brown, since kelp is a brown alga.
const BLADES: [[u8; 3]; 2] = [[0x9a, 0x86, 0x30], [0x7a, 0x70, 0x2a]];

/// Colour of the stipes: darker and browner than the blades.
const STIPE: [u8; 3] = [0x5e, 0x52, 0x22];

/// Colour of the gas bladders: paler and more golden than the blades.
const BLADDER: [u8; 3] = [0xb4, 0x9e, 0x42];

/// How many stipes rise from the holdfast at the stock quality: a young giant kelp has
/// a handful, an old one dozens.
const STIPES: usize = 8;

/// Thickness of a stipe at its foot, as a radius in metres: a giant kelp's stipe is
/// 5–10 mm through and as supple as rope.
const STIPE_RADIUS: f64 = 0.008;

/// Steps a stipe is cut into up close, each carrying one blade past its bare foot: 44 on
/// 6 m is a blade every 14 cm; the real plant's are 10–20 cm apart.
const STIPE_STEPS: usize = 44;

/// Sides round a stipe up close.
const STIPE_SIDES: usize = 5;

/// The shortest stipe, as a share of the tallest: all but the youngest reach the surface and join the canopy.
const SHORTEST_STIPE: f64 = 0.85;

/// The share of a stipe's length that is bare above the holdfast.
const BARE_SHARE: f64 = 0.1;

/// How far from upright the current has leaned a stipe by its top, in radians, least
/// and most, before it turns over into the canopy: each stipe leans its own amount, so
/// they fan apart as they rise.
const DRIFT: (f64, f64) = (0.08, 0.3);

/// How much further a stipe turns over along the surface in its last quarter, in
/// radians: the canopy, where the fronds stream flat.
const CANOPY_TURN: f64 = 1.4;

/// The share of a stipe's length over which it turns into the canopy.
const CANOPY_SHARE: f64 = 0.3;

/// How far a stipe wanders from side to side as it rises, in radians of heading, and
/// how many times: a supple stem in moving water is never straight.
const WANDER: (f64, f64) = (0.18, 1.5);

/// How far a stipe's bearing strays from the current's, in radians either way, so the
/// stipes spread apart toward the top.
const STIPE_STRAY: f64 = 0.5;

/// Length of a blade, in metres, least and most: a giant kelp's are 30–80 cm.
const BLADE_LENGTH: (f64, f64) = (0.45, 0.8);

/// Width of a blade at its widest, as a share of its length: 9–16 cm on those lengths; a giant kelp's blades are 10–15 cm wide.
const BLADE_WIDTH_SHARE: f64 = 0.2;

/// How far a blade's frilled edge stands out of its plane, as a share of its width.
const RUFFLE_SHARE: f64 = 0.12;

/// Steps a blade is cut into along its length up close.
const BLADE_STEPS: usize = 6;

/// How far from upright a blade leaves its stipe, in radians, least and most: buoyed up
/// by its bladder and carried out by the current.
const BLADE_LEAN: (f64, f64) = (0.5, 1.4);

/// How much further a blade has turned by its tip, in radians either way: it trails.
const BLADE_BEND: f64 = 0.5;

/// How far a blade's bearing strays from the current's, in radians either way: blades
/// stream down the current, fanned to both sides of their stipe.
const BLADE_STRAY: f64 = 1.7;

/// How far a blade is twisted about its own line, in radians either way: up to a
/// quarter turn, so some show their face to the side and some lie level.
const BLADE_ROLL: f64 = 1.5;

/// Length and greatest radius of a gas bladder, in metres: a giant kelp's
/// pneumatocysts are pear-shaped, 4–7 cm long and 2–3 cm through.
const BLADDER_SIZE: (f64, f64) = (0.055, 0.013);

/// Sides round a gas bladder up close.
const BLADDER_SIDES: usize = 5;

/// How much one stand's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.08;

/// Sets a kelp's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 401;

/// The line of one stipe: `steps + 1` points from `foot`, `length` metres long, leaned
/// toward `down_current` and turning over into the canopy at its top.
fn stipe_line(
  foot: Vec3,
  down_current: Vec3,
  length: f64,
  drift: f64,
  phase: f64,
) -> Vec<ArcPoint> {
  let aside = Vec3::Y.cross(down_current).unit_or(Vec3::X);
  let stride = length / real(STIPE_STEPS);
  let mut at = foot;

  (0..=STIPE_STEPS)
    .map(|step| {
      let share = real(step) / real(STIPE_STEPS);
      let canopy = ((share - (1.0 - CANOPY_SHARE)) / CANOPY_SHARE).max(0.0);
      // The stipe has turned over by the middle of its canopy and then lies along the
      // surface.
      let turn = drift * share + CANOPY_TURN * (canopy * 2.0).min(1.0);
      let wander = WANDER.0 * (TAU * (WANDER.1 * share + phase)).cos();
      let along =
        (Vec3::Y * turn.cos() + down_current * turn.sin() + aside * wander).unit_or(Vec3::Y);
      let across = Vec3::Y.cross(along).unit_or(aside);
      let point = ArcPoint {
        at,
        along,
        over: along.cross(across),
        across,
        share,
      };

      at = at + along * stride;
      point
    })
    .collect()
}

/// A stand of giant kelp: a holdfast gripping a rock, supple stipes rising together and
/// leaning with the current, a frilled blade on a gas bladder at every joint, and the
/// tops turned over and streaming as a canopy.
pub(super) fn kelp(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = SIZE.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let current = dice.angle();
  let stipes = nearest(real(STIPES) * detail.quality).max(1);
  let stipe_paint = Paint::new(STIPE, Surface::Leaf);
  let mut blades = Vec::new();

  for stipe in 0..stipes {
    let bearing = current + dice.between(-STIPE_STRAY, STIPE_STRAY);
    let foot = Vec3::Z.turned_y(dice.angle()) * (HOLDFAST_RADIUS * FOOT_SPREAD * dice.unit())
      + Vec3::Y * HOLDFAST_HEIGHT;
    // The first stipe is the tallest, so every stand reaches its height.
    let tall = dice.between(SHORTEST_STIPE, 1.0);
    let length = height * if stipe == 0 { 1.0 } else { tall };
    let drift = dice.between(DRIFT.0, DRIFT.1);
    let line = stipe_line(foot, Vec3::Z.turned_y(bearing), length, drift, dice.unit());
    let kept: Vec<ArcPoint> = stride(&line, detail.bands(STIPE_STEPS).min(STIPE_STEPS));

    if detail.shows(STIPE_RADIUS * 2.0) {
      let path: Vec<(Vec3, f64)> = kept
        .iter()
        .map(|point| (point.at, STIPE_RADIUS * (1.0 - point.share * STIPE_TAPER)))
        .collect();

      // A stipe's grain follows it round its bends: at each point, the way the nearest
      // of its stations is heading.
      let stations = kept.clone();

      parts.flowing_solid(
        tube(&path, detail.sides(STIPE_SIDES)),
        stipe_paint,
        Shading::Soft,
        true,
        move |point| {
          stations
            .iter()
            .min_by(|a, b| (a.at - point).length().total_cmp(&(b.at - point).length()))
            .map_or(Vec3::Y, |station| station.along)
        },
      );
    } else if detail.lod == Lod::Horizon {
      // On the horizon a stipe and its blades are one frond: two crossed ribbons up the
      // column and out along the canopy, for itself and the stipe left out beside it.
      if stipe.is_multiple_of(HORIZON_EVERY) {
        let bend = nearest(real(STIPE_STEPS) * (1.0 - CANOPY_SHARE));
        let through: Vec<ArcPoint> = [0, bend, STIPE_STEPS]
          .iter()
          .filter_map(|at| line.get(*at).copied())
          .collect();

        parts.sheet(
          crossed(&through, HORIZON_FROND * real(HORIZON_EVERY)),
          Paint::linear(mean(&BLADES), Surface::Leaf),
          true,
        );
      }
    } else {
      parts.sheet(crossed(&kept, STIPE_RADIUS * 2.0), stipe_paint, true);
    }

    for (joint, tone) in line.iter().zip(BLADES.iter().cycle()) {
      if joint.share < BARE_SHARE {
        continue;
      }

      let out = Vec3::Z.turned_y(current + dice.between(-BLADE_STRAY, BLADE_STRAY));
      let lean = dice.between(BLADE_LEAN.0, BLADE_LEAN.1);
      let toward = Vec3::Y * lean.cos() + out * lean.sin();

      blades.push(Blade {
        foot: joint.at,
        arc: Arc {
          root: joint.at + toward * BLADDER_SIZE.0,
          out,
          length: dice.between(BLADE_LENGTH.0, BLADE_LENGTH.1),
          lean,
          bend: dice.between(-BLADE_BEND, BLADE_BEND),
        },
        toward,
        roll: dice.between(-BLADE_ROLL, BLADE_ROLL),
        tone: *tone,
      });
    }
  }

  if detail.lod == Lod::Horizon {
    blades.clear();
  }

  let every = BLADE_EVERY.get(rung(detail)).copied().unwrap_or(1);
  let reaches: Vec<Option<(Vec3, Vec3)>> = blades
    .iter()
    .map(|blade| {
      let tip = blade.arc.points(1).last().map_or(blade.foot, |tip| tip.at);
      let (a, b) = (blade.foot, tip);

      Some((
        Vec3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)),
        Vec3::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)),
      ))
    })
    .collect();
  let chosen = thinned(&reaches, every, false);

  for (blade, widen) in blades.iter().zip(chosen) {
    let Some(widen) = widen else {
      continue;
    };
    let paint = Paint::new(blade.tone, Surface::Leaf);
    let width = blade.arc.length * BLADE_WIDTH_SHARE;

    if detail.lod == Lod::Near {
      parts.solid(
        bladder(
          blade.foot,
          blade.toward,
          BLADDER_SIZE.0,
          BLADDER_SIZE.1,
          detail.sides(BLADDER_SIDES),
        ),
        Paint::new(BLADDER, Surface::Leaf),
        Shading::Soft,
        true,
      );
    }

    // Beyond the near level a blade starts at its stipe, covering its bladder. It
    // keeps its frill until the horizon: a blade streams nearly level, so from the
    // side it is seen on edge and the frill is most of what shows.
    let whole = if detail.lod == Lod::Near {
      blade.arc
    } else {
      Arc {
        root: blade.foot,
        length: blade.arc.length + BLADDER_SIZE.0,
        ..blade.arc
      }
    };
    let shape = frilled_blade(
      &rolled(
        &whole.points(detail.bands(BLADE_STEPS).max(FEWEST_FRILLED)),
        blade.roll,
      ),
      width * widen,
      width * widen * RUFFLE_SHARE,
    );

    parts.sheet(shape, paint, true);
  }

  holdfast(&mut parts, &mut dice, detail, prop.seed());
  parts.grown_to(height)
}

/// One blade waiting to be drawn.
struct Blade {
  /// Where its bladder leaves the stipe.
  foot: Vec3,
  /// The line of the blade itself, from the far end of its bladder.
  arc: Arc,
  /// The way its bladder points, one metre long.
  toward: Vec3,
  /// How far it is twisted about its own line, in radians.
  roll: f64,
  /// Its colour, as sRGB bytes.
  tone: [u8; 3],
}

/// `steps + 1` of the points of `line`, evenly, the first and the last among them.
fn stride(line: &[ArcPoint], steps: usize) -> Vec<ArcPoint> {
  let last = line.len().saturating_sub(1);

  (0..=steps.max(1))
    .filter_map(|step| {
      line
        .get(nearest(real(last * step) / real(steps.max(1))))
        .copied()
    })
    .collect()
}

/// How far from the middle of the holdfast a stipe may leave it, as a share of the
/// holdfast's radius: the stipes rise together.
const FOOT_SPREAD: f64 = 0.35;

/// How much thinner a stipe is at its top than at its foot, as a share.
const STIPE_TAPER: f64 = 0.4;

/// One blade in how many is kept, of those inside the stand's outline, on each of the
/// seven rungs of detail, each as many times as wide: all of them to 30 m, where a blade
/// 12 cm wide is eight pixels, then half at each rung to 120 m. Past that no fewer: the
/// blades along a stipe lie over one another, and one in eight drawn eight times as wide
/// lie apart and covered a quarter more of the stand's outline than one in four. On the
/// horizon the blades are not drawn.
const BLADE_EVERY: [usize; 7] = [1, 1, 1, 2, 4, 4, 1];

/// Which stipes are drawn on the horizon: every second, each as a frond twice as wide.
const HORIZON_EVERY: usize = 2;

/// Width of each of the two crossed ribbons a stipe's frond is on the horizon, in
/// metres. A blade of 0.62 m by 0.12 m, six tenths of that box, hangs every 14 cm, so a
/// metre of stipe carries 0.32 m² of blade; twisted every way it shows 2/π of that,
/// 0.2 m², and a crossed pair shows 4/π of one ribbon's width, which gives 0.16 m. The
/// blades also stand half a metre off their stipe to either side, where a ribbon on
/// the stipe's own line covers less of the stand's outline: measured against the far
/// level from the south, the east and above, 0.24 m matches it.
const HORIZON_FROND: f64 = 0.24;

/// The fewest steps a frilled blade is cut into: four, so its edges go up, down and up
/// again before the tip. With two the frill is half as deep where the blade is widest
/// and the blade covers an eighth less seen on edge.
const FEWEST_FRILLED: usize = 4;
