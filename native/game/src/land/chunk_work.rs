//! Working out one chunk's solid outlines, on the frame's thread or on one of its own.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use render::{ChunkCoord, ThingSource};
use world::wrap::nearest_wrapped_delta;

use super::solid_chunk::SolidChunk;
use super::solid_ground::BuiltGround;
use crate::game_error::GameError;

/// How many chunks away from the walker's own a chunk's outlines are kept, counted the
/// short way round the map: the one ring a question reads and one more, so a walker pacing
/// to and fro across a chunk's edge works nothing out twice. Counted from the walker's own
/// chunk, not from the chunk being built: a question reads the nine chunks round the
/// walker, and the far corner of those nine is two rings from the near one, so counting
/// from the chunk just built would let go of a chunk the same question is about to ask
/// for.
pub(super) const KEPT_RINGS: f64 = 2.0;

/// One chunk's outlines as they are kept: built, being built on another thread, or failed
/// with the reason.
#[derive(Clone)]
pub(super) enum Slot {
  /// Built.
  Built(Arc<SolidChunk>),
  /// Being built on another thread.
  Building,
  /// Building failed; the reason.
  Failed(String),
}

/// What working out one chunk's outlines needs, held apart from `LandSolids` so that it
/// can be done on a thread of its own.
#[derive(Clone)]
pub(super) struct ChunkWork {
  /// Whoever says what stands in each chunk.
  pub(super) land: Arc<dyn ThingSource>,
  /// Whoever says what ground has been built in each chunk, if any has.
  pub(super) built: Option<Arc<dyn BuiltGround>>,
  /// Where the outlines are kept, shared with `LandSolids`.
  pub(super) chunks: Arc<Mutex<BTreeMap<(u32, u32), Slot>>>,
  /// Side of one chunk, in meters.
  pub(super) chunk_meters: f64,
  /// Chunks across the map and down it.
  pub(super) across: (f64, f64),
  /// The chunk the walker asking is in: what the chunks kept are counted from.
  pub(super) centre: ChunkCoord,
}

impl ChunkWork {
  /// Works out `chunk`'s outlines, with no lock held, and keeps them, letting go of those
  /// more than [`KEPT_RINGS`] from the walker's own chunk ([`ChunkWork::centre`]); a
  /// failure is kept in the chunk's place instead.
  pub(super) fn run(&self, chunk: ChunkCoord) -> Result<Arc<SolidChunk>, GameError> {
    let worked = self.work(chunk);
    let mut chunks = self.chunks.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (chunk.cx, chunk.cy);

    match &worked {
      Ok(built) => {
        let rings = |a: u32, b: u32, count: f64| {
          nearest_wrapped_delta(f64::from(a), f64::from(b), count).abs()
        };

        // Counted from the walker's own chunk, not from the one just built: one question
        // reads the nine chunks round the walker, and the far corner of those nine is two
        // rings from the near one. Counting from the chunk just built would let go of a
        // chunk the same question is about to ask for, and every frame would work the
        // same nine chunks out again.
        chunks.retain(|(cx, cy), _| {
          rings(*cx, self.centre.cx, self.across.0) <= KEPT_RINGS
            && rings(*cy, self.centre.cy, self.across.1) <= KEPT_RINGS
        });
        chunks.insert(key, Slot::Built(Arc::clone(built)));
      }
      Err(error) => {
        chunks.insert(key, Slot::Failed(error.to_string()));
      }
    }

    worked
  }

  /// Works out `chunk`'s outlines from what the land stands in it and the ground it has
  /// built there.
  fn work(&self, chunk: ChunkCoord) -> Result<Arc<SolidChunk>, GameError> {
    let ground = match &self.built {
      Some(built) => built.built(chunk)?,
      None => Vec::new(),
    };

    Ok(Arc::new(SolidChunk::of(
      &self.land.chunk(chunk)?,
      &ground,
      chunk,
      self.chunk_meters,
    )?))
  }
}
