//! Where smoke rises from a settlement. Mirrors `chimneysOf` in
//! `renderer/chunk-fixture-sites.js`.

use world::js_number::{cos, sin};

use crate::chunk_place::ChunkPlace;

/// Where smoke rises from a town, as offsets from its middle in meters: east, up and
/// south before the town is turned. Same values as `HEARTHS.town` in
/// chunk-fixture-sites.js.
const TOWN_HEARTHS: [[f64; 3]; 3] = [[-2.1, 5.6, -2.8], [3.6, 5.8, -3.0], [-2.0, 5.5, 2.2]];

/// The same for a village. Same values as `HEARTHS.village` in chunk-fixture-sites.js.
const VILLAGE_HEARTHS: [[f64; 3]; 2] = [[-1.6, 5.4, -1.8], [3.0, 5.6, -1.2]];

/// The hearths of a kind of landmark; none for whatever is no town and no village.
fn hearths_of(kind: &str) -> &'static [[f64; 3]] {
  match kind {
    "town" => &TOWN_HEARTHS,
    "village" => &VILLAGE_HEARTHS,
    _ => &[],
  }
}

/// Says where smoke rises from a settlement: the top of each chimney, in meters. `kind`
/// is what the landmark is, `turn` how far it is turned about the vertical, in radians,
/// and `place` where it stands. Smoke from a hearth is how a settlement is first seen
/// from far off. Empty for whatever has no hearth.
pub fn chimneys_of(kind: &str, turn: f64, place: ChunkPlace) -> Vec<ChunkPlace> {
  hearths_of(kind)
    .iter()
    .map(|&[dx, dy, dz]| {
      let cos = cos(turn);
      let sin = sin(turn);

      ChunkPlace {
        x: place.x + dx * cos + dz * sin,
        y: place.y + dy,
        z: place.z - dx * sin + dz * cos,
      }
    })
    .collect()
}
