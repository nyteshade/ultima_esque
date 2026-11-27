//! The shadows clouds throw on the land: how dark, how far from under the cloud, and how
//! soft at the edge. Mirrors `renderer/weather/cloud-shadow.js`.

use world::js_number::max;
use world::noise::smoothstep;

/// A cloud's shadow goes from none to full over this much thickness above the cloud's
/// edge. Same value as `SHADOW_SOFT_EDGE` in cloud-shadow.js.
pub const SHADOW_SOFT_EDGE: f64 = 0.08;

/// How much of the sunlight a cloud's shadow takes at full day under a clear sky. Same
/// value as `SHADOW_DARKEST`.
pub const SHADOW_DARKEST: f64 = 0.5;

/// How much of that an overcast takes away again: under a solid gray sky no single shadow
/// can be told from the gloom. Same value as `SHADOW_LOST_TO_GRAY`.
pub const SHADOW_LOST_TO_GRAY: f64 = 0.85;

/// The lowest the light is taken to stand, as the upward part of its unit direction, when
/// working out how far a shadow is thrown. Without it the shadows of a setting sun would
/// be thrown to the horizon and beyond. Same value as `SHADOW_LOWEST_LIGHT`.
pub const SHADOW_LOWEST_LIGHT: f64 = 0.3;

/// How dark the shadow of a cloud is: the share of sunlight a full shadow takes, 0–1,
/// when it is `day` much day, 0–1, under a sky `gray` much overcast, 0–1.
#[must_use]
pub fn cloud_shadow_strength(day: f64, gray: f64) -> f64 {
  SHADOW_DARKEST * day * (1.0 - gray * SHADOW_LOST_TO_GRAY)
}

/// How far a cloud's shadow falls from the point right under the cloud, in meters east and
/// south for each meter the cloud stands above the point it shades: the line from the
/// point toward the light meets the cloud layer that far across the ground, so a shadow on
/// a hill lies nearer under its cloud than one on the shore. The argument is the unit
/// direction toward the sun or moon: east, up, south. Mirrors `cloudShadowReach`.
#[must_use]
pub fn cloud_shadow_reach([x, y, z]: [f64; 3]) -> [f64; 2] {
  let lowest = max(SHADOW_LOWEST_LIGHT, y);

  [x / lowest, z / lowest]
}

/// How far a cloud's shadow falls from the point right under it: what to add to a point,
/// in meters east and south, to find the point under the cloud that shades it. `light` is
/// the unit direction toward the sun or moon and `above` how far the cloud layer stands
/// above the point, in meters; a point at or above the layer has no cloud over it, and
/// nothing shades it. Runs on the GPU in both versions, from [`cloud_shadow_reach`] and the
/// point's own height; this is the same figures in plain arithmetic. Mirrors
/// `cloudShadowOffset`.
#[must_use]
pub fn cloud_shadow_offset(light: [f64; 3], above: f64) -> [f64; 2] {
  let [east, south] = cloud_shadow_reach(light);

  [east * above, south * above]
}

/// How much sunlight reaches a point on the ground, as a multiplier for its colour: 1 in
/// the open down to `1 - strength` under cloud. `edge` is how thick cloud must be to show
/// ([`super::cloud_edge_for`]), `thick` how thick the cloud map is over the point, 0–1,
/// and `strength` how dark a shadow is ([`cloud_shadow_strength`]). Runs on the GPU in
/// both versions; this is the same figures in plain arithmetic.
#[must_use]
pub fn cloud_shadow_light(edge: f64, thick: f64, strength: f64) -> f64 {
  1.0 - smoothstep(edge, edge + SHADOW_SOFT_EDGE, thick) * strength
}
