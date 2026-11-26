//! The shape of a stone: a lump with flat faces broken into it, bedded in layers and
//! sunk a little into the ground.

use crate::math::Vec3;
use crate::shape::{Shape, lump};

use super::dice::Dice;

/// What sets one kind of stone apart from another, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct StoneLook {
  /// Half its size east to west.
  pub(super) half_width: f64,
  /// Half its size north to south.
  pub(super) half_depth: f64,
  /// Its height above the ground.
  pub(super) height: f64,
  /// How far out of round it swells, as a share of its radius.
  pub(super) lumpiness: f64,
  /// How many flat faces are broken into it.
  pub(super) facets: usize,
  /// How far each bed of rock stands out from the next, as a share of the radius.
  pub(super) ledge: f64,
  /// How many cracks run round it.
  pub(super) cracks: usize,
}

/// The nearest a facet's plane comes to the middle of the stone, as a share of its
/// radius: closer would slice the stone in half rather than break a face on it.
const FACET_NEAR: f64 = 0.72;

/// The farthest a facet's plane lies from the middle, as a share of the radius: past
/// this it would only graze a swelling.
const FACET_FAR: f64 = 0.95;

/// How far the bedding leans from level, as a share: beds are seldom quite flat.
const BEDDING_TILT: f64 = 0.25;

/// Thickness of one bed of rock, as a share of the stone's radius: three or four beds
/// show on a stone.
const BED_THICKNESS: f64 = 0.45;

/// The share of each bed that stands proud; the rest is weathered back.
const PROUD_SHARE: f64 = 0.55;

/// How far each point is chipped in or out, as a share of its distance from the middle:
/// the grain of a broken face.
const GRIT: f64 = 0.02;

/// Half the width of a crack, as a share of the radius.
const CRACK_WIDTH: f64 = 0.16;

/// How deep a crack goes, as a share of the radius: past the glowing core of an ember
/// rock, which is built to 0.7 of the stone.
const CRACK_DEPTH: f64 = 0.5;

/// The share of a stone's whole height that lies below where it is cut off flat: a
/// resting stone is widest near the ground, not at its middle.
const BURIED_SHARE: f64 = 0.3;

/// How far the flat underside lies below the ground, as a share of the height above it,
/// so no daylight shows under a stone on a slope. The browser version sank every prop
/// 0.05 m.
const SINK_SHARE: f64 = 0.08;

/// A stone as shaped, with what its painter needs to follow its beds.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stone {
  /// The closed shape, standing with its flat underside just below y = 0.
  pub(super) shape: Shape,
  /// The direction across the beds, one metre long.
  pub(super) bedding: Vec3,
  /// Thickness of one bed, in metres.
  pub(super) bed: f64,
}

/// Shapes a stone: a lump cut `cuts` times, with facets, beds and cracks, fitted to the
/// look's size.
pub(super) fn stone(look: &StoneLook, cuts: u32, dice: &mut Dice) -> Stone {
  let facets: Vec<(Vec3, f64)> = (0..look.facets)
    .map(|_| (dice.direction(), dice.between(FACET_NEAR, FACET_FAR)))
    .collect();
  let cracks: Vec<Vec3> = (0..look.cracks).map(|_| dice.direction()).collect();
  let bedding = (Vec3::Y + dice.direction() * BEDDING_TILT).unit_or(Vec3::Y);
  let seed = dice.seed();
  let rough = lump(1.0, cuts, look.lumpiness, seed)
    .bent(|point| {
      // Break the flat faces: whatever lies beyond a plane is brought back onto it.
      let faced = facets.iter().fold(point, |point, &(toward, reach)| {
        let beyond = point.dot(toward) - reach;

        if beyond > 0.0 {
          point - toward * beyond
        } else {
          point
        }
      });
      // Weather the beds: alternate layers stand proud of the ones between.
      let layer = (faced.dot(bedding) / BED_THICKNESS).rem_euclid(1.0);
      let proud = if layer < PROUD_SHARE { 1.0 } else { 0.0 };
      let level = faced - bedding * faced.dot(bedding);
      let bedded = faced + level * (look.ledge * (proud - PROUD_SHARE));
      // Open the cracks: a groove round the stone square to each crack's direction.
      let outward = bedded.unit_or(Vec3::Y);
      let deepest = cracks
        .iter()
        .map(|&square| (1.0 - outward.dot(square).abs() / CRACK_WIDTH).max(0.0))
        .fold(0.0, f64::max);

      bedded * (1.0 - CRACK_DEPTH * deepest)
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

    Vec3::new(fitted.x, lifted.max(floor), fitted.z)
  });

  // Stretching the stone stretches its beds with it: a plane's normal is carried by the
  // inverse of the stretch, and the beds thin by that vector's length.
  let carried = Vec3::new(bedding.x / fit.x, bedding.y / fit.y, bedding.z / fit.z);

  Stone {
    shape,
    bedding: carried.unit_or(Vec3::Y),
    bed: BED_THICKNESS / carried.length().max(f64::MIN_POSITIVE),
  }
}
