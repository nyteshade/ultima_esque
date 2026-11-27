//! The shape of a stone: a lump broken into flat faces with weathered edges, bedded in
//! layers, cracked, and sunk into the ground.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::number::real;
use crate::shape::Shape;

use super::dice::Dice;
use super::stone_ball::cube_ball;

/// What sets one kind of stone apart from another. Lengths are in metres; shares are of
/// the stone's radius before it is fitted to its size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct StoneLook {
  /// Half its size east to west.
  pub(super) half_width: f64,
  /// Half its size north to south.
  pub(super) half_depth: f64,
  /// Its height above the ground.
  pub(super) height: f64,
  /// How far out of round it swells, as a share.
  pub(super) lumpiness: f64,
  /// How many flat faces are broken into it.
  pub(super) facets: usize,
  /// The nearest and farthest a broken face lies from the middle, as shares: near
  /// faces make a blocky stone, far ones only chip a round one.
  pub(super) facet_reach: (f64, f64),
  /// How far back from an edge between two faces the stone is worn round, as a share:
  /// small for a fresh break, large for a stone rolled by ice or water.
  pub(super) rounding: f64,
  /// Thickness of one bed of rock, as a share.
  pub(super) bed: f64,
  /// How far each bed stands out from the next, as a share.
  pub(super) ledge: f64,
  /// How many cracks run round it.
  pub(super) cracks: usize,
  /// The fewest squares round its middle at which its cracks are still cut. On a skin
  /// too coarse for their true width they are cut as wide as one square, so set this to
  /// the stock grid for cracks that should only show up close, lower for ones (an ember
  /// rock's) that must show from afar.
  pub(super) crack_from: usize,
  /// How many squares its skin has round its middle, up close.
  pub(super) grid: usize,
}

/// How many broad swellings and hollows a stone is given: as [`crate::shape::lump`].
const SWELLINGS: usize = 7;

/// How tightly a swelling is held to its own side of the stone: the power its
/// direction's agreement with a point's is raised to.
const SWELLING_FOCUS: i32 = 3;

/// How much of what lies beyond a breaking plane is taken off: all but a thirtieth, so a
/// broken face is very slightly bowed, as a real fracture is, and two points of the skin
/// that lay one behind the other never land on the same spot of the face (which would
/// leave triangles with no area).
const FACET_FLATNESS: f64 = 0.97;

/// How far the bedding leans from level, as a share: beds are seldom quite flat.
const BEDDING_TILT: f64 = 0.25;

/// The share of each bed that stands proud; the rest is weathered back.
const PROUD_SHARE: f64 = 0.6;

/// How far each point is chipped in or out, as a share of its distance from the middle:
/// the grain of a broken face.
const GRIT: f64 = 0.012;

/// Half the width of a crack, in radians round the stone: 3.5°, which is 4 cm on a
/// boulder of 1.2 m across the middle.
const CRACK_WIDTH: f64 = 0.06;

/// How deep a crack goes, as a share of the radius.
const CRACK_DEPTH: f64 = 0.15;

/// How far in a crack lies open to whatever is inside the stone, as a share of the
/// radius: the ember rock's hot inside is drawn in by this much and shows where its
/// cracks are deeper.
pub(super) const CRACK_OPEN: f64 = 0.07;

/// How far a crack wanders from a true circle round the stone, in radians, and how
/// many times it does so on the way round.
const CRACK_WANDER: (f64, f64) = (0.12, 5.0);

/// The share of a stone's whole height that lies below the ground: a resting stone is
/// widest near the ground, where the soil has built up round it.
const BURIED_SHARE: f64 = 0.3;

/// How far the flat underside lies below the ground, as a share of the height above it,
/// so no daylight shows under a stone on a slope. The browser version sank every prop
/// 0.05 m.
const SINK_SHARE: f64 = 0.08;

/// A stone as shaped, with what its painter needs.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stone {
  /// The closed shape, standing with its flat underside just below y = 0.
  pub(super) shape: Shape,
  /// The direction across the beds, one metre long.
  pub(super) bedding: Vec3,
  /// Thickness of one bed, in metres.
  pub(super) bed: f64,
  /// How far each bed stands out from the next, as a share of the stone's radius.
  pub(super) ledge: f64,
  /// How far into a crack each point of the shape lies, 0 (not in one) to 1 (its floor).
  pub(super) cracked: Vec<f64>,
  /// The direction from the stone's middle each point of the shape had before the stone
  /// was shaped, one metre long: where on the stone the point is.
  pub(super) outward: Vec<Vec3>,
  /// Each crack: the direction square to its circle round the stone, a direction along
  /// that circle, and the phase of its wander.
  pub(super) cracks: Vec<(Vec3, Vec3, f64)>,
}

impl Stone {
  /// How far the place on the stone in the direction `outward` (one metre long, as in
  /// [`Stone::outward`]) lies to one side of
  /// each crack's line, in radians round the stone, in the order of
  /// [`Stone::cracks`]: negative on the other side.
  pub(super) fn crack_offsets(&self, outward: Vec3) -> Vec<f64> {
    self
      .cracks
      .iter()
      .map(|crack| crack_offset(crack, outward))
      .collect()
  }
}

/// How far the direction `outward` lies from the nearest of `cracks`, in radians.
fn crack_distance(cracks: &[(Vec3, Vec3, f64)], outward: Vec3) -> f64 {
  cracks
    .iter()
    .map(|crack| crack_offset(crack, outward).abs())
    .fold(f64::INFINITY, f64::min)
}

/// How far the direction `outward` lies to one side of the line of `crack`, in radians
/// round the stone: negative on the other side. It changes evenly over the stone, so
/// that taken evenly across a face it says where on the face the crack runs.
fn crack_offset(&(square, aside, phase): &(Vec3, Vec3, f64), outward: Vec3) -> f64 {
  let round = outward.dot(aside).atan2(outward.dot(square.cross(aside)));

  outward.dot(square) + CRACK_WANDER.0 * (round * CRACK_WANDER.1 + phase).sin()
}

/// Half the width a crack is cut at on a skin of `around` squares round its middle, in
/// radians: its true width, or one square where that is wider.
fn cracks_as_wide(around: usize) -> f64 {
  CRACK_WIDTH.max(TAU / real(around.max(1)))
}

/// Half the width over which a crack lies open to whatever is inside the stone where
/// it is cut at its true width, in radians (the part of its V deeper than
/// [`CRACK_OPEN`]): on a skin fine enough.
pub(super) fn true_open_width() -> f64 {
  CRACK_WIDTH * (1.0 - CRACK_OPEN / CRACK_DEPTH)
}

/// How far in, as a share of the radius, whatever is inside a stone must lie for a
/// crack cut on a skin of `around` squares to lie open to it over the half-width it
/// does when cut at its true width ([`true_open_width`]): deeper where the skin's
/// squares make the crack wider than it is.
pub(super) fn open_depth(around: usize) -> f64 {
  CRACK_DEPTH * (1.0 - true_open_width() / cracks_as_wide(around))
}

/// What is taken off a point that lies `beyond` a breaking plane (negative: short of
/// it), with the edge worn round over `round` either side: nothing well short of the
/// plane, everything well beyond, and a smooth curve between.
fn worn(beyond: f64, round: f64) -> f64 {
  if beyond <= -round {
    0.0
  } else if beyond >= round {
    beyond
  } else {
    (beyond + round) * (beyond + round) / (4.0 * round)
  }
}

/// Shapes a stone whose skin has `around` squares round its middle, fitted to the look's
/// size.
pub(super) fn stone(look: &StoneLook, around: usize, dice: &mut Dice) -> Stone {
  let swellings: Vec<(Vec3, f64)> = (0..SWELLINGS)
    .map(|_| (dice.direction(), dice.between(-1.0, 1.0)))
    .collect();
  let facets: Vec<(Vec3, f64)> = (0..look.facets)
    .map(|_| {
      (
        dice.direction(),
        dice.between(look.facet_reach.0, look.facet_reach.1),
      )
    })
    .collect();
  let cracks: Vec<(Vec3, Vec3, f64)> = (0..look.cracks)
    .map(|_| {
      let square = dice.direction();

      (square, square.any_square(), dice.angle())
    })
    .collect();
  let bedding = (Vec3::Y + dice.direction() * BEDDING_TILT).unit_or(Vec3::Y);
  let seed = dice.seed();
  // A crack cannot be cut narrower than one square of the skin.
  let cut_cracks = around >= look.crack_from;
  let crack_width = cracks_as_wide(around);
  let apart = |outward: Vec3| crack_distance(&cracks, outward);
  let depth = |outward: Vec3| {
    if cut_cracks {
      (1.0 - apart(outward) / crack_width).max(0.0)
    } else {
      0.0
    }
  };
  let ball = cube_ball(around / FACES_AROUND);
  let outward: Vec<Vec3> = ball
    .points
    .iter()
    .map(|point| point.unit_or(Vec3::Y))
    .collect();
  let cracked: Vec<f64> = ball
    .points
    .iter()
    .map(|point| depth(point.unit_or(Vec3::Y)))
    .collect();
  let rough = ball
    .bent(|point| {
      let outward = point.unit_or(Vec3::Y);
      let push: f64 = swellings
        .iter()
        .map(|&(toward, amount)| amount * outward.dot(toward).max(0.0).powi(SWELLING_FOCUS))
        .sum();
      let swollen = outward * (1.0 + look.lumpiness * push);
      // Break the flat faces, wearing each edge round; an upward edge has had the
      // weather longest and is worn twice as far.
      let faced = facets.iter().fold(swollen, |point, &(toward, reach)| {
        let round = look.rounding * (1.0 + toward.y.max(0.0));

        point - toward * (worn(point.dot(toward) - reach, round) * FACET_FLATNESS)
      });
      // Weather the beds: alternate layers stand proud of the ones between.
      let layer = (faced.dot(bedding) / look.bed).rem_euclid(1.0);
      let proud = if layer < PROUD_SHARE { 1.0 } else { 0.0 };
      let level = faced - bedding * faced.dot(bedding);
      let bedded = faced + level * (look.ledge * (proud - PROUD_SHARE));

      bedded * (1.0 - CRACK_DEPTH * depth(outward))
    })
    .roughened(Vec3::ZERO, GRIT, seed);
  let (mut low, mut high) = (Vec3::ZERO, Vec3::ZERO);

  for point in &rough.points {
    low = Vec3::new(low.x.min(point.x), low.y.min(point.y), low.z.min(point.z));
    high = Vec3::new(
      high.x.max(point.x),
      high.y.max(point.y),
      high.z.max(point.z),
    );
  }

  // Fit it to its size, with the top at the height and the lowest part cut off flat.
  let whole = look.height / (1.0 - BURIED_SHARE);
  let fit = Vec3::new(
    look.half_width / high.x.max(-low.x).max(f64::MIN_POSITIVE),
    whole / (high.y - low.y).max(f64::MIN_POSITIVE),
    look.half_depth / high.z.max(-low.z).max(f64::MIN_POSITIVE),
  );
  let floor = -look.height * SINK_SHARE;
  let shape = rough.bent(|point| {
    let fitted = point.stretched(fit);
    let lifted = fitted.y + look.height - high.y * fit.y;

    // What lies under the floor is pressed nearly flat onto it, not quite, for the
    // same reason.
    Vec3::new(
      fitted.x,
      lifted.max(floor + (lifted - floor) * (1.0 - FACET_FLATNESS)),
      fitted.z,
    )
  });
  // Stretching the stone stretches its beds with it: a plane's normal is carried by the
  // inverse of the stretch, and the beds thin by that vector's length.
  let carried = Vec3::new(bedding.x / fit.x, bedding.y / fit.y, bedding.z / fit.z);

  Stone {
    shape,
    bedding: carried.unit_or(Vec3::Y),
    bed: look.bed / carried.length().max(f64::MIN_POSITIVE),
    ledge: look.ledge,
    cracked,
    outward,
    cracks,
  }
}

/// How many faces of the cube a stone's skin is cut from lie round its middle.
const FACES_AROUND: usize = 4;
