//! When a diver's bubbles are breathed out, how they rise and when they are gone.

use world::js_number::{cos, max, sin};
use world::wrap::nearest_copy;

use super::shown_bubble::ShownBubble;
use crate::frame_step::frame_length;
use crate::water_surface::Sea;

/// Most bubbles in the water at once. Same value as `BUBBLE_COUNT` in bubble-stream.js.
pub const BUBBLE_COUNT: usize = 28;

/// Colour of a bubble, as red, green and blue bytes. Same value as `BUBBLE_COLOR`
/// (`#dff4ff`).
pub const BUBBLE_COLOR: [u8; 3] = [0xdf, 0xf4, 0xff];

/// How rough a bubble is to light, 0–1. Same value as `BUBBLE_ROUGHNESS`.
pub const BUBBLE_ROUGHNESS: f64 = 0.1;

/// How much of what is behind it a bubble hides, 0–1. Same value as `BUBBLE_OPACITY`.
pub const BUBBLE_OPACITY: f64 = 0.55;

/// A spent bubble waits this far above the surface, in meters. Same value as the
/// `surface + 1` a bubble starts at.
const WAITING_ABOVE: f64 = 1.0;

/// A bubble leaves the head within this distance across and along, in meters. Same value
/// as the `0.2`s in `createBubbleStream`.
const MOUTH_SPREAD: f64 = 0.2;

/// A draw from 0 to 1 is centred on zero by taking this away. Same value as the `0.5`s.
const HALF: f64 = 0.5;

/// A bubble's radius as it leaves, in meters: this plus up to the next. Same values as
/// `0.02 + random() * 0.035`.
const SMALLEST_RADIUS: f64 = 0.02;
/// See [`SMALLEST_RADIUS`].
const RADIUS_RANGE: f64 = 0.035;

/// Where in its wobble a bubble starts, in radians: up to this. Same value as
/// `random() * 6`.
const SWAY_RANGE: f64 = 6.0;

/// Breath comes out in bursts of this many bubbles. Same value as `next % 5`.
const BURST: usize = 5;

/// The pause between bursts, in seconds: this plus up to one more. Same value as
/// `1.6 + random()`.
const PAUSE: f64 = 1.6;

/// The time between the bubbles of a burst, in seconds. Same value as the `0.09`.
const WITHIN_BURST: f64 = 0.09;

/// A bubble is gone once it is within this of the surface, in meters. Same value as
/// `surface - 0.05`.
const GONE_BELOW_SURFACE: f64 = 0.05;

/// How fast a bubble rises, in meters per second: this plus its radius times the next, so
/// larger bubbles rise faster. Same values as `0.9 + bubble.size * 12`.
const RISE: f64 = 0.9;
/// See [`RISE`].
const RISE_PER_RADIUS: f64 = 12.0;

/// How fast a bubble's wobble runs, in radians per second. Same value as `dt * 5`.
const SWAY_RATE: f64 = 5.0;

/// How far a bubble wobbles to each side, in meters. Same value as the `0.06`s.
const SWAY_REACH: f64 = 0.06;

/// The wobble along runs at this share of the wobble across, so the path is not a
/// circle. Same value as `bubble.sway * 0.8`.
const SWAY_ALONG: f64 = 0.8;

/// A bubble swells as the water's weight comes off it: its radius is multiplied by one
/// plus this for every meter it stands above a point [`SWELL_FROM_BELOW`] meters under
/// the diver's head. Same values as `(bubble.y - y + 8) * 0.03`.
const SWELL_PER_METER: f64 = 0.03;
/// See [`SWELL_PER_METER`].
const SWELL_FROM_BELOW: f64 = 8.0;

/// One bubble: where it left the diver, how high it has risen and how it wobbles.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bubble {
  /// Where it left, in meters east.
  x: f64,
  /// Its height now, in meters.
  y: f64,
  /// Where it left, in meters south.
  z: f64,
  /// Its radius as it left, in meters.
  size: f64,
  /// Where in its wobble it is, in radians.
  sway: f64,
}

/// The bubbles a diver breathes out: `createBubbleStream` in bubble-stream.js. Each
/// leaves the diver's head, wobbles its way up, swelling as it rises, and is gone when it
/// reaches the surface.
#[derive(Debug, Clone, PartialEq)]
pub struct BubbleStream {
  /// Height of mean sea level, in meters.
  surface: f64,
  /// Every bubble, in the water or spent.
  bubbles: [Bubble; BUBBLE_COUNT],
  /// How many bubbles have been breathed out.
  next: usize,
  /// How long until the next bubble may leave, in seconds.
  breath: f64,
}

impl BubbleStream {
  /// No bubbles yet, under a sea whose mean level is `surface` meters high.
  #[must_use]
  pub fn new(surface: f64) -> Self {
    Self {
      surface,
      bubbles: [Bubble {
        x: 0.0,
        y: surface + WAITING_ABOVE,
        z: 0.0,
        size: 0.0,
        sway: 0.0,
      }; BUBBLE_COUNT],
      next: 0,
      breath: 0.0,
    }
  }

  /// Moves the bubbles on by a frame of `length` seconds, taken as
  /// [`frame_length`](crate::frame_step::frame_length) takes it, and gives every one of the
  /// [`BUBBLE_COUNT`], in a fixed order, as it now shows, each at its copy nearest the
  /// diver on the map `sea` covers. `head` is the position of the diver's head, in meters
  /// east, up and south, wrapped or not; `diving` is whether it is under the
  /// water; `sea` is the sea at this moment, in whose surface each bubble is gone where it
  /// comes up, not at mean sea level; `random` is a source of numbers from 0 up to but not
  /// 1, as `Math.random` is.
  pub fn step(
    &mut self,
    length: f64,
    [x, y, z]: [f64; 3],
    diving: bool,
    sea: &Sea,
    random: &mut impl FnMut() -> f64,
  ) -> [ShownBubble; BUBBLE_COUNT] {
    let dt = frame_length(length);

    self.breath -= dt;

    // Breath comes out in bursts of a few bubbles with a pause between. Out of the water
    // the breath is held ready, so the first bubble leaves as the head goes under.
    if self.breath <= 0.0 && !diving {
      self.breath = 0.0;
    } else if self.breath <= 0.0 {
      if let Some(bubble) = self.bubbles.get_mut(self.next % BUBBLE_COUNT) {
        bubble.x = x + (random() - HALF) * MOUTH_SPREAD;
        bubble.y = y;
        bubble.z = z + (random() - HALF) * MOUTH_SPREAD;
        bubble.size = SMALLEST_RADIUS + random() * RADIUS_RANGE;
        bubble.sway = random() * SWAY_RANGE;
      }

      self.next += 1;

      // The next bubble is due this long after this one was due, not after the frame
      // that found it, so a burst takes the same time whatever the frame's length. One
      // bubble leaves a frame: what is overdue by more than that is let go.
      let wait = if self.next.is_multiple_of(BURST) {
        PAUSE + random()
      } else {
        WITHIN_BURST
      };

      self.breath = max(0.0, self.breath + wait);
    }

    let surface = self.surface;

    self.bubbles.each_mut().map(|bubble| {
      bubble.x = nearest_copy(bubble.x, x, sea.width_of_map);
      bubble.z = nearest_copy(bubble.z, z, sea.depth_of_map);

      let alive = bubble.y < surface + sea.rise_at(bubble.x, bubble.z) - GONE_BELOW_SURFACE;

      if alive {
        bubble.y += (RISE + bubble.size * RISE_PER_RADIUS) * dt;
        bubble.sway += dt * SWAY_RATE;
      }

      ShownBubble {
        x: bubble.x + sin(bubble.sway) * SWAY_REACH,
        y: bubble.y,
        z: bubble.z + cos(bubble.sway * SWAY_ALONG) * SWAY_REACH,
        radius: if alive {
          bubble.size * (1.0 + (bubble.y - y + SWELL_FROM_BELOW) * SWELL_PER_METER)
        } else {
          0.0
        },
      }
    })
  }
}
