//! The pieces a hand is made of: the palm with its hollow and its heel, the four fingers
//! and the thumb, each a tube of points, and the swells and lengths they are built from.
//! `hand.rs` puts them on a person and says how big the hand is.

use std::f64::consts::TAU;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::real;
use crate::shape::{Station, sweep, tube};

use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::hand::{HANDLE_OUT, HANDLE_RADIUS, HandGrip, HandSize, put};
use super::palm::{MIDDLE_FINGER_SHARE, PALM_SQUARENESS, Palm};
use super::parts::skin;

/// How long each of a finger's three segments is beside the others, from the knuckle out:
/// the first, then the second and the third. They add to [`SEGMENT_TOTAL`].
const SEGMENT_SHARES: [f64; 3] = [1.0, 0.65, 0.5];

/// The sum of [`SEGMENT_SHARES`].
const SEGMENT_TOTAL: f64 = 2.15;

/// What each finger's length is as a share of the middle finger's, from the index out to
/// the little finger.
const FINGER_SHARES: [f64; 4] = [0.92, 1.0, 0.95, 0.75];

/// How thick a finger is at its knuckle as a share of the palm's width, from the index out
/// to the little finger: about half of the palm's width across the four in all.
const FINGER_THICKNESS: [f64; 4] = [0.118, 0.122, 0.116, 0.100];

/// How far in from the palm's thumb side each finger's middle is, in metres, for an 18 cm
/// hand: from the index out to the little finger.
pub(super) const FINGER_INSET: [f64; 4] = [0.0130, 0.0310, 0.0490, 0.0660];

/// How far below the palm's end each finger's knuckle is, in metres: the middle finger
/// runs a little past the others and the little finger stops short.
const KNUCKLE_DROP: [f64; 4] = [0.0, -0.003, 0.0, 0.007];

/// How the fingers are bent when the hand hangs, in radians at the knuckle, at the next
/// joint and at the last: about 30°, 40° and 15°, the cascade of a relaxed hand, whose
/// fingers curl in more from the index to the little finger. At 15°, 20° and 10° the
/// fingers stood nearly straight, and with the little finger leaning out the hand read as
/// splayed.
const CURL: [f64; 3] = [0.524, 0.698, 0.262];

/// How much more the little finger curls than the others, in radians over its joints: the
/// smallest finger folds in the furthest.
const LITTLE_CURL: [f64; 3] = [0.06, 0.05, 0.0];

/// How far each finger leans to its own side, in metres of sideways travel per metre of
/// finger, from the index out to the little finger: a resting hand's fingers are not quite
/// parallel.
const FINGER_LEAN: [f64; 4] = [0.06, 0.0, -0.05, -0.16];

/// How far a finger swells at a joint, as a share of its own thickness: a knuckle.
const KNUCKLE_SWELL: f64 = 0.14;

/// How much thinner a finger is at its tip than at its knuckle, as a share of that
/// thickness.
const FINGER_TAPER: f64 = 0.44;

/// The thumb's two segments, in metres, for an 18 cm hand: from the joint at its base out
/// to its tip.
const THUMB_SEGMENTS: [f64; 2] = [0.052, 0.044];

/// How far from the fingers the thumb points, in radians: about 40°.
const THUMB_FROM_FINGERS: f64 = 0.7;

/// How thick the thumb is at its base, as a share of the palm's width.
const THUMB_THICKNESS: f64 = 0.15;

/// How far out of the palm the thumb's line leans, as a share of its spread sideways: a
/// thumb rests on the fingers' side of the palm, not behind it.
const THUMB_OUT: f64 = 0.55;

/// Where the thumb joins the palm, for an 18 cm hand: out along the thumb's side, down
/// from the wrist crease, and out of the palm, in metres.
const THUMB_BASE: Vec3 = Vec3::new(0.030, -0.030, 0.008);

/// How much the thumb's first joint turns toward the palm when the hand hangs, in radians.
const THUMB_BEND: f64 = 0.25;

/// How much it turns when the hand holds a handle: across the shaft, opposite the fingers.
const THUMB_BEND_HOLDING: f64 = 1.05;

/// How far round a handle a closed finger turns, in radians: a little over half a turn.
const WRAP: f64 = 3.6;

/// Where along that turn each point of a closed finger's middle line lies, as a share of
/// [`WRAP`]: at the knuckle, then at each joint and the part between.
const WRAP_SHARES: [f64; 5] = [0.0, 0.34, 0.5, 0.72, 0.94];

/// How wide the block of four fingers is, as a share of the palm's width: they fill it.
const BLOCK_WIDTH: f64 = 0.86;

/// How thick the block of four fingers is, as a share of the palm's width.
const BLOCK_DEPTH: f64 = 0.14;

/// How many sides round a mitt, further off than a street.
const MITT_SIDES: usize = 6;

/// How many sides round a finger up close.
const FINGER_SIDES: usize = 8;

/// Adds one finger or the thumb to `mesh`, as a round tapered tube.
pub(super) fn add_line(
  mesh: &mut LifeMesh,
  detail: &Detail,
  side: f64,
  line: &[(Vec3, f64)],
  hung: Hung,
) {
  let thinned;
  let line = if far(detail) {
    thinned = coarse(line);
    thinned.as_slice()
  } else {
    line
  };

  mesh.add(
    &put(tube(line, detail.sides(FINGER_SIDES)), side),
    &skin(),
    Shading::Round,
    hung,
  );
}

/// Adds the four fingers as one block, across a street: a rounded slab down the middle
/// finger's line, as wide as the four fingers together, so that a hand seen from there is
/// still a hand.
pub(super) fn add_block(
  mesh: &mut LifeMesh,
  detail: &Detail,
  side: f64,
  line: &[(Vec3, f64)],
  palm: &Palm,
  hung: Hung,
) {
  add_slab(mesh, detail, side, line, palm, FINGER_SIDES, hung);
}

/// True when the hand is drawn from further off than a street: a palm and a mitt are all
/// that shows.
pub(super) fn far(detail: &Detail) -> bool {
  detail.lod >= Lod::Far
}

/// The line cut down to its two ends, for a hand drawn from far off: one tapered band where
/// a finger had seven.
fn coarse(line: &[(Vec3, f64)]) -> Vec<(Vec3, f64)> {
  let last = line.len().saturating_sub(1);

  if last < 2 {
    return line.to_vec();
  }

  vec![line[0], line[last]]
}

/// Adds a mitt, further off than a street: one tapered slab where the fingers are, with no
/// joints at all.
pub(super) fn add_mitt(
  mesh: &mut LifeMesh,
  detail: &Detail,
  side: f64,
  line: &[(Vec3, f64)],
  palm: &Palm,
  hung: Hung,
) {
  add_slab(mesh, detail, side, line, palm, MITT_SIDES, hung);
}

/// Adds the four fingers as one tapered slab down `line`, `sides` sides round it up close.
fn add_slab(
  mesh: &mut LifeMesh,
  detail: &Detail,
  side: f64,
  line: &[(Vec3, f64)],
  palm: &Palm,
  sides: usize,
  hung: Hung,
) {
  let outline = rounded_rectangle(
    palm.width * BLOCK_WIDTH / 2.0,
    palm.width * BLOCK_DEPTH / 2.0,
    detail.sides(sides),
  );
  let thinned;
  let line = if far(detail) {
    thinned = coarse(line);
    thinned.as_slice()
  } else {
    line
  };
  let stations: Vec<Station> = line
    .iter()
    .map(|&(at, radius)| Station {
      at,
      scale: radius / (palm.width * FINGER_THICKNESS[1] / 2.0),
    })
    .collect();

  mesh.add(
    &put(sweep(&outline, &stations, Vec3::Z, false), side),
    &skin(),
    Shading::Round,
    hung,
  );
}

/// A flat outline of a rounded rectangle, half `half_width` across and half `half_depth`
/// deep, of `sides` points.
fn rounded_rectangle(half_width: f64, half_depth: f64, sides: usize) -> Vec<(f64, f64)> {
  let round = 2.0 / PALM_SQUARENESS;

  (0..sides.max(3))
    .map(|step| {
      let angle = TAU * real(step) / real(sides.max(3));
      let (sine, cosine) = angle.sin_cos();

      (
        half_width * cosine.signum() * cosine.abs().powf(round),
        half_depth * sine.signum() * sine.abs().powf(round),
      )
    })
    .collect()
}

/// The middle line of the finger at `at` (0 the index, 3 the little finger): its points
/// and its thickness there, from the knuckle to the tip. When the hand hangs the finger
/// curls gently; when it holds a handle the finger is a ring round the handle, its inner
/// surface on it.
pub(super) fn finger_line(
  palm: &Palm,
  size: HandSize,
  at: usize,
  out: f64,
  grip: HandGrip,
) -> Vec<(Vec3, f64)> {
  let scale = size.width / HandSize::SHARED.width;
  let thickness = palm.width * FINGER_THICKNESS[at] / 2.0;
  let length = size.length * MIDDLE_FINGER_SHARE * FINGER_SHARES[at];
  let knuckle = Vec3::new(
    palm.width / 2.0 - out * scale,
    -palm.length + KNUCKLE_DROP[at],
    palm.depth * 0.1,
  );

  match grip {
    HandGrip::Relaxed => {
      let little = if at == 3 { 1.0 } else { 0.0 };
      let bends = [
        CURL[0] + LITTLE_CURL[0] * little,
        CURL[1] + LITTLE_CURL[1] * little,
        CURL[2] + LITTLE_CURL[2] * little,
      ];
      let segments = SEGMENT_SHARES.map(|share| length * share / SEGMENT_TOTAL);

      curled(knuckle, segments, bends, FINGER_LEAN[at], thickness)
    }
    HandGrip::Holding => wrapped(knuckle, -palm.length, thickness),
  }
}

/// A finger curling from `knuckle`, along `segments` metres, bending `bends` radians at each
/// joint toward the palm, leaning `lean` metres sideways per metre, `thickness` metres
/// thick at the knuckle.
fn curled(
  knuckle: Vec3,
  segments: [f64; 3],
  bends: [f64; 3],
  lean: f64,
  thickness: f64,
) -> Vec<(Vec3, f64)> {
  let taper = [1.0, 0.93, 0.87, 0.63];
  let mut line = vec![(knuckle, thickness)];
  let mut at = knuckle;
  let mut turned = 0.0;

  for (joint, &segment) in segments.iter().enumerate() {
    turned += bends[joint];

    let along = along_the_finger(lean, turned);
    let end = at + along * segment;
    let thin = thickness * taper[joint + 1];

    line.push((at + along * (segment * 0.5), thin * 0.97));
    line.push((end, thin * (1.0 + KNUCKLE_SWELL)));
    at = end;
  }

  // The finger ends round: the last short piece of it closes to a point.
  let along = along_the_finger(lean, turned);
  let tip = thickness * taper[3];

  line.push((at + along * (tip * 0.6), tip));
  line.push((at + along * (tip * 1.3), 0.0));
  line
}

/// The direction a finger runs, `lean` metres sideways per metre and `turned` radians from
/// straight down toward the palm.
fn along_the_finger(lean: f64, turned: f64) -> Vec3 {
  Vec3::new(lean, -turned.cos(), turned.sin()).unit_or(Vec3::new(0.0, -1.0, 0.0))
}

/// A finger closed round a handle of [`HANDLE_RADIUS`] whose middle line runs across the
/// hand at `down` metres below the wrist crease: its points lie on a ring about that line, at
/// the finger's own place across the hand, so that its inner surface rests on the handle.
fn wrapped(knuckle: Vec3, down: f64, thickness: f64) -> Vec<(Vec3, f64)> {
  let around = HANDLE_RADIUS + thickness * 1.05;
  let mut line = Vec::with_capacity(WRAP_SHARES.len() + 1);

  for &share in &WRAP_SHARES {
    line.push((
      round_the_handle(knuckle.x, down, around, share),
      thickness * (1.0 - FINGER_TAPER * share),
    ));
  }

  // The fingertip, at the end of the turn, comes to a point.
  line.push((round_the_handle(knuckle.x, down, around, 1.0), 0.0));

  line
}

/// A point `around` metres from the handle's middle line, `share` of the way round it from
/// the palm's side: at the height `down` metres below the wrist crease, across at `across`.
fn round_the_handle(across: f64, down: f64, around: f64, share: f64) -> Vec3 {
  let angle = WRAP * share;

  Vec3::new(
    across,
    down - around * angle.sin(),
    HANDLE_OUT - around * angle.cos(),
  )
}

/// The thumb's middle line for a hand of `size`, held as `grip` says: two segments joined
/// low on the palm's thumb side and pointing about 40° from the fingers. Holding, the thumb
/// lies across the shaft opposite the fingers.
pub(super) fn thumb_line(palm: &Palm, size: HandSize, grip: HandGrip) -> Vec<(Vec3, f64)> {
  let thickness = palm.width * THUMB_THICKNESS / 2.0;
  let base = Vec3::new(
    THUMB_BASE.x * (size.width / HandSize::SHARED.width),
    THUMB_BASE.y * (palm.length / HandSize::SHARED.palm()),
    THUMB_BASE.z,
  );
  let along = Vec3::new(
    THUMB_FROM_FINGERS.sin(),
    -THUMB_FROM_FINGERS.cos(),
    THUMB_OUT * THUMB_FROM_FINGERS.sin(),
  )
  .unit_or(Vec3::new(0.0, -1.0, 0.0));
  let bend = match grip {
    HandGrip::Relaxed => THUMB_BEND,
    HandGrip::Holding => THUMB_BEND_HOLDING,
  };
  let first = base + along * THUMB_SEGMENTS[0];
  let second_along = Vec3::new(along.x, -along.y.abs() * bend.cos(), bend.sin()).unit_or(along);
  let second = first + second_along * THUMB_SEGMENTS[1];

  vec![
    (base, thickness),
    (base + along * (THUMB_SEGMENTS[0] * 0.5), thickness * 0.98),
    (first, thickness * 1.08),
    (
      first + second_along * (THUMB_SEGMENTS[1] * 0.55),
      thickness * 0.86,
    ),
    (second, thickness * 0.62),
    (second + second_along * (thickness * 0.6), 0.0),
  ]
}
