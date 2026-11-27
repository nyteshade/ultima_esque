//! The frame a gabled roof is built in: where it sits, which way its ridge runs and how
//! steep it is.

use crate::math::Vec3;
use crate::shape::Shape;

use super::lay::{Face, loft};

/// The frame a gabled roof is built in. Places in it are given as metres along the
/// ridge from the building's middle, metres across it (either way from under the
/// ridge) and metres up from the eaves.
pub(super) struct GableFrame {
  /// The direction the ridge runs, one metre long.
  pub(super) along: Vec3,
  /// The direction across the ridge, one metre long and level.
  pub(super) across: Vec3,
  /// Half the length of the building along the ridge, over the walls.
  pub(super) half_length: f64,
  /// Half the span of the building across the ridge, over the walls.
  pub(super) half_span: f64,
  /// Height of the eaves (the top of the walls) above the ground.
  pub(super) eaves: f64,
  /// The pitch, in radians from level.
  pub(super) pitch: f64,
  /// How far the roof overhangs the wall at the eaves, measured level.
  pub(super) overhang: f64,
  /// How far the roof overhangs each gable wall.
  pub(super) verge: f64,
}

impl GableFrame {
  /// Rise per metre of run: the tangent of the pitch.
  pub(super) fn slope(&self) -> f64 {
    self.pitch.tan()
  }

  /// Height of the top of the rafters at the ridge above the eaves.
  pub(super) fn rise(&self) -> f64 {
    self.half_span * self.slope()
  }

  /// How far the eaves' edge is from under the ridge, measured level.
  pub(super) fn reach(&self) -> f64 {
    self.half_span + self.overhang
  }

  /// Length of a slope from the eaves' edge to the ridge, measured up the slope.
  pub(super) fn slope_length(&self) -> f64 {
    self.reach() / self.pitch.cos()
  }

  /// Half the length of the roof along the ridge, verges included.
  pub(super) fn half_roof(&self) -> f64 {
    self.half_length + self.verge
  }

  /// Height above the eaves of the top of the rafters at `across` metres from under the
  /// ridge: the underside of the covering.
  pub(super) fn under(&self, across: f64) -> f64 {
    self.rise() - across.abs() * self.slope()
  }

  /// Where a place in the frame is in the building.
  pub(super) fn at(&self, along: f64, across: f64, up: f64) -> Vec3 {
    self.along * along + self.across * across + Vec3::Y * (self.eaves + up)
  }

  /// A straight bar along the ridge with the cross-section `outline`, given as (across,
  /// up from the eaves) points, from `from` to `to` along it.
  pub(super) fn bar(&self, outline: &[(f64, f64)], from: f64, to: f64) -> Shape {
    let ring = |along: f64| -> Vec<Vec3> {
      outline
        .iter()
        .map(|&(across, up)| self.at(along, across, up))
        .collect()
    };

    loft(&[ring(from), ring(to)], outline, outline)
  }

  /// The way a bar built by [`GableFrame::bar`] runs: along the ridge when it is longer
  /// that way than its cross-section is across, and otherwise along the longest side of
  /// its cross-section (a rafter's slope, a tie beam's span, a post's height).
  pub(super) fn way_of(&self, outline: &[(f64, f64)], from: f64, to: f64) -> Vec3 {
    let longest = (0..outline.len())
      .map(|at| {
        let (a, b) = (outline[at], outline[(at + 1) % outline.len()]);

        (b.0 - a.0, b.1 - a.1)
      })
      .max_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)))
      .unwrap_or((0.0, 0.0));

    if (to - from).abs() > longest.0.hypot(longest.1) {
      self.along
    } else {
      self.across * longest.0 + Vec3::Y * longest.1
    }
  }

  /// One slope as a sheet to lay things on: metres along the ridge, metres up the slope
  /// from the eaves' edge, and metres out of a plane that lies `lift` metres (measured
  /// plumb) above the top of the rafters. `side` is -1 or 1: which way from the ridge
  /// the slope falls.
  pub(super) fn slope_face(&self, side: f64, lift: f64) -> Face<'_> {
    let (sin, cos) = self.pitch.sin_cos();

    Face::bent(move |along, up_slope, out| {
      let across = self.reach() - up_slope * cos + out * sin;
      let up = self.under(self.reach()) + lift + up_slope * sin + out * cos;

      self.at(along, side * across, up)
    })
  }
}
