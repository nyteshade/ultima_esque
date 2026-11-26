//! Finished meshes waiting their turn to go to the GPU.

use std::collections::VecDeque;

/// What has been built and not yet uploaded, each under the key it was built for, the
/// earliest finished first.
///
/// When the camera crosses into a new row of chunks, every chunk of that row comes into view
/// at once and the builder's threads finish them within a frame or two of each other.
/// Uploaded all in the frame they arrive, as they were, fifteen chunks cost that frame
/// 2.3 ms of CPU against the usual 0.4 ms (ten megabytes copied twice and fifteen buffers
/// made), and it was among the long frames of the flight bench. Handed over a few a frame
/// they cost each frame a few tenths of a millisecond instead, and the ground they hold is
/// two kilometers off, beyond where the haze is complete, so nothing in the picture waits
/// for them.
#[derive(Debug, Clone)]
pub struct UploadQueue<K, T> {
  /// What is waiting, the earliest finished first.
  waiting: VecDeque<(K, T)>,
}

impl<K, T> Default for UploadQueue<K, T> {
  fn default() -> Self {
    Self {
      waiting: VecDeque::new(),
    }
  }
}

impl<K: PartialEq, T> UploadQueue<K, T> {
  /// The most that are uploaded in a frame that does not wait for its ground. One upload
  /// costs about 0.15 ms of CPU (2.3 ms for fifteen), so two keep a frame's share to 0.3 ms;
  /// and two a frame empty the queue faster than the fastest flight fills it: at 1000 m/s
  /// a row of at most 15 chunks, or two rows on a diagonal, comes into view every 320 m,
  /// which is 38 frames at 120 a second, in which 76 go up.
  pub const PER_FRAME: usize = 2;

  /// Adds something finished to the end of the queue, under `key`.
  pub fn push(&mut self, key: K, item: T) {
    self.waiting.push_back((key, item));
  }

  /// Whether something built for `key` is waiting.
  #[must_use]
  pub fn holds(&self, key: &K) -> bool {
    self.waiting.iter().any(|(held, _item)| held == key)
  }

  /// How many are waiting.
  #[must_use]
  pub fn waiting(&self) -> usize {
    self.waiting.len()
  }

  /// What to upload this frame, the earliest finished first: at most
  /// [`UploadQueue::PER_FRAME`], or everything when the frame waits for all its ground
  /// (`everything`).
  pub fn take(&mut self, everything: bool) -> Vec<(K, T)> {
    let count = if everything {
      self.waiting.len()
    } else {
      self.waiting.len().min(Self::PER_FRAME)
    };

    self.waiting.drain(..count).collect()
  }
}
