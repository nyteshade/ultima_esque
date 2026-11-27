//! How high a sitter is put.

use super::animate::SITTING_DROP;
use super::joint::{HIP_HEIGHT, LEG_RADIUS};

/// How high to put a figure that is `sitting` or `sitting-on-ground` so that its thighs
/// rest on a seat `seat` metres up (the ground itself, for one who sits on it), the
/// figure being `height` times the usual height. Seated, the hips are `SITTING_DROP`
/// below where they stand and a thigh's thickness above the seat, and every length of the
/// figure is `height` times the usual. Mirrors `seatedAt` in character.js, where a
/// figure made with no height is the usual: pass 1 for it.
#[must_use]
pub fn seated_at(seat: f64, height: f64) -> f64 {
  seat + height * (LEG_RADIUS - (HIP_HEIGHT - SITTING_DROP))
}
