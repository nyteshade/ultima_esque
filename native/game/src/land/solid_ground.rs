//! Whoever knows what ground the land has built: floors, plinths and steps.

use models::Collider;
use render::{ChunkCoord, RenderError};

/// Whoever knows the ground that has been built on the land: what is drawn there as
/// part of something and is stood on, not walked round. Each piece is an outline with
/// the span of heights it fills, like a model's own collider: a walker steps onto one
/// whose top is no higher than its knee and is stopped by the side of one that is.
pub trait BuiltGround: Send + Sync {
  /// The built ground of the things that stand in `chunk`, each in meters from the
  /// chunk's north-west corner and above sea level.
  ///
  /// # Errors
  ///
  /// [`RenderError::Things`], or whichever error says why the chunk has no answer.
  fn built(&self, chunk: ChunkCoord) -> Result<Vec<Collider>, RenderError>;
}
