//! The dust kicked up by someone running over dry ground: when a puff rises, where, how
//! large it is and how it swells, drifts and thins away. Mirrors `renderer/dust-rise.js`,
//! by which `renderer/dust-puffs.js` draws.

use world::js_number::min;
use world::wrap::nearest_copy;

use crate::frame_step::frame_length;

/// Most puffs in the air at once. Same value as `PUFF_COUNT` in dust-rise.js.
pub const PUFF_COUNT: usize = 44;

/// Speed above which feet raise dust, in meters a second: a run, not a walk. Same value as
/// `RUNNING`.
pub const RUNNING: f64 = 12.0;

/// How long a puff hangs before it has thinned to nothing, in seconds. Same value as
/// `PUFF_LIFE`.
pub const PUFF_LIFE: f64 = 1.6;

/// Dry ground that throws up dust under running feet, by terrain ID, and the colour of the
/// dust as red, green and blue bytes. Same values as `DUSTY`.
pub const DUSTY: [(&str, [u8; 3]); 4] = [
  ("desert", [0xd8, 0xc5, 0x9a]),
  ("road", [0xb5, 0x9f, 0x7c]),
  ("savanna", [0xc2, 0xad, 0x80]),
  ("farmland", [0x9c, 0x83, 0x62]),
];

/// The ground must be drier than this, 0–1, to raise dust. Same value as `DRY_ENOUGH`.
pub const DRY_ENOUGH: f64 = 0.6;

/// Distance run between one puff and the next, in meters: a footfall. Same value as
/// `FOOTFALL`.
pub const FOOTFALL: f64 = 1.5;

/// How rough a puff is to light, 0–1. Same value as `PUFF_ROUGHNESS`.
pub const PUFF_ROUGHNESS: f64 = 1.0;

/// How much of what is behind it a puff hides, 0–1. Same value as `PUFF_OPACITY`.
pub const PUFF_OPACITY: f64 = 0.3;

/// A puff rises within this distance of the runner, east to west and north to south, in
/// meters. Same value as `SCATTER`.
const SCATTER: f64 = 0.3;

/// A draw from 0 to 1 is centred on zero by taking this away. Same value as `HALF`.
const HALF: f64 = 0.5;

/// How far above the ground a puff starts, in meters. Same value as `STARTS_ABOVE`.
const STARTS_ABOVE: f64 = 0.08;

/// A puff's radius as it starts, in meters: from this, by up to [`SIZE_RANGE`]. Same
/// values as `SMALLEST` and `SIZE_RANGE`.
const SMALLEST: f64 = 0.24;
/// See [`SMALLEST`].
const SIZE_RANGE: f64 = 0.2;

/// How fast a puff drifts downwind, in meters a second. Same value as `DRIFT`.
const DRIFT: f64 = 0.5;

/// How fast a puff rises, in meters a second. Same value as `RISE`.
const RISE: f64 = 0.3;

/// A puff swells by this many times its starting radius over its life, before it thins.
/// Same value as `SWELL`.
const SWELL: f64 = 2.2;

/// Whoever may be raising dust, this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Runner<'terrain> {
  /// Where they are, in meters east and south.
  pub place: [f64; 2],
  /// ID of the terrain underfoot.
  pub terrain: &'terrain str,
  /// Their speed, in meters a second: 0 when not on foot.
  pub speed: f64,
  /// How dry the ground is, 0–1.
  pub dry: f64,
}

/// One puff: where it is, how old and how large it started.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Puff {
  /// Its middle, in meters east.
  x: f64,
  /// Its height, in meters.
  y: f64,
  /// Its middle, in meters south.
  z: f64,
  /// How long ago it rose, in seconds; [`PUFF_LIFE`] or more for one that is gone.
  age: f64,
  /// Its radius as it rose, in meters.
  size: f64,
  /// The colour of the dust it is made of, that of the ground it rose from, as red, green
  /// and blue bytes: `None` until it first rises.
  color: Option<[u8; 3]>,
}

/// One puff as it shows after a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownDust {
  /// Middle of the puff, in meters east.
  pub x: f64,
  /// Its height, in meters.
  pub y: f64,
  /// Its middle, in meters south.
  pub z: f64,
  /// Its radius now, in meters: 0 for one that has thinned away.
  pub radius: f64,
  /// The colour of the dust it is made of, that of the ground it rose from, as red, green
  /// and blue bytes: `None` for a puff that has never risen.
  pub color: Option<[u8; 3]>,
}

/// What shows after a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DustFrame {
  /// The colour of the dust, as red, green and blue bytes, on a frame that raises a puff.
  /// `None` on a frame that raises none. Each puff keeps its own colour.
  pub raised: Option<[u8; 3]>,
  /// Every one of the [`PUFF_COUNT`], in a fixed order.
  pub puffs: [ShownDust; PUFF_COUNT],
}

/// The dust kicked up by someone running over dry ground: `createDustRise` in
/// dust-rise.js. A small puff at each footfall that swells, drifts downwind and thins
/// away. Wet ground raises none.
#[derive(Debug, Clone, PartialEq)]
pub struct DustPuffs {
  /// The way the wind blows, as a direction of length 1: its east and south parts.
  downwind: [f64; 2],
  /// How far the map runs before it repeats, east and south, in meters.
  map_meters: [f64; 2],
  /// Every puff, in the air or gone.
  puffs: [Puff; PUFF_COUNT],
  /// Which puff the next one raised takes the place of.
  next: usize,
  /// How far the runner has run since the last puff, in meters.
  stride: f64,
}

/// The colour of the dust a terrain throws up, or `None` for ground with no dust on it.
/// Mirrors `own(DUSTY, terrain)`.
#[must_use]
pub fn dust_of(terrain: &str) -> Option<[u8; 3]> {
  DUSTY
    .iter()
    .find(|(id, _)| *id == terrain)
    .map(|&(_, color)| color)
}

impl DustPuffs {
  /// No dust in the air yet, under a wind that blows toward `downwind`: a direction of
  /// length 1, as its east and south parts. `map_meters` is how far the map runs before it
  /// repeats, east and south, in meters.
  #[must_use]
  pub fn new(downwind: [f64; 2], map_meters: [f64; 2]) -> Self {
    Self {
      downwind,
      map_meters,
      puffs: [Puff {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        age: PUFF_LIFE,
        size: 0.0,
        color: None,
      }; PUFF_COUNT],
      next: 0,
      stride: 0.0,
    }
  }

  /// Moves the dust on by a frame of `length` seconds, taken as
  /// [`frame_length`](crate::frame_step::frame_length) takes it, and gives what shows: each
  /// puff of its own colour and at its copy nearest the runner, so the dust follows a
  /// runner who crosses the map's seam. `ground_at` is the
  /// ground's height at a point, all in meters; `random` a source of numbers from 0 up to
  /// but not 1, as `Math.random` is.
  pub fn step(
    &mut self,
    length: f64,
    runner: Runner<'_>,
    ground_at: impl Fn(f64, f64) -> f64,
    random: &mut impl FnMut() -> f64,
  ) -> DustFrame {
    let dt = frame_length(length);
    let [x, z] = runner.place;
    let [downwind_x, downwind_z] = self.downwind;
    let [map_width, map_depth] = self.map_meters;
    let mut raised = None;

    // Only a run raises dust, and only off ground with dust on it. A speed that is not a
    // finite number is no run: added to the stride it would stay there for good.
    if let Some(dust) = dust_of(runner.terrain)
      && runner.dry > DRY_ENOUGH
      && runner.speed > RUNNING
      && runner.speed.is_finite()
    {
      self.stride += runner.speed * dt;

      if self.stride > FOOTFALL {
        // What was run past the footfall counts toward the next, so the puffs are a
        // footfall apart whatever the frame's length. One puff rises a frame: a frame
        // that covers several footfalls (30 m a second for 0.1 s is two) lets the
        // others go, and keeps only what was run past the last of them.
        self.stride %= FOOTFALL;
        raised = Some(dust);

        if let Some(puff) = self.puffs.get_mut(self.next) {
          puff.x = x + (random() - HALF) * SCATTER;
          puff.z = z + (random() - HALF) * SCATTER;
          puff.y = ground_at(puff.x, puff.z) + STARTS_ABOVE;
          puff.age = 0.0;
          puff.size = SMALLEST + random() * SIZE_RANGE;
          puff.color = Some(dust);
        }

        self.next = (self.next + 1) % PUFF_COUNT;
      }
    }

    let puffs = self.puffs.each_mut().map(|puff| {
      let alive = puff.age < PUFF_LIFE;

      if alive {
        puff.age += dt;
        puff.x = nearest_copy(puff.x, x, map_width) + downwind_x * DRIFT * dt;
        puff.z = nearest_copy(puff.z, z, map_depth) + downwind_z * DRIFT * dt;
        puff.y += RISE * dt;
      }

      let done = min(1.0, puff.age / PUFF_LIFE);

      // A puff swells quickly and then shrinks away, which stands in for thinning.
      ShownDust {
        x: puff.x,
        y: puff.y,
        z: puff.z,
        radius: if alive {
          puff.size * (1.0 + SWELL * done) * (1.0 - done * done)
        } else {
          0.0
        },
        color: puff.color,
      }
    });

    DustFrame { raised, puffs }
  }
}
