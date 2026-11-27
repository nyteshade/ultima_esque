//! Chunk meshes built on other threads, so that streaming never stalls a frame.

use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

use rules::GroundPalette;
use world::World;

use super::chunk_coord::ChunkCoord;
use super::chunk_grid::ChunkGrid;
use super::chunk_mesh::ChunkMesh;
use crate::render_error::RenderError;
use crate::worker_priority::yield_to_the_frame;

/// The builders' share of the machine's processors is one in this many: half. See
/// [`ChunkBuilder::workers_for_this_machine`] for why.
const BUILDER_SHARE: usize = 2;

/// One answer from a worker: the chunk it was asked for and what was built for it.
type Built<T> = (ChunkCoord, T);

/// What a builder of the ground alone builds for a chunk: its mesh, or why it has none.
pub type BuiltMesh = Result<ChunkMesh, RenderError>;

/// What the frame thread and the workers share.
struct Orders {
  /// The chunks waiting to be built, the most wanted first.
  waiting: VecDeque<ChunkCoord>,
  /// For each chunk, by `ChunkGrid::index_of`: a worker has taken it and its answer has not
  /// yet been collected.
  taken: Vec<bool>,
  /// Set when the builder is dropped: the workers stop when they next look.
  closed: bool,
}

/// The shared orders, and what the workers sleep on while there are none.
type Shared = Arc<(Mutex<Orders>, Condvar)>;

/// Builds what a chunk is drawn from on worker threads: its mesh, and with
/// [`ChunkBuilder::with`] whatever else stands in it. Needs no GPU: what is built is plain
/// data, and uploading it is the caller's job.
///
/// Each frame the caller says which chunks it wants, most wanted first
/// ([`ChunkBuilder::order`]), and collects whatever has been finished
/// ([`ChunkBuilder::collect`]). A chunk no longer wanted is dropped from the queue unless a
/// worker has already started it.
pub struct ChunkBuilder<T = BuiltMesh> {
  /// The orders shared with the workers.
  shared: Shared,
  /// Where finished chunks arrive.
  finished: Receiver<Built<T>>,
  /// The worker threads, joined when the builder is dropped.
  workers: Vec<JoinHandle<()>>,
  /// How the world is cut into chunks.
  grid: ChunkGrid,
}

/// The lock on the orders. A poisoned lock only means another thread panicked while holding
/// it; the orders are plain flags and a queue, still usable.
fn orders(shared: &Shared) -> std::sync::MutexGuard<'_, Orders> {
  shared.0.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What one worker does: take the most wanted chunk, build it, send it, until told to stop.
fn work<T>(
  shared: &Shared,
  finished: &Sender<Built<T>>,
  grid: &ChunkGrid,
  build: &(dyn Fn(ChunkCoord) -> T + Send + Sync),
) {
  // A chunk a moment late is drawn from the horizon meanwhile; a frame kept waiting for a
  // processor is seen. Where the system takes no such request the builder runs as it was.
  let _behind = yield_to_the_frame();

  loop {
    let chunk = {
      let mut orders = orders(shared);

      loop {
        if orders.closed {
          return;
        }

        if let Some(chunk) = orders.waiting.pop_front() {
          if let Some(taken) = grid
            .index_of(chunk)
            .and_then(|position| orders.taken.get_mut(position))
          {
            *taken = true;
          }

          break chunk;
        }

        orders = shared
          .1
          .wait(orders)
          .unwrap_or_else(PoisonError::into_inner);
      }
    };

    // The receiver is gone only when the builder is being dropped, which also closes the
    // orders, so the next look at them ends this worker.
    let _ = finished.send((chunk, build(chunk)));
  }
}

impl ChunkBuilder<BuiltMesh> {
  /// How many worker threads to build with on this machine: half the processors it can run
  /// at once, and never fewer than one.
  ///
  /// The other half is left to the frame: its own thread, and the threads the GPU driver
  /// finishes work on, must find a processor free the moment they need one, or the frame
  /// waits for a builder to be moved aside. Measured on the 16 processors of an M3 Max over
  /// the bench's flight, a frame drawn while chunks were being built took 1.1 ms with 4 to 8
  /// builders (0.97 ms with none at work), 1.5 to 2.1 ms with 11 to 14, and 3.3 ms with 15.
  /// One builder alone keeps up with the fastest flight several times over, so the half
  /// that is kept back costs the ground nothing.
  #[must_use]
  pub fn workers_for_this_machine() -> usize {
    thread::available_parallelism()
      .map_or(1, |processors| (processors.get() / BUILDER_SHARE).max(1))
  }

  /// Starts `workers` threads (at least one) that build meshes of `world`.
  ///
  /// # Errors
  ///
  /// [`RenderError::ChunkBuilderStopped`] when the system will not start a thread.
  pub fn new(
    world: &Arc<World>,
    grid: ChunkGrid,
    palette: &GroundPalette,
    workers: usize,
  ) -> Result<Self, RenderError> {
    let (world, palette) = (Arc::clone(world), palette.clone());

    Self::with(grid, workers, move |chunk| {
      ChunkMesh::build(&world, &grid, &palette, chunk)
    })
  }
}

impl<T: Send + 'static> ChunkBuilder<T> {
  /// Starts `workers` threads (at least one) that each answer a chunk with `build`, which
  /// must be safe to call from several threads at once.
  ///
  /// # Errors
  ///
  /// [`RenderError::ChunkBuilderStopped`] when the system will not start a thread.
  pub fn with(
    grid: ChunkGrid,
    workers: usize,
    build: impl Fn(ChunkCoord) -> T + Send + Sync + 'static,
  ) -> Result<Self, RenderError> {
    let shared: Shared = Arc::new((
      Mutex::new(Orders {
        waiting: VecDeque::new(),
        taken: grid.chunks().map(|_| false).collect(),
        closed: false,
      }),
      Condvar::new(),
    ));
    let (sender, finished) = mpsc::channel();
    let build: Arc<dyn Fn(ChunkCoord) -> T + Send + Sync> = Arc::new(build);
    let mut builder = Self {
      shared,
      finished,
      workers: Vec::new(),
      grid,
    };

    for _ in 0..workers.max(1) {
      let (shared, sender) = (Arc::clone(&builder.shared), sender.clone());
      let build = Arc::clone(&build);
      let worker = thread::Builder::new()
        .name("chunk builder".to_owned())
        .spawn(move || work(&shared, &sender, &grid, build.as_ref()))
        // Dropping `builder` on the way out stops the workers already started.
        .map_err(|_| RenderError::ChunkBuilderStopped { pending: 0 })?;

      builder.workers.push(worker);
    }

    Ok(builder)
  }

  /// Says which chunks are wanted, the most wanted first. This replaces what was wanted
  /// before: a chunk left out is no longer built unless a worker has already started it, and
  /// a chunk a worker has started is not started again.
  pub fn order(&self, wanted: impl IntoIterator<Item = ChunkCoord>) {
    let mut orders = orders(&self.shared);
    let waiting = wanted
      .into_iter()
      .filter(|chunk| {
        self
          .grid
          .index_of(*chunk)
          .and_then(|position| orders.taken.get(position))
          .is_some_and(|taken| !taken)
      })
      .collect();

    orders.waiting = waiting;
    drop(orders);
    self.shared.1.notify_all();
  }

  /// How many chunks are waiting or being built, and not yet collected.
  #[must_use]
  pub fn pending(&self) -> usize {
    let orders = orders(&self.shared);

    orders.waiting.len() + orders.taken.iter().filter(|taken| **taken).count()
  }

  /// Notes that a chunk's answer has been collected, so it may be ordered again.
  fn collected(&self, built: Built<T>) -> Built<T> {
    if let Some(position) = self.grid.index_of(built.0)
      && let Some(taken) = orders(&self.shared).taken.get_mut(position)
    {
      *taken = false;
    }

    built
  }

  /// Every mesh finished since the last call, without waiting for any more.
  pub fn collect(&self) -> Vec<Built<T>> {
    self
      .finished
      .try_iter()
      .map(|built| self.collected(built))
      .collect()
  }

  /// Waits for the next mesh to be finished. `None` when nothing is waiting or being built.
  ///
  /// # Errors
  ///
  /// [`RenderError::ChunkBuilderStopped`] when every worker has stopped with chunks unbuilt.
  pub fn wait(&self) -> Result<Option<Built<T>>, RenderError> {
    let pending = self.pending();

    if pending == 0 {
      // A mesh may have been finished between the last collection and now.
      return Ok(
        self
          .finished
          .try_recv()
          .ok()
          .map(|built| self.collected(built)),
      );
    }

    self
      .finished
      .recv()
      .map(|built| Some(self.collected(built)))
      .map_err(|_| RenderError::ChunkBuilderStopped { pending })
  }
}

impl<T> Drop for ChunkBuilder<T> {
  fn drop(&mut self) {
    orders(&self.shared).closed = true;
    self.shared.1.notify_all();

    for worker in self.workers.drain(..) {
      // A worker that panicked has nothing more to say; the builder is going away either way.
      let _ = worker.join();
    }
  }
}
