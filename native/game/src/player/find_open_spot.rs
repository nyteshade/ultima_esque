//! A place to stand near a point. Mirrors `findOpenSpot` in `renderer/main.js`.

use std::f64::consts::PI;

use world::WorldSampler;
use world::js_number::{cos, sin};

use super::obstacles::Obstacles;
use crate::game_error::GameError;

/// How many rings are searched before giving up. Same value as `ring < 40` in main.js.
const RINGS: u32 = 40;

/// Places tried on each ring. Same value as both `16`s in main.js.
const STEPS: u32 = 16;

/// How much further out each ring is, in tiles. Same value as `ring * 0.5` in main.js.
const RING_STEP: f64 = 0.5;

/// A full turn is this many times pi, in radians. Same value as `Math.PI * 2`.
const PIS_IN_A_TURN: f64 = 2.0;

/// Finds a place to stand near a point by searching outward in a spiral: the nearest open
/// spot found, in tiles, or the point itself if there is none within twenty tiles. Open
/// is where `obstacles` lets the avatar stand: ground that is not shut, clear of every
/// solid thing drawn on it.
///
/// # Errors
///
/// [`GameError::Render`] when what stands near cannot be worked out.
pub fn find_open_spot(
  obstacles: &Obstacles,
  sampler: &WorldSampler<'_>,
  x: f64,
  y: f64,
) -> Result<(f64, f64), GameError> {
  for ring in 0..RINGS {
    for step in 0..STEPS {
      let turn = f64::from(step) / f64::from(STEPS) * PI * PIS_IN_A_TURN;
      let px = x + cos(turn) * f64::from(ring) * RING_STEP;
      let py = y + sin(turn) * f64::from(ring) * RING_STEP;

      if !obstacles.blocked(sampler, px, py)? {
        return Ok((px, py));
      }
    }
  }

  Ok((x, y))
}
