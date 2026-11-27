//! Where the GPU reads the cloud map for a point on the ground.

use rules::weather::cloud_lookup;

/// Where in the stored cloud map the cloud over a point lies, as the GPU reads it: across
/// and down the map, each brought within 0 to 1. `x` and `z` are the point, in meters east
/// and south, `seconds` the clouds' clock and `tiles` how large one repeat of the pattern
/// lies over the world, east and south (`rules::weather::cloud_lookup`).
///
/// The browser version stores its painted textures upside down (`flipY`), so its lookup at
/// (u, v) reads what was painted at (u, 1 − v); the map here is stored as painted, so it is
/// read there, and the clouds stand over the same places in both versions. The pattern
/// repeats at every whole number, so a lookup many repeats out is brought back in doubles
/// before it is narrowed.
#[must_use]
pub fn cloud_map_place(x: f64, z: f64, seconds: f64, tiles: [f64; 2]) -> [f64; 2] {
  let [across, down] = cloud_lookup(x, z, seconds, tiles);

  [across.rem_euclid(1.0), (1.0 - down).rem_euclid(1.0)]
}

/// How far one meter east and one meter south move the lookup of [`cloud_map_place`] across
/// and down the stored map: one repeat of the pattern for each of `tiles` meters east and
/// south, the second turned over as the map is stored.
#[must_use]
pub fn cloud_map_per_meter([east, south]: [f64; 2]) -> [f64; 2] {
  [1.0 / east, -1.0 / south]
}
