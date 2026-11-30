//! A knot in a sawn plank: where a branch left the trunk, cut across. `woodKnot` in
//! renderer/textures/model-atlas.js, number for number.
//!
//! A real knot is small (one to five centimeters), lies wholly inside the one plank it
//! was sawn from, is drawn out along the grain to an oval, and is darkest at its heart,
//! with a darker ring where the branch's bark was grown over; the grain around it parts
//! and flows round it. The pattern this replaces darkened every point where a coarse
//! noise passed a threshold: sharp-edged blotches a plank or two wide, crossing the seams
//! between planks, which read as stains, not knots.

use world::noise::smoothstep;
use world::rng::hash_ints;

/// 2^32: what a hash is divided by to make it a share.
const HASH_SPAN: f64 = 4_294_967_296.0;

/// Planks across one repeat of the wood's picture.
pub(super) const PLANKS: f64 = 4.0;

/// Stretches of each plank, along one repeat, that may each hold one knot: four of
/// 40 cm along a repeat of 1.6 m.
const CELLS: f64 = 4.0;

/// The share of stretches that hold a knot: about one every 90 cm of plank.
const CHANCE: f64 = 0.45;

/// Where a knot's heart may lie across its plank, as a share of the plank's width, and
/// along its stretch, as a share of the stretch: well inside both, so that the knot and
/// the grain it parts stay inside its plank and its stretch, and the picture repeats with
/// no knot cut at an edge.
const SPREAD: [f64; 2] = [0.3, 0.7];

/// The knot's half-width across the plank, as a share of the plank's 20 cm: 1.2 to
/// 2.4 cm.
const HALF_WIDTH: [f64; 2] = [0.06, 0.12];

/// How much longer a knot is along the grain than across it.
const DRAWN_OUT: f64 = 1.8;

/// A plank's width over a repeat's length: 20 cm over 1.6 m. A knot's half-length along,
/// in shares of the repeat, is its half-width across in shares of the plank times this
/// and [`DRAWN_OUT`].
const PLANK_OVER_REPEAT: f64 = 0.2 / 1.6;

/// How far out the grain parts round a knot, in its own half-widths: inside the margins
/// [`SPREAD`] leaves at the largest [`HALF_WIDTH`].
const PARTING_REACH: f64 = 2.5;

/// How far the grain is pushed aside at a knot's rim, as a share of the distance from its
/// heart.
const PARTING: f64 = 0.7;

/// What a knot does to the plank's picture at one point.
pub(super) struct Knot {
  /// What the plank's gray is multiplied by.
  pub gray: f64,
  /// How far, across the repeat, the grain's streaks are read from to part round it.
  pub bend: f64,
}

/// One of a stretch's hashed shares, 0–1, told apart by `seed`.
fn share(plank: i32, cell: i32, seed: i32) -> f64 {
  f64::from(hash_ints(&[plank, cell, seed])) / HASH_SPAN
}

/// The knot, if any, at `across` (0–1 across plank number `plank`) and `v` (0–1 along
/// the repeat).
#[expect(
  clippy::cast_possible_truncation,
  reason = "plank and cell numbers are 0 to 3"
)]
pub(super) fn wood_knot(plank: f64, across: f64, v: f64) -> Knot {
  let cell = (v * CELLS).floor();
  let (plank_number, cell_number) = (plank as i32, cell as i32);
  let none = Knot {
    gray: 1.0,
    bend: 0.0,
  };

  if share(plank_number, cell_number, 857) >= CHANCE {
    return none;
  }

  let span = SPREAD[1] - SPREAD[0];
  let heart_across = SPREAD[0] + span * share(plank_number, cell_number, 859);
  let heart_along = (cell + SPREAD[0] + span * share(plank_number, cell_number, 863)) / CELLS;
  let half_width =
    HALF_WIDTH[0] + (HALF_WIDTH[1] - HALF_WIDTH[0]) * share(plank_number, cell_number, 877);
  let half_length = half_width * DRAWN_OUT * PLANK_OVER_REPEAT;
  let off_across = across - heart_across;
  let reach = (off_across / half_width).hypot((v - heart_along) / half_length);

  if reach >= PARTING_REACH {
    return none;
  }

  // The heart, darkest, lightening toward the rim; then the ring of grown-over bark at
  // the rim; then the grain round it a shade darker, fading out.
  let heart = 0.5 + 0.4 * smoothstep(0.2, 1.0, reach);
  let ring = 1.0 - 0.18 * (-((reach - 1.0) / 0.12).powi(2)).exp();
  let round = 1.0 - 0.08 * (1.0 - smoothstep(1.0, 2.2, reach));
  let body = if reach < 1.0 { heart } else { round };
  // Pushes the streaks outward from the heart, most near it and none at the reach.
  let parting = PARTING * (1.0 - smoothstep(0.0, PARTING_REACH, reach));

  Knot {
    gray: body * ring,
    bend: -off_across / PLANKS * parting,
  }
}
