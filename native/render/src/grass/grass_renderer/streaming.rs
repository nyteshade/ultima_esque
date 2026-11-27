//! Taking in built patches, ordering more and letting go of the furthest.

use rules::grass::{BUILDS_PER_FRAME, CellPlace};
use wgpu::util::DeviceExt;
use world::js_number::to_int32;

use super::grass_renderer::{GrassRenderer, HeldCell};
use crate::gpu::Gpu;
use crate::grass::built_cell::{BuiltCell, CellKey};
use crate::grass::grass_tier::{GrassTier, PatchKey};
use crate::render_error::RenderError;
use crate::scene::GroundReadiness;

/// A cell of the rule's as this renderer names it. The rule counts in doubles, as the
/// JavaScript does; a cell's column and row are whole numbers far within an `i32`.
fn key_of(place: CellPlace) -> CellKey {
  place.map(to_int32)
}

impl GrassRenderer {
  /// Asks a tier which patches to let go of and which to fill now that the focus is at
  /// `focus` (meters east and south), and does the first and orders the second. Says
  /// whether the tier had nothing more to fill.
  fn step(&mut self, tier: GrassTier, focus: [f64; 2]) -> bool {
    let [x, z] = focus;
    let (dropped, built): (Vec<CellKey>, Vec<CellKey>) = match tier {
      GrassTier::Near => {
        let step = self.cells.step(x, z);

        (
          step.dropped.into_iter().map(key_of).collect(),
          step.built.into_iter().map(key_of).collect(),
        )
      }
      GrassTier::Far => {
        let step = self.blocks.step(x, z);

        (step.dropped, step.built)
      }
    };

    for patch in dropped.into_iter().map(|key| (tier, key)) {
      self.builder.forget(patch);
      self.awaited.retain(|awaited| *awaited != patch);
      self.uploads.retain(|(waiting, _built)| *waiting != patch);
      self.held.remove(&patch);
    }

    let wanted: Vec<PatchKey> = built.into_iter().map(|key| (tier, key)).collect();

    self.awaited.extend(&wanted);
    self.builder.order(wanted.iter().copied());

    wanted.is_empty()
  }

  /// Sets a finished patch in the queue for the GPU, if it is still wanted and not there
  /// already: a patch let go of and asked for again while a worker was on it is answered
  /// twice.
  fn accept(
    &mut self,
    (patch, built): (PatchKey, Result<BuiltCell, RenderError>),
  ) -> Result<(), RenderError> {
    let built = built?;

    if self.awaited.contains(&patch)
      && !self
        .uploads
        .iter()
        .any(|(waiting, _built)| *waiting == patch)
    {
      self.uploads.push_back((patch, built));
    }

    Ok(())
  }

  /// Uploads one patch's clumps and keeps them.
  fn keep(&mut self, gpu: &Gpu, patch: PatchKey, built: &BuiltCell) {
    let ranges = std::array::from_fn(|kind| built.range(kind));
    // A buffer cannot be empty; a patch where nothing grows is kept without one.
    let instances = (!built.instances.is_empty()).then(|| {
      gpu
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
          label: Some("grass patch"),
          contents: bytemuck::cast_slice(&built.instances),
          usage: wgpu::BufferUsages::VERTEX,
        })
    });

    self.awaited.retain(|awaited| *awaited != patch);
    self.held.insert(
      patch,
      HeldCell {
        instances,
        ranges,
        low: built.low,
        high: built.high,
      },
    );
  }

  /// Follows the focus to `focus` (meters east and south, which need not be within the
  /// map): lets go of the patches now out of range, orders the ones that have come within
  /// it, and uploads patches the builder has finished, a few a frame. With
  /// [`GroundReadiness::WholeView`] it waits until every patch within range is uploaded.
  /// Returns how many patches were uploaded.
  ///
  /// # Errors
  ///
  /// [`RenderError::Rules`] or [`RenderError::World`] when the world's grids do not hold
  /// what its manifest says, or [`RenderError::CellBuilderStopped`].
  pub(super) fn take_in(
    &mut self,
    gpu: &Gpu,
    focus: [f64; 2],
    readiness: GroundReadiness,
  ) -> Result<u32, RenderError> {
    let whole = readiness == GroundReadiness::WholeView;

    for (tier, at) in GrassTier::ALL.into_iter().zip(0..) {
      let [wide, deep] = tier.span_meters(self.cell);
      let patch = key_of([focus[0] / wide, focus[1] / deep].map(f64::floor));

      // A tier fills some patches each time it is asked, and once it has no more to fill
      // it has nothing to say until the focus is in another patch: it is not asked again
      // till then, which saves walking its list of patches every frame.
      while self
        .settled
        .get(at)
        .is_some_and(|settled| *settled != Some(patch))
      {
        let filled = self.step(tier, focus);

        if let Some(settled) = self.settled.get_mut(at) {
          *settled = filled.then_some(patch);
        }

        if !whole {
          break;
        }
      }
    }

    for built in self.builder.collect() {
      self.accept(built)?;
    }

    while whole && self.uploads.len() < self.awaited.len() {
      let Some(built) = self.builder.wait()? else {
        break;
      };

      self.accept(built)?;
    }

    // As many a frame as the rule fills, so that the queue never grows: all of them when
    // the frame waits for its whole view.
    let count = if whole {
      self.uploads.len()
    } else {
      self.uploads.len().min(BUILDS_PER_FRAME)
    };
    let ready: Vec<(PatchKey, BuiltCell)> = self.uploads.drain(..count).collect();

    for (patch, built) in &ready {
      self.keep(gpu, *patch, built);
    }

    Ok(u32::try_from(ready.len()).unwrap_or(u32::MAX))
  }
}
