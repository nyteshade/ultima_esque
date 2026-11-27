//! Where a settlement's pier meets the shore and where its lighthouse stands. Mirrors
//! `renderer/harbour-site.js`.

use crate::spot::Spot;
use std::f64::consts::PI;
use world::js_number::{cos, min, sin};
use world::{Landmark, Manifest, WorldSampler};

/// How far a pier runs out from the shore, in meters. The pier model is built to match.
/// Same value as `PIER_LENGTH` in harbour-site.js.
pub const PIER_LENGTH: f64 = 16.0;

/// Kinds of settlement that build a pier when the sea is close by. Same values as
/// `PORTS` in harbour-site.js.
const PORTS: [&str; 2] = ["town", "village"];

/// The kind of settlement that also builds a lighthouse. Same value as the `'town'` in
/// `lighthouseSite`.
const LIGHTHOUSE_PORT: &str = "town";

/// Nearest the shore is looked for, in tiles from the settlement. Same value as
/// `NEAREST_REACH` in harbour-site.js.
const NEAREST_REACH: f64 = 1.2;

/// Farthest the shore is looked for, in tiles. Same value as `FARTHEST_REACH` in
/// harbour-site.js.
const FARTHEST_REACH: f64 = 6.0;

/// How much farther each ring of the search is than the last, in tiles, and how far
/// beyond the shore point the water's edge must be. Same value as `REACH_STEP` in
/// harbour-site.js.
const REACH_STEP: f64 = 0.4;

/// Rings in the search: every [`REACH_STEP`] from [`NEAREST_REACH`] to
/// [`FARTHEST_REACH`], both ends included, which is 13. Worked out as `RINGS` in
/// harbour-site.js works it out: the span over the step, rounded to the nearest whole
/// number (the quotient is a hair off 12), and one more for the first ring.
///
/// The rings are counted and each one's reach worked out from its number. Adding the
/// step to a running reach instead drifts, and the thirteenth sum lands a hair above 6,
/// so a loop that tested it against 6 stopped at 5.6.
#[expect(
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  reason = "a dozen rings: the quotient is small and positive, and adding a half then \
            dropping the fraction is how it is rounded"
)]
const RINGS: u32 = ((FARTHEST_REACH - NEAREST_REACH) / REACH_STEP + ROUND_UP_FROM) as u32 + 1;

/// Added before the fraction is dropped, so the quotient is rounded to the nearest whole
/// number: `Math.round` for a positive number.
const ROUND_UP_FROM: f64 = 0.5;

/// Compass points tried on each ring. Same value as `COMPASS_POINTS` in harbour-site.js.
const COMPASS_POINTS: u32 = 16;

/// A full turn is this many times pi, in radians. Same value as `Math.PI * 2`.
const PIS_IN_A_TURN: f64 = 2.0;

/// The ground at the pier's far end must be below this, in tiles: deep enough to moor
/// in. Same value as `MOORING_BELOW` in harbour-site.js.
const MOORING_BELOW: f64 = -0.3;

/// The ground where the pier starts must be above this, in tiles. Same value as
/// `SHORE_ABOVE` in harbour-site.js.
const SHORE_ABOVE: f64 = -0.02;

/// The ground one step out from where the pier starts must be below this, in tiles, so
/// the pier starts at the water's edge. Same value as `EDGE_BELOW` in harbour-site.js.
const EDGE_BELOW: f64 = 0.02;

/// The lighthouse stands this far along the shore from the root of the pier, in meters.
/// Same value as `LIGHTHOUSE_ALONG` in harbour-site.js; the harbour's picture puts the
/// tower there in the pier's own frame.
pub const LIGHTHOUSE_ALONG: f64 = 13.0;

/// The lighthouse stands this far back from the water, in meters. Same value as
/// `LIGHTHOUSE_BACK` in harbour-site.js.
pub const LIGHTHOUSE_BACK: f64 = 5.0;

/// The lighthouse's ground must be this far above the sea, in tiles, to be out of the
/// tide. Same value as `LIGHTHOUSE_DRY` in harbour-site.js.
const LIGHTHOUSE_DRY: f64 = 0.03;

/// Where a pier meets the shore and which way it runs out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shore {
  /// Across the map, in tiles.
  pub x: f64,
  /// Down the map, in tiles.
  pub y: f64,
  /// The way the pier runs out, in radians about the vertical: 0 runs toward +y, a
  /// quarter turn toward +x.
  pub turn: f64,
}

/// The reach of each ring of the search, in tiles, nearest first: the last is
/// [`FARTHEST_REACH`], give or take the last place of a double.
pub fn ring_reaches() -> impl Iterator<Item = f64> {
  (0..RINGS).map(|ring| NEAREST_REACH + f64::from(ring) * REACH_STEP)
}

/// Looks outward from a settlement, ring by ring and compass point by compass point,
/// for the nearest water deep enough to moor in. Each look begins at the edge of the
/// settlement's `ground`, which is half its footprint along the map's x and y; `pier` is how far the pier runs out, in tiles. `None` if the
/// sea is too far.
fn find_shore(
  sampler: &WorldSampler<'_>,
  x: f64,
  y: f64,
  pier: f64,
  ground: (f64, f64),
) -> Option<Shore> {
  let (half_x, half_y) = ground;
  let covers = half_x > 0.0 && half_y > 0.0;

  for ring_reach in ring_reaches() {
    for step in 0..COMPASS_POINTS {
      let turn = f64::from(step) / f64::from(COMPASS_POINTS) * PI * PIS_IN_A_TURN;
      let dx = sin(turn);
      let dy = cos(turn);
      // How far the footprint's edge is from its middle, looking this way.
      let wall = if covers {
        min(half_x / dx.abs(), half_y / dy.abs())
      } else {
        0.0
      };
      let reach = wall + ring_reach;
      let end = reach + pier;
      let edge = reach + REACH_STEP;

      if sampler.height_at(x + dx * end, y + dy * end) < MOORING_BELOW
        && sampler.height_at(x + dx * reach, y + dy * reach) > SHORE_ABOVE
        && sampler.height_at(x + dx * edge, y + dy * edge) < EDGE_BELOW
      {
        return Some(Shore {
          x: x + dx * reach,
          y: y + dy * reach,
          turn,
        });
      }
    }
  }

  None
}

/// Finds where a settlement's pier meets the shore. `None` if the landmark is no port or
/// the sea is too far.
///
/// The manifest gives the size of a tile: the pier is [`PIER_LENGTH`] meters long
/// whatever that is. Both the picture of the harbour and the collision against its
/// lighthouse ask here.
pub fn harbour_shore(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  landmark: &Landmark,
) -> Option<Shore> {
  if !PORTS.contains(&landmark.kind.as_str()) {
    return None;
  }

  find_shore(
    sampler,
    landmark.x,
    landmark.y,
    PIER_LENGTH / manifest.tile_size_meters,
    landmark.half_extent_on_map(),
  )
}

/// Finds where a harbour town's lighthouse stands: a little way along the shore from the
/// pier and back from the water, if the ground there is above the tide. `None` if the
/// landmark is not a town with a harbour or has no dry ground there.
pub fn lighthouse_site(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  landmark: &Landmark,
) -> Option<Spot> {
  if landmark.kind != LIGHTHOUSE_PORT {
    return None;
  }

  let shore = harbour_shore(manifest, sampler, landmark)?;
  let along = LIGHTHOUSE_ALONG / manifest.tile_size_meters;
  let back = LIGHTHOUSE_BACK / manifest.tile_size_meters;
  let x = shore.x + cos(shore.turn) * along - sin(shore.turn) * back;
  let y = shore.y - sin(shore.turn) * along - cos(shore.turn) * back;

  (sampler.height_at(x, y) > manifest.sea_level + LIGHTHOUSE_DRY).then_some(Spot { x, y })
}
