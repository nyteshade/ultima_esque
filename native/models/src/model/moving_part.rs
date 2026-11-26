//! A part of a model that turns on an axis: a door on its hinges, a mill's sails.

use crate::math::Vec3;
use crate::mesh::Mesh;

/// How a part moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Motion {
  /// Swings open about its hinges by up to `swing` radians.
  Door {
    /// The widest it opens, in radians.
    swing: f64,
  },
  /// Turns for as long as the wind blows.
  Sails,
  /// Sweeps round steadily: a lighthouse's lamp.
  Lamp,
}

/// A part that turns about an axis of its model. It is built in its resting place (a
/// door shut), in the model's own space; turning it about `axis` through `pivot` moves
/// it.
#[derive(Debug, Clone, PartialEq)]
pub struct MovingPart {
  /// What of the part has an inside: a closed solid.
  pub mesh: Mesh,
  /// What of the part is thin enough to be seen from both sides: a sail's cloth. Empty
  /// for most parts.
  pub sheets: Mesh,
  /// A point on the axis it turns about, in metres.
  pub pivot: Vec3,
  /// The direction of the axis, one metre long.
  pub axis: Vec3,
  /// How it moves.
  pub motion: Motion,
}
