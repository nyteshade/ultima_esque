//! Who is listening, and what there is to hear where they are.

use rules::atmosphere::Conditions;
use rules::audio::{IndoorListener, OutdoorListener, SoundScene, listen_indoors, listen_outdoors};
use rules::day_clock::DayClock;
use rules::daylight::Daylight;
use rules::whereabouts::whereabouts;
use world::{World, WorldSampler};

use super::heard_room::HeardRoom;
use crate::bench::BenchFrame;
use crate::game_error::GameError;
use crate::player::Player;

/// How loud the nearest campfire is out in the world, 0–1. The browser hears the fires of
/// the travellers' camps (`fireside`); the native game has no travellers yet, so out of
/// doors there is no fire to hear. Indoors the hearth is the rules' own.
const NO_CAMPFIRE: f64 = 0.0;

/// Who is listening this frame: where, how they move, and whether a roof or the sea is
/// over them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hearer {
  /// Where they are, in tiles east.
  pub x: f64,
  /// Where they are, in tiles south.
  pub y: f64,
  /// How high their feet are, in meters above the sea.
  pub altitude: f64,
  /// How fast they move, in tiles a second.
  pub speed: f64,
  /// Whether they are flying.
  pub flying: bool,
  /// Whether they are swimming.
  pub swimming: bool,
  /// The room they stand in, with the kind of building it is in and whether that has a
  /// hearth; `None` out of doors.
  pub room: Option<HeardRoom>,
  /// Whether the camera is under the sea, as the picture finds it (`SceneAir::under_sea`):
  /// the browser hears from where it sees.
  pub underwater: bool,
}

impl Hearer {
  /// The player's avatar, with the camera `underwater` or not.
  #[must_use]
  pub fn avatar(player: &Player, underwater: bool) -> Self {
    let avatar = player.avatar();

    Self {
      x: avatar.x,
      y: avatar.y,
      altitude: avatar.altitude,
      speed: avatar.speed,
      flying: avatar.flying,
      swimming: avatar.swimming,
      room: player.heard_room(),
      underwater,
    }
  }

  /// Whoever a frame with no player at the controls follows (a bench route): the avatar
  /// it follows, standing still, or the free camera, in flight. `tile` is the side of a
  /// tile in meters.
  #[must_use]
  pub fn view(view: &BenchFrame, tile: f64, underwater: bool) -> Self {
    let (x, y, altitude, flying) = match view.follows {
      Some(avatar) => (
        avatar.x_tiles,
        avatar.y_tiles,
        avatar.altitude_meters,
        false,
      ),
      None => (
        view.camera.east_meters / tile,
        view.camera.south_meters / tile,
        view.camera.height_meters,
        true,
      ),
    };

    Self {
      x,
      y,
      altitude,
      speed: 0.0,
      flying,
      swimming: false,
      room: None,
      underwater,
    }
  }

  /// What there is to hear for this hearer at `clock`'s hour under `conditions`: by the
  /// rules' `listen_indoors` in a room, named for the kind of building it is in and with
  /// its fire only where that building's plan has a hearth, and by `listen_outdoors`
  /// elsewhere.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] when the world's grids are not square, or [`GameError::Rules`]
  /// when there is no terrain to read where the hearer is.
  pub fn scene(
    &self,
    world: &World,
    clock: &DayClock,
    conditions: &Conditions,
  ) -> Result<SoundScene, GameError> {
    let manifest = &world.manifest;
    let sampler = WorldSampler::new(world)?;
    let here = whereabouts(manifest, &sampler, self.x, self.y, self.altitude)?;
    let day = Daylight::at(clock.hour, clock.days).day;

    if let Some(room) = self.room {
      return Ok(listen_indoors(&IndoorListener {
        outdoor: false,
        title: room.dungeon.unwrap_or_else(|| room.kind.name()),
        speed: self.speed * manifest.tile_size_meters,
        fall: conditions.fall,
        wind: conditions.wind,
        day,
        hour: clock.hour,
        freezing: here.freezing,
        hearth: room.hearth,
      }));
    }

    Ok(listen_outdoors(
      &sampler,
      &OutdoorListener {
        x: self.x,
        y: self.y,
        speed: self.speed,
        flying: self.flying,
        swimming: self.swimming,
        tile_size: manifest.tile_size_meters,
        sea_level: manifest.sea_level,
        terrain: here.terrain,
        freezing: here.freezing,
        underwater: self.underwater,
        fall: conditions.fall,
        wind: conditions.wind,
        day,
        hour: clock.hour,
        fire: NO_CAMPFIRE,
      },
    ))
  }
}
