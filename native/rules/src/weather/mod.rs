//! What the weather does and when: its turns, its wind, and where and when rain, cloud,
//! lightning, rainbows, the aurora and shooting stars appear. Mirrors the rules in
//! `renderer/weather/`, one rule to a file.
//!
//! - `outlook.rs`: whether the weather has driven people indoors.
//! - `weather_kind.rs`: [`WeatherKind`], the five kinds and what each settles to.
//! - `weather_state.rs`: [`Weather`], what it is now, what it is turning into and when it next
//!   changes.
//! - `wind.rs`: [`DOWNWIND`], the way the wind blows for everything it carries.
//! - `cloud_pattern.rs`: the cloud map, texel by texel, and where the wind has carried it.
//! - `cloud_look.rs`: how thick cloud must be to show, its tint and where it thins out.
//! - `cloud_shadow.rs`: the shadows clouds throw on the land.
//! - `rainfall/`: [`Rainfall`], rain, snow and blown dust in their box round the eye.
//! - `lightning.rs`: [`Lightning`], when it strikes, how its flash dies, when the thunder
//!   follows.
//! - `bolt_path/`: [`Bolt`], the path a strike takes from the cloud to the ground.
//! - `rainbow_bow.rs`: when a rainbow stands, where, and its colours.
//! - `aurora_curtains.rs`: when the aurora shows, where its curtains hang and how they
//!   glow.
//! - `shooting_star.rs`: [`ShootingStars`], when one crosses the sky and by what path.

mod aurora_curtains;
mod bolt_path;
mod cloud_look;
mod cloud_pattern;
mod cloud_shadow;
mod lightning;
pub mod outlook;
mod rainbow_bow;
mod rainfall;
mod shooting_star;
mod weather_kind;
mod weather_state;
mod wind;

pub use aurora_curtains::{
  AURORA_FROM_LATITUDE, AURORA_FULL_FROM_LATITUDE, AURORA_SHOWS_FROM, CURTAIN_HEIGHT,
  CURTAIN_LENGTH, CURTAIN_STRIPS, CURTAINS, Curtain, CurtainPlace, RAY_SLIDE, RAY_STOPS,
  RAY_TEXELS, RAYS, aurora_strength, curtain_fold, curtain_glow, curtain_place, ray_glows,
};
pub use bolt_path::{
  BOLT_FAR, BOLT_FOOT_BELOW_EYE, BOLT_GAIN, BOLT_NEAR, BOLT_POINTS, BOLT_SHOWS_FROM, BOLT_TOP,
  Bolt, BoltGlow, BoltPoint, FAR_THUNDER, KINKS, bolt_glow,
};
pub use cloud_look::{
  CLOUD_CLEAR_FROM, CLOUD_EDGE_CURVE, CLOUD_EDGE_FALL, CLOUD_HEIGHT, CLOUD_RADIUS, CLOUD_SOFT_EDGE,
  CLOUD_STORM, CLOUD_UNDERSIDE_DARK, CLOUD_UNDERSIDE_FROM, CLOUD_UNDERSIDE_FULL, CLOUD_WHITE,
  cloud_edge_for, cloud_layer_height, cloud_opacity, cloud_rim_alpha, cloud_tint, cloud_underside,
};
pub use cloud_pattern::{
  CLOUD_DRIFT, CLOUD_TEXELS, CLOUD_TILE, cloud_lookup, cloud_pixel, cloud_tiles,
};
pub use cloud_shadow::{
  SHADOW_DARKEST, SHADOW_LOST_TO_GRAY, SHADOW_LOWEST_LIGHT, SHADOW_SOFT_EDGE, cloud_shadow_light,
  cloud_shadow_offset, cloud_shadow_reach, cloud_shadow_strength,
};
pub use lightning::{
  FIRST_WAIT, FLASH_LIFE, FLICKER_MIDDLE, FLICKER_RATE, FLICKER_SWING, Flash, Lightning,
  STRIKE_WAIT, STRIKES_ABOVE, THUNDER_DELAY,
};
pub use rainbow_bow::{
  BOW_BANDS, BOW_EDGE, BOW_INNER_DEGREES, BOW_OPACITY, BOW_OUTER_DEGREES, BOW_REACH, BOW_RINGS,
  BOW_SHOWS_FROM, BowGlow, SHOWER_LINGERS, SUN_BELOW, bow_color, bow_edges, bow_glow, bow_middle,
  bow_strength, showers_after,
};
pub use rainfall::{
  DROP_COUNT, DROP_SEED, DUST_SHOWS_FROM, FALL_BELOW_EYE, FALL_HEIGHT, FALL_REACH, FULL_SIZE_FROM,
  FallKind, FallLook, Falling, Rainfall, STREAK_LEAN, ShownDrop, WIND_SLANT, drop_count,
  streak_lean, what_falls,
};
pub use shooting_star::{
  FIRST_STAR_WAIT, NIGHT_FROM, STAR_LIFE, STAR_REACH, STAR_RUN, STAR_WAIT, STAR_WAIT_RANGE,
  STREAK_LENGTH, STREAK_OPACITY, STREAK_WIDTH, ShootingStar, ShootingStars, starry_night,
};
pub use weather_kind::WeatherKind;
pub use weather_state::{
  DRY_SPARES, DRY_WIND, ODDS, PARCHED_FROM, SPELL, TURN, TURN_PACE, Weather, kind_for, turn_share,
};
pub use wind::{DOWNWIND, Wind};
