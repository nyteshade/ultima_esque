//! Where the land is solid to someone walking: the outlines of what stands near a walker.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use render::{ChunkCoord, RenderError, ThingSource};
use world::World;
use world::wrap::{nearest_wrapped_delta, wrap_coord, wrap_index};

use super::land::Land;
use super::making::Making;
use super::solid_chunk::SolidChunk;
use super::solid_ground::BuiltGround;
use super::solid_hit::SolidHit;
use super::solid_walker::Walker;
use crate::game_error::GameError;

/// The chunks a walker's question reads: its own first, since that is where nearly
/// every answer is, then the eight round it, whose things can overhang the edge between.
const NEAR: [(f64, f64); 9] = [
  (0.0, 0.0),
  (-1.0, 0.0),
  (1.0, 0.0),
  (0.0, -1.0),
  (0.0, 1.0),
  (-1.0, -1.0),
  (1.0, -1.0),
  (-1.0, 1.0),
  (1.0, 1.0),
];

/// How many chunks away from the walker's own a chunk's outlines are kept, counted the
/// short way round the map: the one ring a question reads ([`NEAR`]) and one more, so a
/// walker pacing to and fro across a chunk's edge works nothing out twice.
const KEPT_RINGS: f64 = 2.0;

/// One chunk's outlines as they are kept: built, being built on another thread, or failed
/// with the reason.
#[derive(Clone)]
enum Slot {
  /// Built.
  Built(Arc<SolidChunk>),
  /// Being built on another thread.
  Building,
  /// Building failed; the reason.
  Failed(String),
}

/// What a walker meets where the outlines are not built yet: something solid with no way
/// out, so the walker waits a frame or two at the edge of what is known rather than walk
/// through a wall that is still being worked out.
const NOT_KNOWN_YET: SolidHit = SolidHit {
  way_out: [0.0, 0.0],
  thing: None,
  round: false,
};

/// The solid outlines of everything a [`ThingSource`] stands on a world, worked out from
/// the source's own answer chunk by chunk the first time a walker comes near, and let go
/// once it has walked away.
///
/// What stops a walker is therefore exactly what is drawn: the same things, at the same
/// places, turns and sizes, with the outlines their own models carry. A thing wider than
/// a chunk would be missed from two chunks off; nothing is.
pub struct LandSolids {
  /// Whoever says what stands in each chunk: the one the renderer draws from.
  land: Arc<dyn ThingSource>,
  /// Whoever says what ground has been built in each chunk, if any has.
  built: Option<Arc<dyn BuiltGround>>,
  /// The land itself, when that is who both of them are: its buildings and their doors
  /// are asked of it.
  settled: Option<Arc<Land>>,
  /// Side of one chunk, in meters.
  chunk_meters: f64,
  /// Chunks across the map and down it.
  chunks_across: f64,
  /// See `chunks_across`.
  chunks_down: f64,
  /// The outlines of the chunks near where a walker last asked, by column and row.
  chunks: Arc<Mutex<BTreeMap<(u32, u32), Slot>>>,
  /// Whether a chunk not built yet is built where it is asked for and waited for
  /// ([`Making::Build`]: a screenshot, a bench, a test, whose answers must be the same
  /// every run), or on a thread of its own while the asker is told it is not known yet
  /// ([`Making::OnlyBuilt`]: the window, whose frames must not wait).
  making: Making,
}

impl fmt::Debug for LandSolids {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("LandSolids")
      .field("chunk_meters", &self.chunk_meters)
      .field("chunks_across", &self.chunks_across)
      .field("chunks_down", &self.chunks_down)
      .finish_non_exhaustive()
  }
}

/// A chunk's column or row as the whole number it is.
fn whole(index: f64) -> u32 {
  // A wrapped index: zero or more and below the count of chunks.
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a chunk's column or row, already wrapped into the map; saturating otherwise"
  )]
  let index = index as u32;

  index
}

/// What working out one chunk's outlines needs, held apart from [`LandSolids`] so that it
/// can be done on a thread of its own.
#[derive(Clone)]
struct ChunkWork {
  /// As [`LandSolids`]'s.
  land: Arc<dyn ThingSource>,
  /// As [`LandSolids`]'s.
  built: Option<Arc<dyn BuiltGround>>,
  /// Where the outlines are kept, shared with [`LandSolids`].
  chunks: Arc<Mutex<BTreeMap<(u32, u32), Slot>>>,
  /// Side of one chunk, in meters.
  chunk_meters: f64,
  /// Chunks across the map and down it.
  across: (f64, f64),
}

impl ChunkWork {
  /// Works out `chunk`'s outlines, with no lock held, and keeps them, letting go of those
  /// more than [`KEPT_RINGS`] away; a failure is kept in the chunk's place instead.
  fn run(&self, chunk: ChunkCoord) -> Result<Arc<SolidChunk>, GameError> {
    let worked = self.work(chunk);
    let mut chunks = self.chunks.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (chunk.cx, chunk.cy);

    match &worked {
      Ok(built) => {
        let rings = |a: u32, b: u32, count: f64| {
          nearest_wrapped_delta(f64::from(a), f64::from(b), count).abs()
        };

        chunks.retain(|(cx, cy), _| {
          rings(*cx, chunk.cx, self.across.0) <= KEPT_RINGS
            && rings(*cy, chunk.cy, self.across.1) <= KEPT_RINGS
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

impl LandSolids {
  /// The solids of what `land` stands on `world`, with the ground `built` on it. `land`
  /// must be the source the picture is drawn from, so that what is seen is what stops.
  #[must_use]
  pub fn new(
    world: &World,
    land: Arc<dyn ThingSource>,
    built: Option<Arc<dyn BuiltGround>>,
  ) -> Self {
    let manifest = &world.manifest;
    let chunks = |tiles: u32| f64::from(tiles.checked_div(manifest.chunk_tiles).unwrap_or(0));

    Self {
      land,
      built,
      settled: None,
      chunk_meters: f64::from(manifest.chunk_tiles) * manifest.tile_size_meters,
      chunks_across: chunks(manifest.width_tiles),
      chunks_down: chunks(manifest.height_tiles),
      chunks: Arc::new(Mutex::new(BTreeMap::new())),
      making: Making::Build,
    }
  }

  /// The same solids, with every chunk not built yet built on a thread of its own and
  /// the asker told it is not known yet meanwhile: for the window, whose frame must never
  /// wait for a settlement to be laid out or a chunk's things to be worked out.
  #[must_use]
  pub fn built_aside(self) -> Self {
    Self {
      making: Making::OnlyBuilt,
      ..self
    }
  }

  /// The solids of `land` on `world`: the things it stands, the floors and steps it has
  /// built, and the land itself for its buildings and doors.
  #[must_use]
  pub fn of_land(world: &World, land: &Arc<Land>) -> Self {
    let things: Arc<dyn ThingSource> = Arc::<Land>::clone(land);
    let built: Arc<dyn BuiltGround> = Arc::<Land>::clone(land);

    Self {
      settled: Some(Arc::clone(land)),
      ..Self::new(world, things, Some(built))
    }
  }

  /// The land whose solids these are, if they were made of one ([`LandSolids::of_land`]).
  #[must_use]
  pub fn settled(&self) -> Option<&Arc<Land>> {
    self.settled.as_ref()
  }

  /// The outlines of one chunk, worked out if no walker has been near it lately: here and
  /// waited for, or with [`LandSolids::built_aside`] on a thread of its own, `None` until
  /// it is done. Chunks more than [`KEPT_RINGS`] from it are let go. No lock is held while
  /// a chunk is worked out.
  ///
  /// # Errors
  ///
  /// [`GameError::Render`] when the source has no answer for the chunk, as
  /// [`ThingSource::chunk`], or names a model it did not hand over.
  pub fn chunk(&self, chunk: ChunkCoord) -> Result<Option<Arc<SolidChunk>>, GameError> {
    let key = (chunk.cx, chunk.cy);

    {
      let mut chunks = self.chunks.lock().unwrap_or_else(PoisonError::into_inner);

      match chunks.get(&key) {
        Some(Slot::Built(known)) => return Ok(Some(Arc::clone(known))),
        Some(Slot::Building) => return Ok(None),
        Some(Slot::Failed(why)) => return Err(GameError::Render(RenderError::Things(why.clone()))),
        None => {}
      }

      chunks.insert(key, Slot::Building);
    }

    let work = ChunkWork {
      land: Arc::clone(&self.land),
      built: self.built.clone(),
      chunks: Arc::clone(&self.chunks),
      chunk_meters: self.chunk_meters,
      across: (self.chunks_across, self.chunks_down),
    };

    match self.making {
      Making::Build => work.run(chunk).map(Some),
      Making::OnlyBuilt => {
        let aside = work.clone();
        let started = thread::Builder::new()
          .name("solid chunk".to_owned())
          .spawn(move || {
            // A failure is kept in the chunk's slot and told to the next asker.
            let _kept = aside.run(chunk);
          });

        match started {
          Ok(_) => Ok(None),
          // With no thread to build on, it is built here, as a screenshot's is.
          Err(_) => work.run(chunk).map(Some),
        }
      }
    }
  }

  /// How many chunks' outlines are held just now.
  #[must_use]
  pub fn chunks_held(&self) -> usize {
    self
      .chunks
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .len()
  }

  /// Asks each chunk near a place, the place's own first, until `ask` has an answer; a
  /// chunk whose outlines are being worked out on another thread answers `unknown`.
  /// `ask` is given the chunk's outlines and the place in meters from that chunk's
  /// north-west corner; the place itself is `east` and `south` meters from the map's,
  /// and wraps. A place that is not a finite number is near nothing.
  fn ask_near<Answer>(
    &self,
    east: f64,
    south: f64,
    mut unknown: Option<Answer>,
    mut ask: impl FnMut(&SolidChunk, f64, f64) -> Option<Answer>,
  ) -> Result<Option<Answer>, GameError> {
    let x = wrap_coord(east, self.chunks_across * self.chunk_meters);
    let z = wrap_coord(south, self.chunks_down * self.chunk_meters);

    if x.is_nan() || z.is_nan() || self.chunk_meters <= 0.0 {
      return Ok(None);
    }

    // The wrapped place is inside the map, so its chunk is one of the map's; the `min`
    // holds a place a hair from the far edge to the last chunk.
    let column = (x / self.chunk_meters)
      .floor()
      .min(self.chunks_across - 1.0);
    let row = (z / self.chunk_meters).floor().min(self.chunks_down - 1.0);

    for (aside, below) in NEAR {
      let chunk = ChunkCoord {
        cx: whole(wrap_index(column + aside, self.chunks_across)),
        cy: whole(wrap_index(row + below, self.chunks_down)),
      };
      // The place from that chunk's corner, by the copy of the chunk beside this one. A
      // chunk not worked out yet answers `unknown`.
      let answer = match self.chunk(chunk)? {
        Some(known) => ask(
          known.as_ref(),
          x - (column + aside) * self.chunk_meters,
          z - (row + below) * self.chunk_meters,
        ),
        None => unknown.take(),
      };

      if answer.is_some() {
        return Ok(answer);
      }
    }

    Ok(None)
  }

  /// What stops `walker` standing with its middle `east` meters east and `south` meters
  /// south of the map's north-west corner and its feet `feet` meters above sea level, or
  /// `None` where it can stand. The place wraps: any copy of the map gives the same
  /// answer, and a thing across the seam stops a walker as one beside it does.
  ///
  /// A place that is not a finite number is in nothing's way, as in `rules::Collision`.
  ///
  /// # Errors
  ///
  /// As [`LandSolids::chunk`].
  pub fn first_hit(
    &self,
    east: f64,
    south: f64,
    feet: f64,
    walker: &Walker,
  ) -> Result<Option<SolidHit>, GameError> {
    // Where the outlines are not known yet, something is taken to stand in the way.
    self.ask_near(east, south, Some(NOT_KNOWN_YET), |chunk, x, z| {
      chunk.first_hit(x, z, feet, walker)
    })
  }

  /// Height of what bears `walker` standing at the same place as
  /// [`LandSolids::first_hit`] takes, above the ground itself: the highest floor, step or
  /// low stone under its middle that it can step onto from where its feet are. In meters
  /// above sea level; `None` where it stands on the ground.
  ///
  /// # Errors
  ///
  /// As [`LandSolids::chunk`].
  pub fn floor_under(
    &self,
    east: f64,
    south: f64,
    feet: f64,
    walker: &Walker,
  ) -> Result<Option<f64>, GameError> {
    let mut highest: Option<f64> = None;

    // Every chunk near is asked: a floor that overhangs from the next chunk may be the
    // higher one.
    // Where the outlines are not known yet, no floor is.
    self.ask_near(east, south, None, |chunk, x, z| -> Option<()> {
      if let Some(floor) = chunk.floor_under(x, z, feet, walker) {
        highest = Some(highest.map_or(floor, |known| known.max(floor)));
      }

      None
    })?;

    Ok(highest)
  }
}
