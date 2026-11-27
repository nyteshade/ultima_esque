//! What stands in one chunk, as whoever knows the world hands it to the renderer.

use std::sync::Arc;

use models::LodChain;

use crate::render_error::RenderError;
use crate::terrain::ChunkCoord;

/// The name the renderer knows a model by: a small number of the source's own choosing,
/// the same for the same model every time. Numbers should be dense from 0, since the
/// renderer keeps a list as long as the largest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModelId(pub u32);

/// One thing standing in a chunk: which model, where, how turned, how large and how
/// coloured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedThing {
  /// Which model.
  pub model: ModelId,
  /// Where the model's origin is: meters east of the chunk's north-west corner, meters
  /// above sea level, meters south of the corner.
  pub place: [f32; 3],
  /// How it is turned, as a unit quaternion: x, y, z, w.
  pub turn: [f32; 4],
  /// Its size, as a multiple of the model's.
  pub scale: f32,
  /// What the colour of everything but its leaves is multiplied by.
  pub tint: [f32; 3],
  /// What the colour of its leaves is multiplied by.
  pub leaf_tint: [f32; 3],
  /// Where it is in the wind's sway, in radians.
  pub phase: f32,
  /// Whether it is drawn into the shadow maps.
  pub casts_shadow: bool,
}

impl PlacedThing {
  /// The quaternion of a turn of `radians` about the vertical, counter-clockwise seen from
  /// above: what three.js's `setFromAxisAngle(up, radians)` gives.
  #[must_use]
  pub fn turned_about_vertical(radians: f64) -> [f32; 4] {
    let half = radians / 2.0;

    [
      0.0,
      crate::narrow(half.sin()),
      0.0,
      crate::narrow(half.cos()),
    ]
  }
}

/// Everything that stands in one chunk, with the models it is drawn from.
#[derive(Debug, Clone, Default)]
pub struct ChunkThings {
  /// The things.
  pub things: Vec<PlacedThing>,
  /// Every model `things` names, once each, built at all four levels of detail. The
  /// renderer uploads those it has not met before.
  pub models: Vec<(ModelId, Arc<LodChain>)>,
}

/// Whoever knows what stands where. Asked on the chunk builder's threads, once for each
/// chunk as it comes into view, so it must answer from any thread.
pub trait ThingSource: Send + Sync {
  /// Everything that stands in `chunk`.
  ///
  /// # Errors
  ///
  /// [`RenderError::Things`], or whichever error says why the chunk has no answer: the
  /// frame that would have drawn it returns the error.
  fn chunk(&self, chunk: ChunkCoord) -> Result<ChunkThings, RenderError>;

  /// Whether the place `east_meters` east and `south_meters` south of the map's
  /// north-west corner is built on: under a floor, a paved way or a wall, where nothing
  /// grows. Whatever scatters small things over the ground (grass, flowers, crops) asks
  /// before it plants one. A source that builds nothing need not answer: nowhere is.
  ///
  /// # Errors
  ///
  /// As [`ThingSource::chunk`].
  fn built_on(&self, _east_meters: f64, _south_meters: f64) -> Result<bool, RenderError> {
    Ok(false)
  }
}

/// One thing placed by the frame and not by a chunk: a door on its hinges, a mill's sails,
/// a model looked at alone. Its model must have been handed over with `Scene::add_model`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LooseThing {
  /// Which model.
  pub model: ModelId,
  /// Where the model's origin is on the map: meters east of its north-west corner, meters
  /// above sea level, meters south of the corner.
  pub place: [f64; 3],
  /// How it is turned, as a unit quaternion: x, y, z, w.
  pub turn: [f32; 4],
  /// Its size, as a multiple of the model's.
  pub scale: f32,
  /// What the colour of everything but its leaves is multiplied by.
  pub tint: [f32; 3],
  /// What the colour of its leaves is multiplied by.
  pub leaf_tint: [f32; 3],
  /// The level of detail to draw it with, 0 the finest, or `None` to choose by its size
  /// on screen as for everything else.
  pub level: Option<u8>,
}
