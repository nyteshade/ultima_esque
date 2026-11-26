//! Every drop in its box round the eye.

use world::js_number::{fround, min, sin};
use world::rng::Mulberry32;
use world::wrap::wrap_coord;

use super::fall_kind::FallKind;
use super::falling::{DROP_COUNT, drop_count};
use crate::frame_step::frame_length;
use crate::weather::wind::DOWNWIND;

/// Half the width of the box around the eye that precipitation falls in, in meters. Same
/// value as `FALL_REACH` in rainfall.js.
pub const FALL_REACH: f64 = 24.0;

/// How tall that box is, in meters. Same value as `FALL_HEIGHT`.
pub const FALL_HEIGHT: f64 = 26.0;

/// How much of the box's height lies below the eye. Same value as `FALL_BELOW_EYE`.
pub const FALL_BELOW_EYE: f64 = 0.35;

/// Seed the drops' first places in the box are drawn from. Same value as `DROP_SEED`.
pub const DROP_SEED: u32 = 60606;

/// A full wind carries a drop sideways at this share of the speed it falls at. Same value
/// as `WIND_SLANT`.
pub const WIND_SLANT: f64 = 0.35;

/// How fast the side-to-side wander swings, in radians a second; each drop is a radian on
/// from the one before. Same value as `WANDER_RATE`.
const WANDER_RATE: f64 = 0.9;

/// Drops fall at five speeds, so they do not come down in sheets: the slowest at this
/// share of the kind's speed. Same value as `SLOWEST`.
const SLOWEST: f64 = 0.8;

/// Each of the five speeds is this much faster than the one before. Same value as
/// `FASTER_BY`.
const FASTER_BY: f64 = 0.1;

/// How many speeds drops fall at. Same value as `SPEEDS`.
const SPEEDS: f64 = 5.0;

/// A drop nearer the eye than this, in meters, is drawn smaller in proportion, so none
/// looms. Same value as `FULL_SIZE_FROM`.
pub const FULL_SIZE_FROM: f64 = 5.0;

/// One drop as it shows after a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownDrop {
  /// Where it is, in meters east.
  pub x: f64,
  /// Its height, in meters.
  pub y: f64,
  /// Where it is, in meters south.
  pub z: f64,
  /// Its size as a share of its kind's width and length, 0–1.
  pub size: f64,
}

/// Falling rain, snow or dust in a box that follows the eye. A drop that falls out of the
/// box, or is left behind when the eye moves, wraps round to the other side, so the box
/// always looks evenly full. Mirrors `createRainfall`.
#[derive(Debug, Clone, PartialEq)]
pub struct Rainfall {
  /// Where every drop is in the box, in meters: across, up and along. The JavaScript
  /// keeps these in a `Float32Array`, so they are single floats here too.
  offsets: Vec<[f32; 3]>,
  /// The drops that show, as the last update left them.
  shown: Vec<ShownDrop>,
  /// Time as the frames have counted it, in seconds: it stops while the picture does.
  seconds: f64,
}

impl Default for Rainfall {
  fn default() -> Self {
    Self::new()
  }
}

impl Rainfall {
  /// Every drop at its first place in the box, drawn from [`DROP_SEED`].
  #[must_use]
  pub fn new() -> Self {
    let mut rng = Mulberry32::new(DROP_SEED);
    let offsets = (0..DROP_COUNT)
      .map(|_| {
        let across = rng.next_f64() * FALL_REACH * 2.0;
        let up = rng.next_f64() * FALL_HEIGHT;
        let along = rng.next_f64() * FALL_REACH * 2.0;

        [fround(across), fround(up), fround(along)]
      })
      .collect();

    Self {
      offsets,
      shown: Vec::with_capacity(DROP_COUNT),
      seconds: 0.0,
    }
  }

  /// Where every one of the [`DROP_COUNT`] drops is in the box, in meters: across, up and
  /// along.
  #[must_use]
  pub fn offsets(&self) -> &[[f32; 3]] {
    &self.offsets
  }

  /// Moves the drops by a frame of `dt` seconds, as [`frame_length`] takes it, for an eye at `eye`, in meters east, up
  /// and south, and gives the drops that show, in a fixed order. `amount` is how hard it
  /// is coming down and `wind` how hard it is blown sideways, both 0–1.
  pub fn update(
    &mut self,
    dt: f64,
    [x, y, z]: [f64; 3],
    kind: FallKind,
    amount: f64,
    wind: f64,
  ) -> &[ShownDrop] {
    let look = kind.look();
    let count = drop_count(amount);
    let span = FALL_REACH * 2.0;
    let step = frame_length(dt);
    let seconds = self.seconds + step;
    // The drop's place in the list, as the number the JavaScript counts it by.
    let mut i = 0.0;

    self.seconds = seconds;
    self.shown.clear();

    for offset in self.offsets.iter_mut().take(count) {
      let [across, up, along] = offset.map(f64::from);
      let sway = look.drift * sin(seconds * WANDER_RATE + i)
        + wind * look.speed * WIND_SLANT
        + wind * look.gust;
      let up = fround(wrap_coord(
        up - look.speed * step * (SLOWEST + (i % SPEEDS) * FASTER_BY),
        FALL_HEIGHT,
      ));
      let across = fround(wrap_coord(across + sway * DOWNWIND.x * step, span));
      let along = fround(wrap_coord(along + sway * DOWNWIND.z * step, span));

      *offset = [across, up, along];

      let px = x - FALL_REACH + wrap_coord(f64::from(across) - x, span);
      let py = y - FALL_HEIGHT * FALL_BELOW_EYE + wrap_coord(f64::from(up) - y, FALL_HEIGHT);
      let pz = z - FALL_REACH + wrap_coord(f64::from(along) - z, span);
      let dx = px - x;
      let dy = py - y;
      let dz = pz - z;

      self.shown.push(ShownDrop {
        x: px,
        y: py,
        z: pz,
        size: min(1.0, (dx * dx + dy * dy + dz * dz).sqrt() / FULL_SIZE_FROM),
      });
      i += 1.0;
    }

    &self.shown
  }
}
