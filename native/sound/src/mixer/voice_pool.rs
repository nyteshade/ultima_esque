//! The fixed number of short sounds that can play at once.

use super::voice::Voice;
use crate::synth::NoiseLoop;

/// How many short sounds can play at once. The most the soundscape's rules ever start
/// together is about two dozen: up to three footsteps (6.4 a second at the fastest, each
/// up to 0.32 s), two crackles (one each 0.03 s or more, each 0.05 s), four rolls of
/// thunder (one each 3 s or more, each up to 10.3 s of slowed noise), and at the height
/// of the dawn chorus some fourteen whistles (a call each 0.25 s, five whistles of up to
/// 0.7 s); after dark the frogs' and crickets' pulses are fewer. Twice that leaves room
/// for a long frame's sounds arriving together.
pub const POOL_SIZE: usize = 48;

/// The short sounds playing, in a fixed number of places made before the sound starts, so
/// that starting one never allocates on the audio thread.
///
/// When every place is taken, a new sound takes the place of the one that is quietest at
/// that moment (one that has not started yet counts as loud as it will get), and of those
/// equally quiet, the one started first: what is lost is what is least heard.
#[derive(Debug, Clone, PartialEq)]
pub struct VoicePool {
  /// Each place: the sound in it and the order it was started in, or nothing.
  places: [Option<(Voice, u64)>; POOL_SIZE],
  /// The order number the next sound is given.
  next_order: u64,
  /// How many sounds have been dropped to make room.
  dropped: u64,
}

impl Default for VoicePool {
  fn default() -> Self {
    Self {
      places: [None; POOL_SIZE],
      next_order: 0,
      dropped: 0,
    }
  }
}

impl VoicePool {
  /// Starts `voice`, at `now` seconds of the mixer's clock, in a free place or in the
  /// place of the quietest sound playing. Gives whether a sound was dropped for it.
  pub fn start(&mut self, voice: Voice, now: f64) -> bool {
    let order = self.next_order;

    self.next_order += 1;

    if let Some(free) = self.places.iter_mut().find(|place| place.is_none()) {
      *free = Some((voice, order));

      return false;
    }

    let quietest = self
      .places
      .iter_mut()
      .flatten()
      .min_by(|(a, a_order), (b, b_order)| {
        a.loudness(now)
          .total_cmp(&b.loudness(now))
          .then(a_order.cmp(b_order))
      });

    if let Some(place) = quietest {
      *place = (voice, order);
      self.dropped += 1;
    }

    true
  }

  /// How many sounds are playing or waiting to start.
  #[must_use]
  pub fn playing(&self) -> usize {
    self.places.iter().flatten().count()
  }

  /// How many sounds have been dropped to make room since the pool was made.
  #[must_use]
  pub fn dropped(&self) -> u64 {
    self.dropped
  }

  /// The order numbers of the sounds in the pool, in the order of their places: for the
  /// tests of which sound a full pool drops.
  #[must_use]
  pub fn orders(&self) -> Vec<u64> {
    self
      .places
      .iter()
      .flatten()
      .map(|(_, order)| *order)
      .collect()
  }

  /// The sum of every sound's sample at `now` for each ear, letting go of those that
  /// have played out.
  pub fn next(&mut self, noise: &NoiseLoop, now: f64) -> [f64; 2] {
    let mut sum = [0.0, 0.0];

    for place in &mut self.places {
      if let Some((voice, _)) = place {
        if voice.finished(noise, now) {
          *place = None;

          continue;
        }

        let [left, right] = voice.next(noise, now);

        sum[0] += left;
        sum[1] += right;
      }
    }

    sum
  }
}
