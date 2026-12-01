//! What the readout is told about whoever the picture follows.

use render::Camera;

use super::room_words::room_path;
use crate::player::Player;

/// What the readout says of whoever the picture follows: the avatar, or a camera flying a
/// route by itself.
#[derive(Debug, Clone, PartialEq)]
pub struct HudFacts {
  /// Where it is, in tiles east of the map's west edge.
  pub x_tiles: f64,
  /// Where it is, in tiles south of the map's north edge.
  pub y_tiles: f64,
  /// How high it is, in meters above sea level.
  pub altitude_meters: f64,
  /// How fast it is moving, in tiles a second.
  pub speed_tiles: f64,
  /// True in the air.
  pub flying: bool,
  /// True under the sea.
  pub submerged: bool,
  /// True in the water.
  pub swimming: bool,
  /// What its movement has to say ("too steep"), or an empty string.
  pub notice: &'static str,
  /// How many tiles the view spans.
  pub view_width_tiles: f64,
  /// The way into the room it is in ("inn › tap room"), or `None` out of doors.
  pub room: Option<String>,
  /// Whether it stands at the mouth of a cave or a ruin, where E goes down.
  pub at_mouth: bool,
}

impl HudFacts {
  /// The avatar and the camera that follows it.
  #[must_use]
  pub fn of_player(player: &Player) -> Self {
    let avatar = player.avatar();

    Self {
      x_tiles: avatar.x,
      y_tiles: avatar.y,
      altitude_meters: avatar.altitude,
      speed_tiles: avatar.speed,
      flying: avatar.flying,
      submerged: avatar.submerged,
      swimming: avatar.swimming,
      notice: avatar.notice.text(),
      view_width_tiles: player.rig().view_width_tiles(),
      room: player
        .below()
        .map(|below| below.title().to_owned())
        .or_else(|| player.room_in().map(|(kind, room)| room_path(kind, room))),
      at_mouth: player.below().is_none() && player.mouth_at().is_some(),
    }
  }

  /// A camera flying by itself at `speed_meters` a second over a map of `tile_meters`
  /// tiles, in a picture whose width over height is `aspect`. Its view is as wide as the
  /// picture spans at sea level straight below it.
  #[must_use]
  pub fn of_camera(camera: &Camera, speed_meters: f64, tile_meters: f64, aspect: f64) -> Self {
    let (across, _) = Camera::half_extents(aspect);

    Self {
      x_tiles: camera.east_meters / tile_meters,
      y_tiles: camera.south_meters / tile_meters,
      altitude_meters: camera.height_meters,
      speed_tiles: speed_meters / tile_meters,
      flying: true,
      submerged: false,
      swimming: false,
      notice: "",
      view_width_tiles: (across + across) * camera.height_meters.max(0.0) / tile_meters,
      room: None,
      at_mouth: false,
    }
  }
}
