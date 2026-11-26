//! How one traveller and their mule live through a frame, and how a new one appears.

use std::f64::consts::PI;

use world::js_number::{element, hypot, max, min};
use world::wrap::nearest_wrapped_delta;

use super::look::{CLOAKS, HAIR, HOSE};
use super::road_walkers::{HORIZON, MIDDLE, RoadWalkers};
use super::walker::{Fire, Mule, Walker};
use crate::facing::facing;
use crate::figure_look::{FigureLook, Hat};
use crate::people::{fire_fed, fire_flare, fire_light, fire_place, flame_size};
use crate::wildlife::mule_swing;

/// How long a pack mule's lead is, in meters. Same value as `LEAD` in road-walkers.js.
const LEAD: f64 = 2.2;

/// The tiles round a tile, by how far east and south: the four beside it, then the
/// corners. Same values, in the same order, as `NEIGHBOURS`.
const NEIGHBOURS: [[f64; 2]; 8] = [
  [1.0, 0.0],
  [-1.0, 0.0],
  [0.0, 1.0],
  [0.0, -1.0],
  [1.0, 1.0],
  [1.0, -1.0],
  [-1.0, 1.0],
  [-1.0, -1.0],
];

/// How many tiles a look for a new traveller tries. Same value as `TRIES`.
const TRIES: u32 = 60;

/// A draw from 0 to 1 is spread from -1 to 1 by doubling it and taking one away. Same
/// value as the `2` in `rng() * 2 - 1`.
const DOUBLE: f64 = 2.0;

/// A traveller appears no nearer the avatar than this, in tiles. Same value as
/// `OUT_OF_SIGHT`.
const OUT_OF_SIGHT: f64 = 12.0;

/// How many colours a tunic or a cloak is drawn from: the length of [`CLOAKS`], as the
/// number a draw is multiplied by.
const CLOAK_COUNT: f64 = 6.0;

/// The chance that a traveller is dark-haired. Same value as `DARK_HAIRED`.
const DARK_HAIRED: f64 = 0.5;

/// The chance that a traveller wears a hood and not a straw hat. Same value as `HOODED`.
const HOODED: f64 = 0.6;

/// The chance that a traveller leads a mule. Same value as `WITH_MULE`.
const WITH_MULE: f64 = 0.4;

/// A traveller's girth, as a share of the usual: the least, and how much more. Same
/// values as `GIRTH`.
const GIRTH: [f64; 2] = [0.9, 0.25];

/// A traveller's height, the same way. Same values as `HEIGHT`.
const HEIGHT: [f64; 2] = [0.9, 0.15];

/// A traveller's pace, in meters per second: the slowest, and how much faster. Same
/// values as `PACE`.
const PACE: [f64; 2] = [1.2, 0.5];

/// A traveller within this of the middle of the tile it makes for, in tiles, has
/// arrived. Same value as `ARRIVED`.
const ARRIVED: f64 = 0.05;

/// With more than this much of everyone abed, 0–1, a camper is asleep. Same value as
/// `SMALL_HOURS`.
const SMALL_HOURS: f64 = 0.5;

/// How far a sleeper is lifted off the ground it lies on, in meters. Same value as
/// `ASLEEP_LIFT`.
pub const ASLEEP_LIFT: f64 = 0.2;

/// How far a sleeper lies back, in radians: a quarter turn, flat on the ground. Same
/// value as `ASLEEP_LEAN`.
pub const ASLEEP_LEAN: f64 = -PI / 2.0;

/// A mule nearer its master than this, in tiles, keeps the heading it had. Same value as
/// `MULE_STILL`.
const MULE_STILL: f64 = 1e-5;

/// How far a mule's stride runs on for each meter it is pulled, in radians. Same value as
/// `MULE_STRIDE`.
const MULE_STRIDE: f64 = 4.0;

impl<Ground: Fn(f64, f64) -> f64> RoadWalkers<'_, Ground> {
  /// Draws one of the colours travellers wear.
  fn cloak(&mut self) -> [u8; 3] {
    element(&CLOAKS, (self.rng.next_f64() * CLOAK_COUNT).floor()).unwrap_or_default()
  }

  /// Looks for a road tile out of the avatar's sight, the avatar being at `x` and `y` in
  /// tiles, for one more traveller to appear on. Mirrors `lookOut`.
  pub(super) fn look_out(&mut self, x: f64, y: f64) {
    for _ in 0..TRIES {
      let tx = (x + (self.rng.next_f64() * DOUBLE - 1.0) * HORIZON).floor();
      let ty = (y + (self.rng.next_f64() * DOUBLE - 1.0) * HORIZON).floor();

      if !(self.on_road(tx, ty) && hypot(tx - x, ty - y) > OUT_OF_SIGHT) {
        continue;
      }

      let tunic = self.cloak();
      let cloak = self.cloak();
      let hair = if self.rng.next_f64() < DARK_HAIRED {
        HAIR[0]
      } else {
        HAIR[1]
      };
      let hat = if self.rng.next_f64() < HOODED {
        Hat::Hood
      } else {
        Hat::Straw
      };
      let girth = GIRTH[0] + GIRTH[1] * self.rng.next_f64();
      let height = HEIGHT[0] + HEIGHT[1] * self.rng.next_f64();
      let mule = (self.rng.next_f64() < WITH_MULE).then_some(Mule {
        x: tx + MIDDLE,
        y: ty + MIDDLE,
        stride: 0.0,
        turn: 0.0,
        px: 0.0,
        py: 0.0,
        pz: 0.0,
        swing: 0.0,
      });
      let pace = PACE[0] + self.rng.next_f64() * PACE[1];

      self.walkers.push(Walker {
        id: self.met,
        look: FigureLook {
          tunic,
          hose: HOSE,
          cloak,
          hat,
          hair: Some(hair),
          skirt: false,
          girth: Some(girth),
          height: Some(height),
        },
        mule,
        fire: None,
        x: tx + MIDDLE,
        y: ty + MIDDLE,
        from: [tx, ty],
        to: [tx, ty],
        pace,
        turn: 0.0,
        px: 0.0,
        py: 0.0,
        pz: 0.0,
        speed: 0.0,
        seated: false,
        asleep: false,
      });
      self.met += 1;

      return;
    }
  }

  /// The mule plods along on its lead behind its master, cutting the corners they turn.
  /// Mirrors `lead`.
  fn lead(&self, walker: &Walker, mut mule: Mule, [x, y]: [f64; 2]) -> Mule {
    let tile = self.manifest.tile_size_meters;
    let lag = hypot(walker.x - mule.x, walker.y - mule.y);
    let pull = max(0.0, lag - LEAD / tile);

    if lag > MULE_STILL {
      mule.turn = facing(walker.x - mule.x, walker.y - mule.y);
      mule.x += (walker.x - mule.x) / lag * pull;
      mule.y += (walker.y - mule.y) / lag * pull;
    }

    mule.stride += pull * tile * MULE_STRIDE;
    mule.px = (x + nearest_wrapped_delta(mule.x, x, f64::from(self.manifest.width_tiles))) * tile;
    mule.py = (self.ground_at)(mule.x, mule.y) * tile;
    mule.pz = (y + nearest_wrapped_delta(mule.y, y, f64::from(self.manifest.height_tiles))) * tile;
    mule.swing = mule_swing(pull);

    mule
  }

  /// Picks the tile a traveller who has arrived makes for next: a neighbouring road tile
  /// other than the one just left, and back the way they came only at a dead end.
  fn onward(&mut self, walker: &mut Walker) {
    let onward: Vec<[f64; 2]> = NEIGHBOURS
      .iter()
      .map(|[east, south]| [walker.to[0] + east, walker.to[1] + south])
      .filter(|&[nx, ny]| self.on_road(nx, ny) && (nx != walker.from[0] || ny != walker.from[1]))
      .collect();
    let choices = onward.iter().fold(0.0, |count, _| count + 1.0);

    walker.from = walker.to;

    if choices > 0.0 {
      walker.to = element(&onward, (self.rng.next_f64() * choices).floor()).unwrap_or(walker.from);
    }
  }

  /// Moves one traveller on by a frame of `dt` seconds and gives them as they then are.
  /// `at` is their place among the travellers; `avatar` is the avatar's position in
  /// tiles; `camped` is whether night has fallen. Mirrors `step`.
  #[expect(
    clippy::too_many_arguments,
    reason = "one frame of one traveller: the JavaScript's step takes the same, less `at`"
  )]
  pub(super) fn step(
    &mut self,
    mut walker: Walker,
    at: usize,
    dt: f64,
    [x, y]: [f64; 2],
    camped: bool,
    abed: f64,
    fall: f64,
  ) -> Walker {
    let tile = self.manifest.tile_size_meters;
    let (width, height) = (
      f64::from(self.manifest.width_tiles),
      f64::from(self.manifest.height_tiles),
    );
    let dx = walker.to[0] + MIDDLE - walker.x;
    let dy = walker.to[1] + MIDDLE - walker.y;
    let far = hypot(dx, dy);
    // Someone hailed on the road stops and turns to the one who hailed them.
    let hailed = !camped && self.in_hail(x, y) == Some(at);

    if hailed {
      walker.turn = facing(
        nearest_wrapped_delta(x, walker.x, width),
        nearest_wrapped_delta(y, walker.y, height),
      );
    }

    // A camped traveller stays where it sat down.
    if !camped && !hailed && far < ARRIVED {
      self.onward(&mut walker);
    } else if !camped && !hailed {
      let stride = min(far, walker.pace * dt / tile);

      walker.x += dx / far * stride;
      walker.y += dy / far * stride;
      walker.turn = facing(dx, dy);
    }

    walker.px = (x + nearest_wrapped_delta(walker.x, x, width)) * tile;
    walker.py = (self.ground_at)(walker.x, walker.y) * tile;
    walker.pz = (y + nearest_wrapped_delta(walker.y, y, height)) * tile;
    walker.seated = camped && walker.fire.is_some();
    // In the small hours a camper is stretched out asleep, feet to the fire.
    walker.asleep = walker.seated && abed > SMALL_HOURS;
    walker.speed = if far < ARRIVED || camped || hailed {
      0.0
    } else {
      walker.pace
    };

    if walker.fire.is_some() {
      // The fire flares to its owner's own number, which stays theirs: their place among
      // the travellers changes whenever one ahead of them is gone.
      let flare = fire_flare(self.seconds, walker.number());
      // A fire is built up in the evening, burns down to embers while its owner sleeps,
      // and gutters in the rain.
      let fed = fire_fed(abed, fall);
      let [fx, fz] = fire_place(walker.px, walker.pz, walker.turn);

      walker.fire = Some(Fire {
        burning: camped,
        x: fx,
        y: walker.py,
        z: fz,
        light: fire_light(flare, fed),
        flame: flame_size(flare, fed),
      });
    }

    walker.mule = walker.mule.map(|mule| self.lead(&walker, mule, [x, y]));

    walker
  }
}
