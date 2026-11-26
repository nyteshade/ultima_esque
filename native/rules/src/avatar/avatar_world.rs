//! The parts of a world the avatar moves through.

use world::{Manifest, WorldSampler};

use crate::collision::Collision;
use crate::water_surface::Sea;

/// What [`crate::avatar::step`] reads of a world: its sizes and speed classes, its
/// lookups, what stands in the way, and its sea at the moment of the frame. The four must
/// be of the same world.
#[derive(Debug, Clone, Copy)]
pub struct AvatarWorld<'world> {
  /// The world's manifest: tile size, sea level and speed classes.
  pub manifest: &'world Manifest,
  /// The lookups over the world.
  pub sampler: &'world WorldSampler<'world>,
  /// Collision checks made for the world.
  pub collision: &'world Collision,
  /// The sea at this moment: a swimmer floats in its surface and a floe lies in it,
  /// wherever the tide and the swell have carried that.
  pub sea: Sea,
}
