//! How the things of the terrain's chunks come and go: their models uploaded a few
//! megabytes a frame, the chunk's things kept once all its models are on the GPU, and let
//! go with the chunk.

use std::time::Instant;

use super::things_renderer::{ChunkOfThings, Held, ThingsRenderer};
use crate::gpu::Gpu;
use crate::render_error::RenderError;
use crate::things::placed_thing::ChunkThings;
use crate::things::thing_levels::LevelFade;

/// The most bytes of models uploaded in a frame that does not wait for its whole view,
/// unless a single model is larger, which then goes up alone. Writing a model's corners
/// into the GPU's buffers runs at about 1.5 gigabytes a second on this machine (measured
/// over the town walk), so this is about 5 ms of the frame's own thread: a town's
/// buildings, hundreds of megabytes that once went up in one frame and stopped the window
/// for seconds, now go up over a second or two while they stand far off in the haze.
const MODEL_BYTES_PER_FRAME: u64 = 8 * 1024 * 1024;

/// What uploading models did in one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModelUploads {
  /// How many models went up.
  pub(crate) models: u32,
  /// Their bytes.
  pub(crate) bytes: u64,
  /// How long it took on the frame's own thread, in microseconds.
  pub(crate) microseconds: u64,
}

impl ThingsRenderer {
  /// Takes in what stands in the chunk at `position` of the terrain's cache. Its things are
  /// kept once every model they name is on the GPU (`upload_models`); until then the
  /// chunk's things are not drawn. Anything handed over for the same place before and still
  /// waiting is dropped for it.
  pub(crate) fn keep(&mut self, position: usize, built: ChunkThings) {
    let now = Instant::now();

    if let Some(at) = self.waiting.iter().position(|(held, _)| *held == position)
      && let Some((_, stale)) = self.waiting.remove(at)
    {
      for (id, _) in stale.models {
        self.store.rest(id, now);
      }
    }

    self.waiting.push_back((position, built));
  }

  /// Uploads the models the waiting chunks name, the first handed over first, and keeps
  /// each chunk's things once its models are all up. In a frame that waits for its whole
  /// view (`everything`) every one goes up; otherwise at most [`MODEL_BYTES_PER_FRAME`],
  /// or one model larger than that.
  ///
  /// # Errors
  ///
  /// As [`ModelStore::add`](crate::things::model_store::ModelStore::add).
  pub(crate) fn upload_models(
    &mut self,
    gpu: &Gpu,
    everything: bool,
  ) -> Result<ModelUploads, RenderError> {
    let began = Instant::now();
    let mut done = ModelUploads::default();

    'chunks: while let Some((position, built)) = self.waiting.front() {
      let position = *position;

      for (id, chain) in &built.models {
        if self.store.get(*id).is_some() {
          continue;
        }

        if !everything && done.models > 0 && done.bytes >= MODEL_BYTES_PER_FRAME {
          break 'chunks;
        }

        done.bytes += self.store.add(gpu, *id, chain)?;
        done.models += 1;
      }

      if let Some((_, built)) = self.waiting.pop_front() {
        self.place(position, built);
      }
    }

    done.microseconds = u64::try_from(began.elapsed().as_micros()).unwrap_or(u64::MAX);

    Ok(done)
  }

  /// Keeps the things of the chunk at `position`, every model of which is uploaded, the
  /// widest first, in place of what the chunk named before.
  fn place(&mut self, position: usize, built: ChunkThings) {
    let now = Instant::now();

    // A chunk kept again lets go of what it named before.
    if let Some(Some(old)) = self.chunks.get_mut(position).map(Option::take) {
      for id in old.models {
        self.store.release(id, now);
      }
    }

    for (id, _) in &built.models {
      self.store.hold(*id);
    }

    let models = built.models.iter().map(|(id, _)| *id).collect();

    let mut things: Vec<Held> = built
      .things
      .into_iter()
      .filter_map(|thing| {
        let model = self.store.get(thing.model)?;
        let scale = f64::from(thing.scale);

        let scaled = |corner: [f64; 3]| corner.map(|part| crate::narrow(part * scale));

        Some(Held {
          thing,
          radius: crate::narrow(model.radius * scale),
          middle: crate::narrow(model.middle_height * scale),
          bounds: (scaled(model.bounds.0), scaled(model.bounds.1)),
        })
      })
      .collect();

    things.sort_by(|a, b| b.radius.total_cmp(&a.radius));

    let mut lowest = f64::INFINITY;
    let mut highest = f64::NEG_INFINITY;
    let mut overhang = 0.0_f64;

    for held in &things {
      let middle = f64::from(held.thing.place[1] + held.middle);
      let radius = f64::from(held.radius);

      lowest = lowest.min(middle - radius);
      highest = highest.max(middle + radius);
      overhang = overhang.max(radius);
    }

    if let Some(slot) = self.chunks.get_mut(position) {
      *slot = Some(ChunkOfThings {
        fades: vec![LevelFade::default(); things.len()],
        things,
        lowest,
        highest,
        overhang,
        models,
      });
    }
  }

  /// Lets go of what stands in every chunk `held` says the terrain no longer keeps, kept or
  /// still waiting for its models, and of every model that has rested unnamed long enough.
  pub(crate) fn let_go(&mut self, held: impl Fn(usize) -> bool) {
    let now = Instant::now();

    for (position, chunk) in self.chunks.iter_mut().enumerate() {
      if chunk.is_some() && !held(position) {
        for id in chunk.take().map(|chunk| chunk.models).unwrap_or_default() {
          self.store.release(id, now);
        }
      }
    }

    let (kept, dropped): (Vec<_>, Vec<_>) = std::mem::take(&mut self.waiting)
      .into_iter()
      .partition(|(position, _)| held(*position));

    self.waiting = kept.into();

    for (id, _) in dropped.into_iter().flat_map(|(_, built)| built.models) {
      self.store.rest(id, now);
    }

    self.store.settle(now);
  }
}
