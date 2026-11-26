//! One ring with every stroke of a swimmer, and a burst when it breaks the surface.

use world::js_number::max;

use super::swimmer::Swimmer;
use crate::frame_step::frame_length;

/// How far across the rings of a burst grow, in meters: breaking the surface sends three.
/// Same values as `SPLASH_SIZES` in swimmer-rings.js.
pub const SPLASH_SIZES: [f64; 3] = [2.4, 4.2, 6.0];

/// How far across the ring of one stroke grows while moving, in meters. Same value as
/// `STROKE_SIZE`.
pub const STROKE_SIZE: f64 = 3.2;

/// How far across the ring of one stroke grows while keeping still, in meters. Same value
/// as `TREADING_SIZE`.
pub const TREADING_SIZE: f64 = 2.2;

/// Strokes a second while moving. Same value as `STROKES_MOVING`.
pub const STROKES_MOVING: f64 = 2.2;

/// Strokes a second while treading water. Same value as `STROKES_TREADING`.
pub const STROKES_TREADING: f64 = 0.5;

/// The avatar is moving when it is faster than this, in tiles per second. Same value as
/// `MOVING_FROM`.
pub const MOVING_FROM: f64 = 0.01;

/// The rule for the rings the avatar leaves: `createSwimmerRings` in swimmer-rings.js.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SwimmerRings {
  /// How much of the wait for the next stroke is left: a stroke falls at zero or below.
  stroke: f64,
  /// Whether the avatar's head was under the sea last frame.
  was_under: bool,
  /// Whether the avatar was afloat last frame.
  was_afloat: bool,
}

impl SwimmerRings {
  /// Moves the rule on by a frame of `length` seconds, taken as
  /// [`frame_length`](crate::frame_step::frame_length) takes it, and gives the sizes, in meters across,
  /// of the rings to start where the avatar is this frame: usually none. `wading` is
  /// whether the avatar [`super::is_wading`].
  pub fn step(&mut self, length: f64, avatar: &Swimmer, wading: bool) -> Vec<f64> {
    let dt = frame_length(length);
    let mut sizes = Vec::new();
    let moving = avatar.speed > MOVING_FROM;

    self.stroke -= dt
      * if moving {
        STROKES_MOVING
      } else {
        STROKES_TREADING
      };

    // Breaking the surface, going under or coming up, sends out a burst of rings.
    if avatar.submerged != self.was_under || (avatar.swimming && !self.was_afloat) {
      sizes.extend(SPLASH_SIZES);
    }

    self.was_under = avatar.submerged;
    self.was_afloat = avatar.swimming;

    if self.stroke <= 0.0 {
      // In the water the next stroke is due one stroke after this one was due, not after
      // the frame that found it, so strokes come evenly whatever the frame's length. Out
      // of it the stroke is held ready: the first step into the water makes a ring.
      self.stroke = if wading {
        max(0.0, self.stroke + 1.0)
      } else {
        0.0
      };

      if wading {
        sizes.push(if moving { STROKE_SIZE } else { TREADING_SIZE });
      }
    }

    sizes
  }
}
