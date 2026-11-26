//! The waystone nearest a place. Mirrors `nearestGate` in `renderer/waystone-gates.js`.

use world::Manifest;
use world::js_number::hypot;
use world::wrap::nearest_wrapped_delta;

use super::gate_rings::GateRings;

/// The nearest waystone and how far off it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearestGate {
  /// The stone's place in the rings' stones.
  pub stone: usize,
  /// How far off it is, in meters, the nearest way round the map.
  pub meters: f64,
}

/// Finds the waystone nearest a place, in tiles, which need not be wrapped. Of two as
/// near as each other, the first. `None` for a world with no waystones, or a place that
/// is not a number (a stone of -1 and a distance of infinity in the JavaScript).
pub fn nearest_gate(manifest: &Manifest, rings: &GateRings, x: f64, y: f64) -> Option<NearestGate> {
  let mut nearest: Option<NearestGate> = None;

  for (stone, candidate) in rings.stones.iter().enumerate() {
    let meters = hypot(
      nearest_wrapped_delta(candidate.x, x, f64::from(manifest.width_tiles)),
      nearest_wrapped_delta(candidate.y, y, f64::from(manifest.height_tiles)),
    ) * manifest.tile_size_meters;

    if meters < nearest.map_or(f64::INFINITY, |found| found.meters) {
      nearest = Some(NearestGate { stone, meters });
    }
  }

  nearest
}
