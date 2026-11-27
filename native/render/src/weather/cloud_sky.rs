//! What a frame shows of the clouds and the shadows they throw.

use rules::color::Rgb;

/// The cloud layer of one frame, as the weather's rules answer it. Whoever asks for a frame
/// works each part out from `rules::weather`; this crate only draws it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CloudSky {
  /// How thick cloud must be to show, 0–1 (`rules::weather::cloud_edge_for`). 1 and above
  /// shows none.
  pub edge: f64,
  /// What the cloud map's own colour is multiplied by seen from below, in linear light
  /// (`rules::weather::cloud_tint`, warmed by a low sun).
  pub below: Rgb,
  /// The same seen from above, where the sun falls on the cloud's top whatever the
  /// weather under it.
  pub above: Rgb,
  /// How large one repeat of the cloud pattern lies over the world, in meters east and
  /// south (`rules::weather::cloud_tiles`): fitted to the map, so the clouds do not jump
  /// where it wraps.
  pub tiles: [f64; 2],
  /// How high the layer hangs, in meters above the scene's zero
  /// (`rules::weather::cloud_layer_height`).
  pub height_meters: f64,
  /// How much of the sunlight a full shadow takes, 0–1
  /// (`rules::weather::cloud_shadow_strength`).
  pub shadow_strength: f64,
  /// How far a cloud's shadow falls from the point right under it, in meters east and
  /// south, for each meter the cloud is above the point
  /// (`rules::weather::cloud_shadow_reach`).
  pub shadow_reach: [f64; 2],
  /// Whether the layer is drawn: not from under the sea, where no sky shows. Its shadows
  /// fall either way.
  pub shown: bool,
}

impl CloudSky {
  /// No cloud at all and no shadow: what a frame with no weather is drawn under, such as
  /// a model looked at alone.
  pub const NONE: Self = Self {
    edge: 1.0,
    below: [0.0; 3],
    above: [0.0; 3],
    tiles: [rules::weather::CLOUD_TILE; 2],
    height_meters: 0.0,
    shadow_strength: 0.0,
    shadow_reach: [0.0; 2],
    shown: false,
  };
}
