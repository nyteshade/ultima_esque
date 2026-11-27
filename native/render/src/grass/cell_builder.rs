//! Cells of ground cover built on other threads, so that walking never stalls a frame.

use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use rules::grass::GrassCover;
use world::{World, WorldSampler};

use super::built_cell::BuiltCell;
use super::grass_tier::PatchKey;
use crate::render_error::RenderError;
use crate::things::ThingSource;
use crate::worker_priority::yield_to_the_frame;

/// One answer from a worker: the cell it was asked for and what grows there, or why that
/// could not be worked out.
type Built = (PatchKey, Result<BuiltCell, RenderError>);

/// What the frame thread and the workers share.
struct Orders {
  /// The cells waiting to be built, in the order they were asked for.
  waiting: VecDeque<PatchKey>,
  /// How many cells a worker has taken whose answers have not yet been collected.
  taken: usize,
  /// Set when the builder is dropped: the workers stop when they next look.
  closed: bool,
}

/// The shared orders, and what the workers sleep on while there are none.
type Shared = Arc<(Mutex<Orders>, Condvar)>;

/// Scatters the ground cover of cells on worker threads, as the terrain's `ChunkBuilder`
/// builds its chunks. Needs no GPU: what is built is plain data, and uploading it is the
/// caller's job.
///
/// The caller asks for cells as they come within reach ([`CellBuilder::order`]), takes
/// back the ones it no longer wants ([`CellBuilder::forget`]), and collects whatever has
/// been finished ([`CellBuilder::collect`]). A cell a worker has already started is
/// finished and handed over even if it was forgotten meanwhile; the caller drops it.
pub struct CellBuilder {
  /// The orders shared with the workers.
  shared: Shared,
  /// Where finished cells arrive.
  finished: Receiver<Built>,
  /// The worker threads, joined when the builder is dropped.
  workers: Vec<JoinHandle<()>>,
}

/// The lock on the orders. A poisoned lock only means another thread panicked while holding
/// it; the orders are plain counts and a queue, still usable.
fn orders(shared: &Shared) -> MutexGuard<'_, Orders> {
  shared.0.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Everything the patch `key` of `world` grows clear of what `land` has built on, on a
/// map `cells_across` cells across and down.
fn build(
  world: &World,
  cells_across: [f64; 2],
  (tier, key): PatchKey,
  land: Option<&dyn ThingSource>,
) -> Result<BuiltCell, RenderError> {
  // Making the rule reads the manifest's handful of terrains and nothing else: a few
  // hundred nanoseconds against the cell's several hundred clumps.
  let cover = GrassCover::new(world, WorldSampler::new(world)?)?;

  BuiltCell::scatter(&cover, cells_across, tier, key, land)
}

/// What one worker does: take the cell longest waited for, build it, send it, until told
/// to stop.
fn work(shared: &Shared, finished: &Sender<Built>, world: &World, land: Option<&dyn ThingSource>) {
  let cells_across = BuiltCell::cells_across(&world.manifest);
  // Grass a moment late is not seen; a frame kept waiting for a processor is. Where the
  // system takes no such request the builder runs as it was.
  let _behind = yield_to_the_frame();

  loop {
    let key = {
      let mut orders = orders(shared);

      loop {
        if orders.closed {
          return;
        }

        if let Some(key) = orders.waiting.pop_front() {
          orders.taken += 1;

          break key;
        }

        orders = shared
          .1
          .wait(orders)
          .unwrap_or_else(PoisonError::into_inner);
      }
    };

    // The receiver is gone only when the builder is being dropped, which also closes the
    // orders, so the next look at them ends this worker.
    let _ = finished.send((key, build(world, cells_across, key, land)));
  }
}

impl CellBuilder {
  /// How many threads build patches: four.
  ///
  /// Scattering a cell takes about half a millisecond, and a block of the far field is
  /// sixteen cells. A run crosses into a new row of cells every second and a half and
  /// into a new row of blocks every six, which one thread keeps up with many times over,
  /// so the threads sleep nearly all the time; what they are counted for is the first
  /// view, which waits for some six thousand cells: three seconds of work, under one on
  /// four threads. More would take processors from the terrain's builders, which are at
  /// work in the same moment, and from the frame.
  pub const WORKERS: usize = 4;

  /// Starts `workers` threads (at least one) that scatter the ground cover of `world`,
  /// leaving out what would root where `land` says the ground is built on (`None`: nowhere
  /// is). `land` is asked on those threads.
  ///
  /// # Errors
  ///
  /// [`RenderError::CellBuilderStopped`] when the system will not start a thread.
  pub fn new(
    world: &Arc<World>,
    land: Option<Arc<dyn ThingSource>>,
    workers: usize,
  ) -> Result<Self, RenderError> {
    let shared: Shared = Arc::new((
      Mutex::new(Orders {
        waiting: VecDeque::new(),
        taken: 0,
        closed: false,
      }),
      Condvar::new(),
    ));
    let (sender, finished) = mpsc::channel();
    let mut builder = Self {
      shared,
      finished,
      workers: Vec::new(),
    };

    for _ in 0..workers.max(1) {
      let (shared, sender) = (Arc::clone(&builder.shared), sender.clone());
      let world = Arc::clone(world);
      let land = land.clone();
      let worker = thread::Builder::new()
        .name("grass builder".to_owned())
        .spawn(move || work(&shared, &sender, &world, land.as_deref()))
        // Dropping `builder` on the way out stops the workers already started.
        .map_err(|_| RenderError::CellBuilderStopped { pending: 0 })?;

      builder.workers.push(worker);
    }

    Ok(builder)
  }

  /// Asks for more cells, which are built after those already asked for, in the order
  /// given.
  pub fn order(&self, cells: impl IntoIterator<Item = PatchKey>) {
    orders(&self.shared).waiting.extend(cells);
    self.shared.1.notify_all();
  }

  /// Takes back the order for a cell, unless a worker has already started it.
  pub fn forget(&self, key: PatchKey) {
    orders(&self.shared)
      .waiting
      .retain(|waiting| *waiting != key);
  }

  /// How many cells are waiting or being built, and not yet collected.
  #[must_use]
  pub fn pending(&self) -> usize {
    let orders = orders(&self.shared);

    orders.waiting.len() + orders.taken
  }

  /// Notes that a cell's answer has been collected.
  fn collected(&self, built: Built) -> Built {
    let mut orders = orders(&self.shared);

    orders.taken = orders.taken.saturating_sub(1);

    built
  }

  /// Every cell finished since the last call, without waiting for any more.
  pub fn collect(&self) -> Vec<Built> {
    self
      .finished
      .try_iter()
      .map(|built| self.collected(built))
      .collect()
  }

  /// Waits for the next cell to be finished. `None` when nothing is waiting or being built.
  ///
  /// # Errors
  ///
  /// [`RenderError::CellBuilderStopped`] when every worker has stopped with cells unbuilt.
  pub fn wait(&self) -> Result<Option<Built>, RenderError> {
    let pending = self.pending();

    if pending == 0 {
      // A cell may have been finished between the last collection and now.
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
      .map_err(|_| RenderError::CellBuilderStopped { pending })
  }
}

impl Drop for CellBuilder {
  fn drop(&mut self) {
    orders(&self.shared).closed = true;
    self.shared.1.notify_all();

    for worker in self.workers.drain(..) {
      // A worker that panicked has nothing more to say; the builder is going away either way.
      let _ = worker.join();
    }
  }
}
