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

use super::listed_lights::{LampKind, ListedLamp, ListedLights, listed_lights};
use super::window_lamps::{ListedWindow, listed_windows, window_lamp};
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

/// A flame weaker than this, as three.js counts a light, is a candle's, a sconce's, a
/// lantern's or a brazier's (1.6 to 6 in the models); one this strong or stronger is a
/// fire on a hearth or in a forge (13). Same value as `FIRE_FROM_POWER` in
/// `weather/hearth_smoke.rs`.
const CANDLE_BELOW_POWER: f64 = 8.0;

/// How much day comes into a room ([`day_coming_in`]) at or below which its candles burn
/// in full, and at or above which they are out: no one burns candles in a room the day
/// lights. A fire burns by day as by night, for cooking and for work.
const CANDLES_LIT_BELOW: (f64, f64) = (0.35, 0.65);

/// How much of the sun's share of the day a sky of cloud takes from a room: under full
/// cloud the day comes in at this share of its clear-sky light.
const CLOUD_DIMS_TO: f64 = 0.45;

/// The share of a room's floor its windows and doors must have for the day to light it
/// all round in full: a tenth, the glazing builders give a room to be well lit by day.
const WELL_LIT_OPENINGS: f64 = 0.1;

/// How much light all round the day gives a well-lit room in full day, as a share of the
/// full light of a room lit by its lamps (`render::LitRoom::all_round` of 1, the browser
/// version's room light): daylight indoors is several times the light of a lamp-lit room,
/// and held to that, a chapel at noon with its candles out was gloomier than by night.
const DAY_ALL_ROUND: f64 = 2.0;

/// How much day comes into a room, 0-1, when it is `day` (0 night to 1 day) under a sky
/// letting through `sun` of the sun.
fn day_coming_in(day: f64, sun: f64) -> f64 {
  day * (CLOUD_DIMS_TO + (1.0 - CLOUD_DIMS_TO) * sun.clamp(0.0, 1.0))
}

/// How fully a candle burns, 0-1, when `coming_in` of the day comes into its room.
fn candles_lit(coming_in: f64) -> f64 {
  let (dim, light) = CANDLES_LIT_BELOW;
  let out = ((coming_in - dim) / (light - dim)).clamp(0.0, 1.0);

  1.0 - out * out * (3.0 - 2.0 * out)
}

/// The strength of lamps, as three.js counts a light, for each square meter of a room's
/// floor that lights the room all round as fully as the browser version's room light
/// (`rules::interiors::room_light::ROOM_AMBIENT` and `ROOM_HEMISPHERE`): a cottage's
/// hearth (13) over its 25 square meters, or a tap room's hearth and candles (about 20)
/// over 80, light their rooms fully; a great hall of 360 square meters by its hearth,
/// chandelier and candles (about 32) is lit a third as much all round.
const FULL_LIGHT_PER_SQUARE_METER: f64 = 0.25;

/// The least a room is lit all round, as a share of full: a room with no lamp lit and no
/// day coming in is all but dark, lit by what the night lets through its windows and what
/// spills in from its neighbours.
const LEAST_ROOM_LIGHT: f64 = 0.04;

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
  /// The lit windows listed, the nearest first.
  listed_windows: Vec<ListedWindow>,
  /// The area of each listed room's windows and doors in its outside walls, square
  /// meters, in the rooms' order.
  openings: Vec<f64>,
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
      listed_windows: Vec::new(),
      openings: Vec::new(),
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
      let ListedLights {
        rooms,
        openings,
        lamps,
        whole,
      } = listed_lights(land, (east, south), LISTED_REACH, MOST_ROOMS)?;
      let (windows, windows_whole) = listed_windows(land, (east, south), LISTED_REACH)?;

      self.rooms = rooms;
      self.openings = openings;
      self.listed_lamps = lamps;
      self.listed_windows = windows;
      let whole = whole && windows_whole;
      // What was not built yet is listed when the frame after finds it built.
      self.listed = whole.then_some((east, south));
    }

    let night = 1.0 - day;
    let coming_in = day_coming_in(day, sun);

    self.lamps.clear();
    self
      .lamps
      .extend(self.listed_lamps.iter().filter_map(|listed| {
        // Its strength now, how much of its full strength that is, its reach and falloff.
        let (power, share, reach, decay) = match listed.kind {
          LampKind::Flame { index, sleepers } => {
            let lit = if listed.power < CANDLE_BELOW_POWER {
              candles_lit(day_coming_in(day, sun))
            } else {
              1.0
            };
            let share = flicker_level(seconds, index) * fires_fed(sleepers, hour) * lit;

            (listed.power * share, share, FLAME_REACH, FLAME_DECAY)
          }
          LampKind::Street { index } => {
            let full = street_lamp(seconds, index, 1.0);
            let power = street_lamp(seconds, index, night);

            (
              power,
              power / full.max(f64::MIN_POSITIVE),
              STREET_LAMP_REACH,
              STREET_LAMP_DECAY,
            )
          }
          LampKind::Day => (door_daylight(day, sun), 1.0, DAY_IN_REACH, DAY_IN_DECAY),
        };

        (power > 0.0).then_some(Lamp {
          at: listed.at,
          color: srgb_to_linear(listed.color),
          power,
          reach,
          decay,
          room: listed.room,
          radius: listed.radius,
          // The flame grows and shrinks with the light it gives, as it wavers and as the
          // fire is banked: its area with the light, so each side with the root of it.
          flame: listed.flame.map(|side| side * share.max(0.0).sqrt()),
          facing: listed.facing,
          window: false,
        })
      }));

    // Every lit window throws its light out into the street, after the street lamps and the
    // fires, so that a list that fills up keeps the lamps that light the way first.
    self.lamps.extend(
      self
        .listed_windows
        .iter()
        .filter_map(|window| window_lamp(window, night, hour)),
    );

    // A room is lit all round by its own lamps' light, thrown back from its walls, floor and
    // ceiling: as much as its lamps give for its floor's size.
    for (place, room) in self.rooms.iter_mut().enumerate() {
      let power: f64 = self
        .lamps
        .iter()
        .filter(|lamp| lamp.room == Some(place))
        .map(|lamp| lamp.power)
        .sum();
      let floor = (room.half[0] - room.wall) * (room.half[2] - room.wall) * 4.0;

      // And by the day its windows and doors let in, thrown about it the same way: in full
      // where they are a tenth of its floor and the day is bright.
      let openings = self.openings.get(place).copied().unwrap_or(0.0);
      let by_day = (openings / (WELL_LIT_OPENINGS * floor.max(1.0))).min(1.0) * coming_in;
      let by_lamps =
        (power / (FULL_LIGHT_PER_SQUARE_METER * floor.max(1.0))).clamp(LEAST_ROOM_LIGHT, 1.0);

      room.all_round = by_lamps + DAY_ALL_ROUND * by_day;
    }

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
