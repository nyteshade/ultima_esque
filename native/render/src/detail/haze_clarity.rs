//! How much of a thing's detail the haze leaves to be seen.

use rules::fog::Fog;

/// What the haze leaves of a thing at a distance: 1 nearer than the haze begins, 0 where
/// it is complete, and between the two the same smooth fade the shaders draw with
/// (`haze_at` in scene/frame.wgsl, a smoothstep between the fog's two distances, from
/// the eye).
///
/// The haze lays its own colour over a thing in that share, so what is left of every
/// difference the thing shows, its outline and the errors of a coarse level among them,
/// is this share of what it would be in clear air. A level whose error is two pixels,
/// seen through haze that has hidden half of what is behind it, differs from the finer
/// level by as much as an error of one pixel does in clear air: the haze is a distance's
/// worth of detail taken away, and the level of detail can follow it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HazeClarity {
  /// Where the haze begins, in meters from the eye.
  near_meters: f64,
  /// Where it is complete, in meters from the eye.
  far_meters: f64,
}

impl HazeClarity {
  /// The clarity of the air the `fog` describes.
  #[must_use]
  pub fn of(fog: &Fog) -> Self {
    Self {
      near_meters: fog.near_meters,
      far_meters: fog.far_meters,
    }
  }

  /// Air with no haze at all: everything is seen whole at any distance.
  #[must_use]
  pub fn clear() -> Self {
    Self {
      near_meters: f64::INFINITY,
      far_meters: f64::INFINITY,
    }
  }

  /// What the haze leaves of a point `distance_meters` from the eye, 0–1.
  #[must_use]
  pub fn at(&self, distance_meters: f64) -> f64 {
    // A distance that is not a number is nearer than the haze, as everything is.
    if distance_meters.is_nan() || distance_meters <= self.near_meters {
      return 1.0;
    }

    if distance_meters >= self.far_meters {
      return 0.0;
    }

    let t = (distance_meters - self.near_meters) / (self.far_meters - self.near_meters);

    1.0 - t * t * (3.0 - 2.0 * t)
  }
}
