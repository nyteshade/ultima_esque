//! The leaves that come down in woodland: when one lets go, where, how it turns and
//! sideslips as it drops, and how long it lies where it lands. Mirrors
//! `renderer/leaf-fall.js`, by which `renderer/falling-leaves.js` draws.

use std::f64::consts::PI;

use world::js_number::{cos, max, sin};
use world::wrap::nearest_copy;

use crate::frame_step::frame_length;

/// Most leaves in the air at once. Same value as `LEAF_COUNT` in leaf-fall.js.
pub const LEAF_COUNT: usize = 36;

/// How far round the avatar leaves fall, in meters. Same value as `LEAF_REACH`.
pub const LEAF_REACH: f64 = 14.0;

/// Country with trees to lose leaves from, by terrain ID. Same values as `WOODED`.
pub const WOODED: [&str; 3] = ["forest", "jungle", "taiga"];

/// Leaves that fall are mostly the ones that have turned: their colours, as red, green
/// and blue bytes. Leaf `n` is of shade `n % 5`. Same values as `LEAF_SHADES`.
pub const LEAF_SHADES: [[u8; 3]; 5] = [
  [0xc9, 0xa9, 0x3a],
  [0xb5, 0x78, 0x3a],
  [0x9a, 0xa8, 0x3e],
  [0xd6, 0xb8, 0x48],
  [0x8a, 0x6a, 0x2e],
];

/// A leaf's length and width, in meters. Same values as `LEAF_SIZE`.
pub const LEAF_SIZE: [f64; 2] = [0.19, 0.12];

/// How rough a leaf is to light, 0–1. Same value as `LEAF_ROUGHNESS`.
pub const LEAF_ROUGHNESS: f64 = 0.9;

/// Where a leaf that is not in the air or on the ground is kept, in meters up: out of
/// sight. Same value as `LEAF_AWAY`.
pub const LEAF_AWAY: f64 = -1e3;

/// Leaves start staggered: leaf `n` starts `n` times this many radians round. Same value
/// as `SPIN_STAGGER`.
const SPIN_STAGGER: f64 = 1.3;

/// Leaf `n` waits `n` times this many seconds of waiting before it first lets go. Same
/// value as `WAIT_STAGGER`.
const WAIT_STAGGER: f64 = 0.4;

/// How fast a leaf's waiting runs down in woodland, against the clock: this in still air
/// and [`WAIT_PER_WIND`] more in the strongest wind. Same values as `WAIT_IN_STILL_AIR`
/// and `WAIT_PER_WIND`.
const WAIT_IN_STILL_AIR: f64 = 0.25;
/// See [`WAIT_IN_STILL_AIR`].
const WAIT_PER_WIND: f64 = 2.2;

/// How far above the ground a leaf lets go, in meters: from this, by up to
/// [`LETS_GO_RANGE`]. Same values as `LETS_GO_FROM` and `LETS_GO_RANGE`.
const LETS_GO_FROM: f64 = 5.0;
/// See [`LETS_GO_FROM`].
const LETS_GO_RANGE: f64 = 6.0;

/// How far above the ground a landed leaf lies, in meters, so the ground does not hide it.
/// Same value as `LIES_ABOVE`.
const LIES_ABOVE: f64 = 0.03;

/// How long a leaf lies where it landed, in seconds. Same value as `LIES_FOR`.
const LIES_FOR: f64 = 2.5;

/// How fast a leaf turns as it falls, in radians a second. Same value as `SPIN_RATE`.
const SPIN_RATE: f64 = 3.2;

/// How fast a leaf drops, in meters a second, on average: faster and slower by
/// [`FALL_SWING`] as it turns, the swing running at [`FALL_SWING_RATE`] of the turning.
/// Same values as `FALL`, `FALL_SWING` and `FALL_SWING_RATE`.
const FALL: f64 = 0.9;
/// See [`FALL`].
const FALL_SWING: f64 = 0.3;
/// See [`FALL`].
const FALL_SWING_RATE: f64 = 0.7;

/// How fast a leaf drifts downwind, in meters a second: this in still air, and more by
/// [`DRIFT_PER_WIND`] in the strongest wind. Same values as `DRIFT_IN_STILL_AIR` and
/// `DRIFT_PER_WIND`.
const DRIFT_IN_STILL_AIR: f64 = 0.4;
/// See [`DRIFT_IN_STILL_AIR`].
const DRIFT_PER_WIND: f64 = 3.0;

/// How fast a leaf sideslips, in meters a second, east and south. Same value as
/// `SIDESLIP`.
const SIDESLIP: f64 = 0.5;

/// How fast a leaf's slip south runs against its turning. Same value as
/// `SIDESLIP_SOUTH_RATE`.
const SIDESLIP_SOUTH_RATE: f64 = 0.8;

/// A falling leaf's turn about the upright runs at this share of its tumble. Same value as
/// `YAW_SHARE`.
const YAW_SHARE: f64 = 0.6;

/// A falling leaf rolls this far to each side, in radians. Same value as `ROLL_REACH`.
const ROLL_REACH: f64 = 0.8;

/// A draw from 0 to 1 is spread over -1 to 1 by doubling it and taking one away, and a
/// landed leaf lies a quarter turn over: half of a half turn. Same value as the `* 2` and
/// the `/ 2` in `createLeafFall`.
const TWO: f64 = 2.0;

/// The longest a leaf waits between one fall and the next, in seconds of waiting: the span
/// the first waits are staggered over, [`LEAF_COUNT`] times [`WAIT_STAGGER`], 14.4. Once a
/// leaf has lain its time it waits again for a draw from 0 up to this, so the later waits
/// are spread as the first ones are (evenly, 7.2 on average against the first ones' 7.0)
/// and run down at the same rate, which the wind quickens. With a fall of 5 to 11 m at
/// 0.9 m a second (8.9 s on average) and [`LIES_FOR`] on the ground, a leaf is in sight
/// for 11.4 s of every 11.4 + 7.2 / 0.25 = 40.2 s in still air, about 10 of the 36 at
/// once, and of every 11.4 + 7.2 / 2.45 = 14.3 s in the strongest wind, about 29 of them.
/// Same value as `LONGEST_WAIT` in leaf-fall.js: 36 is exact as a double.
const LONGEST_WAIT: f64 = 36.0 * WAIT_STAGGER;

/// One leaf: where it is, where the ground under it is and how it is turning.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Leaf {
  /// Where it is, in meters east.
  x: f64,
  /// Its height, in meters.
  y: f64,
  /// Where it is, in meters south.
  z: f64,
  /// The height it lands at, in meters.
  floor: f64,
  /// How far round it has turned, in radians.
  spin: f64,
  /// Seconds of waiting left before it lets go, or of lying left once it has landed.
  wait: f64,
  /// Whether it is falling or lying, and so in sight.
  live: bool,
}

/// One leaf as it shows after a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownLeaf {
  /// Where the leaf is, in meters east.
  pub x: f64,
  /// Its height, in meters: [`LEAF_AWAY`] for one that is neither falling nor lying.
  pub y: f64,
  /// Where it is, in meters south.
  pub z: f64,
  /// How it is turned about the east axis, in radians.
  pub pitch: f64,
  /// How it is turned about the upright axis, in radians.
  pub yaw: f64,
  /// How it is turned about the south axis, in radians. The three are applied in that
  /// order (three.js `Euler` order `XYZ`).
  pub roll: f64,
}

/// The leaves that come down in woodland: `createLeafFall` in leaf-fall.js. One here and
/// there in still air, a steady fall when the wind gets up. Each turns and sideslips as it
/// drops, drifts downwind and lies where it lands for a moment before another takes its
/// place.
#[derive(Debug, Clone, PartialEq)]
pub struct FallingLeaves {
  /// The way the wind blows, as a direction of length 1: its east and south parts.
  downwind: [f64; 2],
  /// How far the map runs before it repeats, east and south, in meters.
  map_meters: [f64; 2],
  /// Every leaf, in sight or away.
  leaves: [Leaf; LEAF_COUNT],
}

impl FallingLeaves {
  /// No leaves in sight yet, under a wind that blows toward `downwind`: a direction of
  /// length 1, as its east and south parts. `map_meters` is how far the map runs before it
  /// repeats, east and south, in meters.
  #[must_use]
  pub fn new(downwind: [f64; 2], map_meters: [f64; 2]) -> Self {
    // Leaf `n` of the JavaScript, as the double `n` is: counted up by ones, which is exact.
    let mut number = 0.0;
    let leaves = [(); LEAF_COUNT].map(|()| {
      let leaf = Leaf {
        x: 0.0,
        y: LEAF_AWAY,
        z: 0.0,
        floor: 0.0,
        spin: number * SPIN_STAGGER,
        wait: number * WAIT_STAGGER,
        live: false,
      };

      number += 1.0;

      leaf
    });

    Self {
      downwind,
      map_meters,
      leaves,
    }
  }

  /// Moves the leaves on by a frame of `length` seconds, taken as
  /// [`frame_length`](crate::frame_step::frame_length) takes it, and gives every one of the
  /// [`LEAF_COUNT`], in a fixed order, as it now shows: each leaf in sight at its copy
  /// nearest the avatar, so the leaves follow an avatar that crosses the map's seam.
  /// `place` is where the avatar is, in meters east and south, wrapped or not; `terrain` the ID of the terrain underfoot; `wind` how hard the
  /// wind is blowing, 0–1; `ground_at` the ground's height at a point, all in meters;
  /// `random` a source of numbers from 0 up to but not 1, as `Math.random` is.
  pub fn step(
    &mut self,
    length: f64,
    [x, z]: [f64; 2],
    terrain: &str,
    wind: f64,
    ground_at: impl Fn(f64, f64) -> f64,
    random: &mut impl FnMut() -> f64,
  ) -> [ShownLeaf; LEAF_COUNT] {
    let dt = frame_length(length);
    let wooded = WOODED.contains(&terrain);
    let [downwind_x, downwind_z] = self.downwind;
    let [map_width, map_depth] = self.map_meters;

    self.leaves.each_mut().map(|leaf| {
      if leaf.live {
        leaf.x = nearest_copy(leaf.x, x, map_width);
        leaf.z = nearest_copy(leaf.z, z, map_depth);
      }

      if !leaf.live {
        leaf.wait -= dt
          * if wooded {
            WAIT_IN_STILL_AIR + wind * WAIT_PER_WIND
          } else {
            0.0
          };

        // A leaf lets go only in woodland: one whose wait is over elsewhere hangs on until
        // the avatar is among trees again.
        if wooded && leaf.wait <= 0.0 {
          leaf.x = x + (random() * TWO - 1.0) * LEAF_REACH;
          leaf.z = z + (random() * TWO - 1.0) * LEAF_REACH;
          leaf.floor = ground_at(leaf.x, leaf.z) + LIES_ABOVE;
          leaf.y = leaf.floor + LETS_GO_FROM + random() * LETS_GO_RANGE;
          leaf.live = true;
          leaf.wait = LIES_FOR;
        }
      } else if leaf.y > leaf.floor {
        let drift = DRIFT_IN_STILL_AIR + wind * DRIFT_PER_WIND;

        leaf.spin += dt * SPIN_RATE;
        leaf.y = max(
          leaf.floor,
          leaf.y - (FALL + FALL_SWING * sin(leaf.spin * FALL_SWING_RATE)) * dt,
        );
        leaf.x += (downwind_x * drift + sin(leaf.spin) * SIDESLIP) * dt;
        leaf.z += (downwind_z * drift + cos(leaf.spin * SIDESLIP_SOUTH_RATE) * SIDESLIP) * dt;
      } else {
        // Landed: it lies flat a while, then is forgotten, and waits its turn to fall
        // again as it waited for its first.
        leaf.wait -= dt;

        if leaf.wait <= 0.0 {
          leaf.live = false;
          leaf.wait = random() * LONGEST_WAIT;
        }
      }

      let landed = leaf.y <= leaf.floor;

      ShownLeaf {
        x: leaf.x,
        y: if leaf.live { leaf.y } else { LEAF_AWAY },
        z: leaf.z,
        pitch: if landed { -PI / TWO } else { leaf.spin },
        yaw: if landed { 0.0 } else { leaf.spin * YAW_SHARE },
        roll: if landed {
          leaf.spin
        } else {
          sin(leaf.spin) * ROLL_REACH
        },
      }
    })
  }
}
