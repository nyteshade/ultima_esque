//! How far off each level of detail is kept, steered by how long frames take.

use crate::frame_budget::FrameBudget;

/// Keeps the picture as detailed as the machine can draw at a steady rate: it moves the
/// distance each level of detail is kept to (`render::ThingLevels::new`'s `detail`) down
/// when a frame's work nears the time the display gives it, and back up when there is room.
///
/// Every thing changes level by dissolving over a third of a second, so a slow drift of
/// the distances is not seen as it happens; what is seen is that the rate holds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DetailGovernor {
  /// The detail now.
  detail: f64,
  /// The most it may rise to.
  most: f64,
}

impl DetailGovernor {
  /// A frame's work may fill this share of the time the display gives it before detail is
  /// given up: a fifth is kept back, the "room to spare" a steady rate needs for the
  /// frames in which chunks stream in or the system takes the GPU for a moment.
  pub const FULL_FROM: f64 = 0.8;

  /// Detail is added while a frame's work fills less than this share of its time. Well
  /// under [`DetailGovernor::FULL_FROM`], so that the detail settles between the two
  /// instead of hunting up and down across one line.
  pub const ROOM_UNDER: f64 = 0.65;

  /// The least the detail falls to: every level at half the distance it was built for.
  /// At a quarter, where it once could fall, a tree's far stand-in was drawn from 30 m
  /// off and its leaves came in a tile nearer, which a player sees as the trees changing
  /// under them; and it bought little: in a forest at 2048 by 2304, a frame's GPU work was
  /// 11.9 ms at a half and 9.3 ms at a quarter, against 15.5 ms at the full distance. A
  /// machine that cannot hold its rate here is better served by a smaller picture.
  pub const LEAST: f64 = 0.5;

  /// The most the detail rises to: every level out to four times the distance it was built
  /// for. The models leave out what is under two pixels at a level's own distance
  /// (`SMALLEST_SEEN_PIXELS` in `models`), so at four times the distance what the next
  /// level leaves out is under half a pixel, less than one of the picture's four samples:
  /// past this more detail cannot be seen.
  pub const MOST: f64 = 4.0;

  /// How fast the detail falls when a frame is over, as the share of itself it loses in a
  /// second for each whole budget the work is over by. A frame twice its time loses detail
  /// at 60% a second: within a second and a half the triangles are halved, while a frame
  /// a tenth over drifts down at 6% a second.
  pub const FALL_PER_SECOND: f64 = 0.6;

  /// How fast the detail rises when there is room, as the share of itself it gains in a
  /// second: a tenth, slow enough that the rise itself never causes the next overrun
  /// before it has been measured (GPU times arrive a few frames late).
  pub const RISE_PER_SECOND: f64 = 0.1;

  /// A governor that starts at `detail` and never rises above `most`, both brought within
  /// [`DetailGovernor::LEAST`] and [`DetailGovernor::MOST`].
  #[must_use]
  pub fn new(detail: f64, most: f64) -> Self {
    let within = |value: f64| {
      if value.is_finite() {
        value.clamp(Self::LEAST, Self::MOST)
      } else {
        1.0
      }
    };
    let most = within(most);

    Self {
      detail: within(detail).min(most),
      most,
    }
  }

  /// The detail to draw the next frame with.
  #[must_use]
  pub fn detail(&self) -> f64 {
    self.detail
  }

  /// Takes in one frame: its work took `work_milliseconds` (the CPU's and the GPU's, with
  /// no waiting for the display in it) against `budget`, and `seconds` have passed since
  /// the frame before. Returns the detail for the next frame.
  pub fn frame(&mut self, work_milliseconds: f64, budget: &FrameBudget, seconds: f64) -> f64 {
    let load = work_milliseconds / budget.milliseconds();

    if !load.is_finite() || !seconds.is_finite() || seconds <= 0.0 {
      return self.detail;
    }

    if load > Self::FULL_FROM {
      let over = (load - Self::FULL_FROM) / Self::FULL_FROM;

      self.detail *= (1.0 - Self::FALL_PER_SECOND * over * seconds).max(0.0);
    } else if load < Self::ROOM_UNDER {
      self.detail *= 1.0 + Self::RISE_PER_SECOND * seconds;
    }

    self.detail = self.detail.clamp(Self::LEAST, self.most);

    self.detail
  }
}
