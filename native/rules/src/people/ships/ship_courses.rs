//! The ships near the avatar: when one appears, how each sails and when it is dropped.

use std::f64::consts::PI;

use world::js_number::{cos, hypot, sin};
use world::rng::Mulberry32;
use world::wrap::nearest_wrapped_delta;
use world::{Manifest, WorldSampler};

use super::ship::Ship;
use crate::frame_step::frame_length;
use crate::sea_ice::sea_ice_at;
use crate::water_surface::Sea;

/// Most ships at sea near the avatar at once. Same value as `FLEET` in ship-courses.js.
pub const FLEET: usize = 4;

/// Where the lantern hangs at a ship's stern, in meters right, up and forward of its
/// middle. It is lamp glass: dark by day, and from dusk it glows as every lamp does.
/// Same values as `STERN_LANTERN`.
pub const STERN_LANTERN: [f64; 3] = [0.0, 2.15, -3.1];

/// How far from the avatar ships are looked for and kept, in tiles. Same value as
/// `HORIZON`.
const HORIZON: f64 = 60.0;

/// How deep the water must be for a ship to sail it, in tiles below sea level. Same value
/// as `DRAUGHT`.
const DRAUGHT: f64 = 0.55;

/// Seed of where ships appear and how they head. Same value as `SEED`.
const SEED: u32 = 13579;

/// Water with this much ice on it or more, 0–1, is no water for a ship. Same value as
/// `ICEBOUND`.
const ICEBOUND: f64 = 0.5;

/// A ship appears only with this much open water on every side, in tiles. Same value as
/// `SEAROOM`.
const SEAROOM: f64 = 2.0;

/// How long between looks for a new ship, in seconds. Same value as `LOOKOUT`.
const LOOKOUT: f64 = 2.0;

/// How many places a look for a new ship tries. Same value as `TRIES`.
const TRIES: u32 = 40;

/// A draw from 0 to 1 is spread from -1 to 1 by doubling it and taking one away, and a
/// whole turn is this many half turns. Same value as the `2`s in `createShipCourses`.
const DOUBLE: f64 = 2.0;

/// A ship appears no nearer the avatar than this, in tiles. Same value as `HULL_DOWN`.
const HULL_DOWN: f64 = 18.0;

/// The chance that a ship puts its helm over one way and not the other. Same value as the
/// `0.5` in `createShipCourses`.
const TO_STARBOARD: f64 = 0.5;

/// A ship is dropped once this many times [`HORIZON`] from the avatar. Same value as
/// `LEFT_BEHIND`.
const LEFT_BEHIND: f64 = 1.5;

/// How far ahead of itself a ship looks for shoals, in tiles: far, and near. Same values
/// as `SOUNDINGS`.
const SOUNDINGS: [f64; 2] = [3.5, 1.5];

/// A ship's speed in a calm, in tiles per second. Same value as `DRIFT`.
const DRIFT: f64 = 0.12;

/// How much speed a full wind adds, in tiles per second. Same value as `WIND_ON_SAILS`.
const WIND_ON_SAILS: f64 = 0.2;

/// The share of its way a ship keeps while it turns from a shoal. Same value as
/// `WAY_IN_STAYS`.
const WAY_IN_STAYS: f64 = 0.35;

/// How fast a ship turns from a shoal, in radians per second. Same value as `HELM`.
const HELM: f64 = 0.7;

/// A ring of wake is left for every one part in this of a tile sailed. Same value as
/// `WAKE_RINGS`.
const WAKE_RINGS: f64 = 9.0;

/// How far astern of a ship's middle its wake spreads from, in meters. Same value as
/// `ASTERN`.
const ASTERN: f64 = 3.2;

/// A ship's pitching: radians per second, and radians between one ship and the next. Same
/// values as `PITCHING`.
const PITCHING: [f64; 2] = [0.7, 1.0];

/// A ship's rolling, the same way. Same values as `ROLLING`.
const ROLLING: [f64; 2] = [0.5, 3.0];

/// How far a ship pitches, in radians. Same value as `PITCH`.
const PITCH: f64 = 0.03;

/// How far a ship rolls in a calm, in radians. Same value as `ROLL`.
const ROLL: f64 = 0.04;

/// How much further a ship rolls in a full wind, in radians. Same value as
/// `ROLL_IN_WIND`.
const ROLL_IN_WIND: f64 = 0.05;

/// The ships on the sea near the avatar: `createShipCourses` in ship-courses.js.
///
/// A ship sails straight on until the water ahead shoals, then puts its helm over until
/// the way is clear again, so it follows coasts and rounds headlands without a chart.
/// Ships appear on open water near the avatar and are dropped once left far behind.
#[derive(Debug, Clone)]
pub struct ShipCourses<'world> {
  /// The world manifest.
  manifest: &'world Manifest,
  /// World lookups.
  sampler: &'world WorldSampler<'world>,
  /// Where ships appear and how they head, drawn from [`SEED`].
  rng: Mulberry32,
  /// The ships at sea, oldest first.
  fleet: Vec<Ship>,
  /// How long until the next look for a new ship, in seconds.
  search: f64,
  /// How many ships have appeared: the next one's number.
  launched: u64,
  /// Time as the frames have counted it, in seconds.
  seconds: f64,
}

impl<'world> ShipCourses<'world> {
  /// No ships yet, on the sea of the world `manifest` describes.
  #[must_use]
  pub fn new(manifest: &'world Manifest, sampler: &'world WorldSampler<'world>) -> Self {
    Self {
      manifest,
      sampler,
      rng: Mulberry32::new(SEED),
      fleet: Vec::new(),
      search: 0.0,
      launched: 0,
      seconds: 0.0,
    }
  }

  /// The ships at sea, oldest first, as the last frame left them.
  #[must_use]
  pub fn ships(&self) -> &[Ship] {
    &self.fleet
  }

  /// Whether the water at a point, in tiles, is deep enough to float in and not frozen
  /// over.
  fn deep(&self, x: f64, y: f64) -> bool {
    let tile = self.manifest.tile_size_meters;

    self.sampler.height_at(x, y) < self.manifest.sea_level - DRAUGHT
      && sea_ice_at(
        x * tile,
        y * tile,
        f64::from(self.manifest.width_tiles) * tile,
        f64::from(self.manifest.height_tiles) * tile,
      ) < ICEBOUND
  }

  /// Whether a point, in tiles, has deep water at it and on every side.
  fn searoom(&self, x: f64, y: f64) -> bool {
    self.deep(x, y)
      && self.deep(x + SEAROOM, y)
      && self.deep(x - SEAROOM, y)
      && self.deep(x, y + SEAROOM)
      && self.deep(x, y - SEAROOM)
  }

  /// Looks for open water near the avatar, at `x` and `y` in tiles, for one more ship to
  /// appear on, out of sight of the avatar.
  fn look_out(&mut self, x: f64, y: f64) {
    for _ in 0..TRIES {
      let sx = x + (self.rng.next_f64() * DOUBLE - 1.0) * HORIZON;
      let sy = y + (self.rng.next_f64() * DOUBLE - 1.0) * HORIZON;

      if self.searoom(sx, sy) && hypot(sx - x, sy - y) > HULL_DOWN {
        let heading = self.rng.next_f64() * PI * DOUBLE;
        let helm = if self.rng.next_f64() < TO_STARBOARD {
          1.0
        } else {
          -1.0
        };

        self.fleet.push(Ship {
          id: self.launched,
          x: sx,
          y: sy,
          heading,
          helm,
          trail: 0.0,
          px: 0.0,
          py: 0.0,
          pz: 0.0,
          pitch: 0.0,
          roll: 0.0,
        });
        self.launched += 1;

        return;
      }
    }
  }

  /// Moves the ships on by a frame of `length` seconds, taken as `frame_length` has it,
  /// and gives a point astern of each ship
  /// under way whose wake should spread a new ring this frame, in meters east and south.
  /// `avatar` is the avatar's position in tiles; `wind` is how hard the wind is blowing,
  /// 0–1; `sea` is the sea at this moment, in whose surface a ship floats.
  pub fn step(&mut self, length: f64, [x, y]: [f64; 2], wind: f64, sea: &Sea) -> Vec<[f64; 2]> {
    let dt = frame_length(length);
    let tile = self.manifest.tile_size_meters;
    let (width, height) = (
      f64::from(self.manifest.width_tiles),
      f64::from(self.manifest.height_tiles),
    );
    let mut wakes = Vec::new();

    self.seconds += dt;
    self.search -= dt;

    if self.search <= 0.0 && self.fleet.len() < FLEET {
      self.search = LOOKOUT;
      self.look_out(x, y);
    }

    // From the newest ship to the oldest.
    let mut at = self.fleet.len();

    while at > 0 {
      at -= 1;

      let Some(&(mut ship)) = self.fleet.get(at) else {
        break;
      };
      let dx = nearest_wrapped_delta(ship.x, x, width);
      let dy = nearest_wrapped_delta(ship.y, y, height);

      if hypot(dx, dy) > HORIZON * LEFT_BEHIND {
        self.fleet.remove(at);

        continue;
      }

      let (bow_x, bow_y) = (sin(ship.heading), cos(ship.heading));
      let clear = self.deep(ship.x + bow_x * SOUNDINGS[0], ship.y + bow_y * SOUNDINGS[0])
        && self.deep(ship.x + bow_x * SOUNDINGS[1], ship.y + bow_y * SOUNDINGS[1]);
      let way = (DRIFT + WIND_ON_SAILS * wind) * if clear { 1.0 } else { WAY_IN_STAYS };

      if !clear {
        ship.heading += ship.helm * dt * HELM;
      }

      ship.x += bow_x * way * dt;
      ship.y += bow_y * way * dt;
      ship.trail -= dt * way * WAKE_RINGS;
      ship.px = (x + dx) * tile;
      ship.pz = (y + dy) * tile;

      if ship.trail <= 0.0 {
        ship.trail = 1.0;
        wakes.push([ship.px - bow_x * ASTERN, ship.pz - bow_y * ASTERN]);
      }

      // Borne by the water: the hull rises and falls with the tide and the swell where
      // it is, as the surface drawn round it does.
      ship.py = self.manifest.sea_level * tile + sea.rise_at(ship.px, ship.pz);
      // No two ships pitch and roll together: each by its own number, which it keeps
      // for as long as it sails, not by its place in the fleet, which changes whenever a
      // ship is left behind.
      let own = ship.number();

      ship.pitch = sin(self.seconds * PITCHING[0] + own * PITCHING[1]) * PITCH;
      ship.roll = sin(self.seconds * ROLLING[0] + own * ROLLING[1]) * (ROLL + ROLL_IN_WIND * wind);

      if let Some(kept) = self.fleet.get_mut(at) {
        *kept = ship;
      }
    }

    wakes
  }
}
