//! The light, the haze and the reach of the view at one moment.

use rules::atmosphere::Air;
use rules::color::Rgb;
use rules::daylight::Daylight;
use rules::fog::Fog;

/// Everything about the hour and the weather that a frame is drawn under. The rules that
/// answer each part are in `rules`; whoever asks for a frame gathers them here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneAir {
  /// Where the sun and the moon are and which of them lights the world.
  pub daylight: Daylight,
  /// What the weather makes of that light, and the colour of the haze.
  pub air: Air,
  /// How overcast the sky is, 0–1.
  pub gray: f64,
  /// How far the haze lets the eye see: through the air, or through the water when the
  /// camera is under the sea.
  pub fog: Fog,
  /// The colour the distance fades to, in linear light: the air's haze, or the sea's own
  /// colour seen from under it. The water's surface takes the air's haze at a glancing
  /// angle either way.
  pub haze_color: Rgb,
  /// Colour of the sun's or the moon's light as it reaches what is drawn, in linear light:
  /// the daylight's own, or what is left of it after passing down through the sea.
  pub light_color: Rgb,
  /// Whether the camera is under the sea's surface. The sky is then not drawn, and what
  /// would show of it is the haze.
  pub under_sea: bool,
  /// How far from the camera the thing it looks at is, in meters: the camera rig's distance
  /// behind the avatar, or the widest zoom's for the free camera. The shadows are centred
  /// that far ahead and reach further the further it is.
  pub view_distance_meters: f64,
  /// How hard the wind blows through leaves and grass, 0–1.
  pub wind: f64,
  /// The colour of window glass at this hour, in linear light
  /// (`rules::models::glass_color`).
  pub glass_color: Rgb,
  /// How strongly a window with a lamp behind it glows, 0 by day
  /// (`rules::models::window_glow`).
  pub window_glow: f64,
}
