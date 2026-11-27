//! The gait of every figure a frame draws, carried from one frame to the next.

use std::collections::BTreeMap;

use rules::character::{FigurePose, Gait, Stance, animate};

/// Each drawn figure's gait (where it is in its stride, its breath and its lean), kept
/// by a number of the caller's choosing from one frame to the next, so each walks and
/// breathes on its own. A figure not posed in a frame is forgotten after it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FigureGaits {
  /// Each figure's gait, by its number, and whether it was posed this frame.
  gaits: BTreeMap<u64, (Gait, bool)>,
}

/// How far into its idle sway a new figure starts, per unit of its number, in seconds:
/// enough that no two figures side by side breathe and sway together. The browser's
/// figure starts at `Math.random() * 20`.
const IDLE_APART: f64 = 2.71;

/// The longest a figure's idle time starts at, in seconds. Same reach as the browser's 20.
const IDLE_REACH: f64 = 20.0;

impl FigureGaits {
  /// No figures yet.
  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  /// Moves figure `number` on by a frame of `dt` seconds at `speed` metres a second,
  /// doing `stance`, in a wind of `cloth_wind` (0–1) on its clothes; gives its pose.
  pub fn pose(
    &mut self,
    number: u64,
    dt: f64,
    speed: f64,
    stance: Stance,
    cloth_wind: f64,
  ) -> FigurePose {
    let (gait, posed) = self.gaits.entry(number).or_insert_with(|| {
      // A number past what a double counts exactly still gives some idle time.
      #[expect(
        clippy::cast_precision_loss,
        reason = "only spreads the start of an idle sway"
      )]
      let idle = (number as f64 * IDLE_APART) % IDLE_REACH;

      (Gait::starting(idle), true)
    });
    let (next, pose) = animate(gait, dt, speed, stance, cloth_wind);

    *gait = next;
    *posed = true;

    pose
  }

  /// Forgets every figure not posed since the last call, and starts the next frame.
  pub fn end_frame(&mut self) {
    self.gaits.retain(|_, (_, posed)| *posed);

    for (_, posed) in self.gaits.values_mut() {
      *posed = false;
    }
  }
}
