//! The lamps and the rooms near the camera, lit by the hour.

use std::sync::Arc;

use render::{Camera, Lamp, LitRoom, MOST_ROOMS};
use rules::color::srgb_to_linear;
use rules::interiors::flicker::flicker_level;
use rules::interiors::place_light::{door_daylight, fires_fed, street_lamp};
use rules::interiors::room_light::{
  DAY_IN_DECAY, DAY_IN_REACH, FLAME_DECAY, FLAME_REACH, STREET_LAMP_DECAY, STREET_LAMP_REACH,
};
use world::wrap::nearest_wrapped_delta;

use super::listed_lights::{LampKind, ListedLamp, listed_lights};
use crate::game_error::GameError;
use crate::land::Land;

/// How far round the camera the rooms and lamps are listed, in meters: a town's longest
/// side and a little (`models::Site`'s town is 116 m), so that from anywhere in a town
/// every lamp of it is listed. The frame lights with the nearest of them
/// (`render::MOST_LAMPS`, `render::MOST_ROOMS`).
const LISTED_REACH: f64 = 120.0;

/// How far the camera moves before the rooms and lamps round it are listed again, in
/// meters: about a room's width, so the nearest rooms stay the ones listed as the camera
/// walks through a building.
const LISTED_AGAIN_AFTER: f64 = 6.0;

/// The lamps and the rooms near the camera, each frame lit as the browser version lights
/// a place (`renderer/interiors/build-plan.js`): flames that waver (`flicker_level`) and
/// burn low while a household sleeps (`fires_fed`), the day at each room's largest opening
/// (`door_daylight`), and street lamps after dark (`street_lamp`).
pub struct RoomLights {
  /// What stands on the land, or `None` on bare ground, where nothing is lit.
  land: Option<Arc<Land>>,
  /// Where the rooms and lamps were last listed round, in meters east and south.
  listed: Option<(f64, f64)>,
  /// The rooms listed, the nearest first.
  rooms: Vec<LitRoom>,
  /// The lamps listed, the nearest first.
  listed_lamps: Vec<ListedLamp>,
  /// This frame's lamps.
  lamps: Vec<Lamp>,
}

impl RoomLights {
  /// The lamps and rooms of `land`; none on bare ground.
  #[must_use]
  pub fn new(land: Option<Arc<Land>>) -> Self {
    Self {
      land,
      listed: None,
      rooms: Vec::new(),
      listed_lamps: Vec::new(),
      lamps: Vec::new(),
    }
  }

  /// Lights the lamps for `camera` at `hour`
  /// o'clock, `seconds` into the weather's clock, with daylight `day` (0 night to 1 day)
  /// and the sky letting through `sun` of the sun (0–1). The rooms and lamps are listed
  /// again once the camera has moved [`LISTED_AGAIN_AFTER`].
  ///
  /// # Errors
  ///
  /// [`GameError::Render`] when a settlement cannot be fitted to its ground.
  pub fn step(
    &mut self,
    camera: &Camera,
    (hour, seconds): (f64, f64),
    day: f64,
    sun: f64,
  ) -> Result<(), GameError> {
    let Some(land) = &self.land else {
      return Ok(());
    };
    let manifest = &land.world().manifest;
    let tile = manifest.tile_size_meters;
    let (width, depth) = (
      f64::from(manifest.width_tiles) * tile,
      f64::from(manifest.height_tiles) * tile,
    );
    let (east, south) = (camera.east_meters, camera.south_meters);
    let stale = self.listed.is_none_or(|(x, z)| {
      nearest_wrapped_delta(east, x, width).hypot(nearest_wrapped_delta(south, z, depth))
        > LISTED_AGAIN_AFTER
    });

    if stale {
      let (rooms, lamps) = listed_lights(land, (east, south), LISTED_REACH, MOST_ROOMS)?;

      self.rooms = rooms;
      self.listed_lamps = lamps;
      self.listed = Some((east, south));
    }

    let night = 1.0 - day;

    self.lamps.clear();
    self
      .lamps
      .extend(self.listed_lamps.iter().filter_map(|listed| {
        let (power, reach, decay) = match listed.kind {
          LampKind::Flame { index, sleepers } => (
            listed.power * flicker_level(seconds, index) * fires_fed(sleepers, hour),
            FLAME_REACH,
            FLAME_DECAY,
          ),
          LampKind::Street { index } => (
            street_lamp(seconds, index, night),
            STREET_LAMP_REACH,
            STREET_LAMP_DECAY,
          ),
          LampKind::Day => (door_daylight(day, sun), DAY_IN_REACH, DAY_IN_DECAY),
        };

        (power > 0.0).then_some(Lamp {
          at: listed.at,
          color: srgb_to_linear(listed.color),
          power,
          reach,
          decay,
          room: listed.room,
        })
      }));

    Ok(())
  }

  /// This frame's lamps, the nearest first.
  #[must_use]
  pub fn lamps(&self) -> &[Lamp] {
    &self.lamps
  }

  /// The rooms listed, the nearest first, which the lamps name.
  #[must_use]
  pub fn rooms(&self) -> &[LitRoom] {
    &self.rooms
  }
}
