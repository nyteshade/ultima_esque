//! Which rings are on the water and how far each has spread.

use world::js_number::min;
use world::wrap::nearest_copy;

use super::shown_ring::{ShownRing, ring_glow, ring_radius};
use crate::frame_step::frame_length;

/// Most rings on the water at once. Same value as `RING_COUNT` in ripple-rings.js.
pub const RING_COUNT: usize = 72;

/// How long a ring takes to spread out and fade, in seconds. Same value as `RING_LIFE`.
pub const RING_LIFE: f64 = 2.6;

/// How far above the sea's surface a ring's corners are set, in meters. Each corner sits
/// on the drawn surface where it is, and the ring's sides run straight between corners: a
/// side of the largest ring is about a meter long, and where it crosses a fold of the
/// surface's grid (two slopes of at most one in a hundred each) it cuts under the fold by
/// half its length times half the turn, 5 mm. A centimeter keeps the whole band above the
/// water. Same value as `RING_LIFT`.
pub const RING_LIFT: f64 = 0.01;

/// The inner edge of a ring's band, as a share of its outer radius. Same value as
/// `RING_BAND`.
pub const RING_BAND: f64 = 0.9;

/// How many straight sides a ring is drawn with. Same value as `RING_SIDES`.
pub const RING_SIDES: u32 = 28;

/// One ring: where it started, how large it grows and how long ago it started.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ring {
  /// Middle of the ring, in meters east.
  x: f64,
  /// Middle of the ring, in meters south.
  z: f64,
  /// How far across it will be when it has spread out, in meters.
  size: f64,
  /// How long ago it started, in seconds, up to [`RING_LIFE`].
  age: f64,
}

/// The rings on the water: `createRippleRings` in ripple-rings.js. A new ring takes the
/// place of the oldest once [`RING_COUNT`] are in use.
#[derive(Debug, Clone, PartialEq)]
pub struct RippleRings {
  /// Every ring, alive or spent.
  rings: [Ring; RING_COUNT],
  /// Which ring the next one started takes the place of.
  next: usize,
}

impl Default for RippleRings {
  fn default() -> Self {
    Self::new()
  }
}

impl RippleRings {
  /// No rings on the water yet.
  #[must_use]
  pub fn new() -> Self {
    Self {
      rings: [Ring {
        x: 0.0,
        z: 0.0,
        size: 0.0,
        age: RING_LIFE,
      }; RING_COUNT],
      next: 0,
    }
  }

  /// Starts a ring at a point, in meters, that will grow to about `size` meters across.
  pub fn emit(&mut self, x: f64, z: f64, size: f64) {
    if let Some(ring) = self.rings.get_mut(self.next) {
      *ring = Ring {
        x,
        z,
        size,
        age: 0.0,
      };
    }

    self.next = (self.next + 1) % RING_COUNT;
  }

  /// Spreads and fades the rings by a frame of `length` seconds, taken as
  /// [`frame_length`](crate::frame_step::frame_length) takes it, round whoever is watching:
  /// `watcher` is where they are, in meters east and south, wrapped or not, and
  /// `map_meters` how far the map runs before it repeats, east and south, in meters. Each
  /// ring is brought to its copy nearest the watcher, so the rings are not left a map
  /// behind when the watcher crosses the seam. Mirrors `update` in ripple-rings.js.
  pub fn update_near(&mut self, length: f64, [x, z]: [f64; 2], [map_width, map_depth]: [f64; 2]) {
    let dt = frame_length(length);

    for ring in &mut self.rings {
      ring.age = min(RING_LIFE, ring.age + dt);
      ring.x = nearest_copy(ring.x, x, map_width);
      ring.z = nearest_copy(ring.z, z, map_depth);
    }
  }

  /// Spreads and fades the rings by a frame of `length` seconds where they are, following
  /// no one. Kept for callers written before [`RippleRings::update_near`], which is the
  /// one to call: with this one, rings are left a map behind a watcher who is handed over
  /// wrapped across the seam.
  pub fn update(&mut self, length: f64) {
    let dt = frame_length(length);

    for ring in &mut self.rings {
      ring.age = min(RING_LIFE, ring.age + dt);
    }
  }

  /// Every one of the [`RING_COUNT`] rings, in a fixed order, as it now shows. A spent ring
  /// has no glow.
  pub fn shown(&self) -> impl Iterator<Item = ShownRing> + '_ {
    self.rings.iter().map(|ring| {
      let spread = ring.age / RING_LIFE;

      ShownRing {
        x: ring.x,
        z: ring.z,
        radius: ring_radius(ring.size, spread),
        glow: ring_glow(spread),
      }
    })
  }
}
