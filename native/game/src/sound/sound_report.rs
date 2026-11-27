//! What a rendered sound held, for the measurements to be read against.

use models::BuildingKind;
use rules::audio::{SoundScene, THUNDER_ATTACK_SECONDS, Underfoot};
use sound::{Command, Measurement, loudness_track};

/// How long each step of the loudness track is, in seconds: fifty milliseconds, fine
/// enough to place the peak of a roll of thunder against its 0.05 s attack.
const TRACK_SECONDS: f64 = 0.05;

/// How long after a roll starts its peak is looked for, in seconds: past its attack and
/// the first of its fall, which halves it in about a third of a second.
const PEAK_WITHIN: f64 = 1.0;

/// How long after a footstep starts its sound is measured, in seconds: the longest step's
/// fall and tail (water's 0.3 s and 0.02 s) is past it, and a stone step's 0.07 s is well
/// inside it.
const STEP_MEASURED: f64 = 0.15;

/// What a rendered sound held: how many of each short sound started, on what ground the
/// footsteps fell, when each roll of thunder was due, and which rooms were heard from.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoundReport {
  /// Footsteps on each kind of ground, in the order of `Underfoot::ALL`.
  steps: [u32; 7],
  /// When each footstep started, in seconds of the sound, and on what ground.
  step_times: Vec<(f64, Underfoot)>,
  /// Bursts that were crackles of a fire (a burst heard with no step under way).
  crackles: u32,
  /// Tones of calls started.
  tones: u32,
  /// Each roll of thunder: when its strike was, in seconds of the sound, the delay before
  /// it is heard, and its level.
  rolls: Vec<(f64, f64, f64)>,
  /// The rooms heard from, by kind, in the order first heard.
  rooms: Vec<BuildingKind>,
}

impl SoundReport {
  /// Notes a roll of thunder started at `at` seconds into the sound.
  pub fn thunder(&mut self, at: f64, roll: &Command) {
    if let Command::Thunder { delay, plan } = roll {
      self.rolls.push((at, *delay, plan.level));
    }
  }

  /// Notes a command handed to the mixer `at` seconds into the sound, while `scene` was
  /// what there was to hear.
  pub fn heard(&mut self, command: &Command, scene: &SoundScene, at: f64) {
    match command {
      // A footstep's filter is its ground's; a crackle's is the fire's, much higher and
      // shorter: told apart by length, the crackle's 0.03 s against every step's 0.07 s
      // or more.
      Command::Burst(plan) if plan.seconds > CRACKLE_LONGEST => {
        if let Some(index) = Underfoot::ALL
          .iter()
          .position(|each| *each == scene.surface)
          && let Some(count) = self.steps.get_mut(index)
        {
          *count += 1;
          self.step_times.push((at, scene.surface));
        }
      }
      Command::Burst(_) => self.crackles += 1,
      Command::Tone { .. } => self.tones += 1,
      Command::Levels { .. } | Command::Thunder { .. } | Command::Master(_) => {}
    }
  }

  /// Notes the room heard from this frame, if any.
  pub fn room(&mut self, room: Option<BuildingKind>) {
    if let Some(kind) = room
      && !self.rooms.contains(&kind)
    {
      self.rooms.push(kind);
    }
  }

  /// Prints what was heard, and for each roll of thunder when the rules say it peaks
  /// against when the `frames` (at `sample_rate`) are loudest after it starts.
  pub fn print(&self, frames: &[[f32; 2]], sample_rate: f64) {
    let steps: Vec<String> = Underfoot::ALL
      .iter()
      .zip(self.steps)
      .filter(|(_, count)| *count > 0)
      .map(|(ground, count)| format!("{count} on {}", ground.name()))
      .collect();
    let rooms: Vec<&str> = self.rooms.iter().map(|kind| kind.name()).collect();

    println!(
      "heard: footsteps {}; {} crackles; {} tones of calls; {} rolls of thunder; rooms: {}",
      if steps.is_empty() {
        "none".to_owned()
      } else {
        steps.join(", ")
      },
      self.crackles,
      self.tones,
      self.rolls.len(),
      if rooms.is_empty() {
        "none (out of doors)".to_owned()
      } else {
        rooms.join(", ")
      }
    );

    for ground in Underfoot::ALL {
      let heard: Vec<[f32; 2]> = self
        .step_times
        .iter()
        .filter(|(_, under)| *under == ground)
        .flat_map(|(at, _)| {
          let first = whole_samples(at * sample_rate).min(frames.len());
          let last = whole_samples((at + STEP_MEASURED) * sample_rate).min(frames.len());

          frames[first..last].iter().copied()
        })
        .collect();

      if !heard.is_empty() {
        println!(
          "footsteps on {}, the {STEP_MEASURED} s after each: {}",
          ground.name(),
          Measurement::of(&heard, sample_rate).line()
        );
      }
    }

    let window = whole_samples(TRACK_SECONDS * sample_rate);
    let track = loudness_track(frames, window);

    for (at, delay, level) in &self.rolls {
      let start = at + delay;
      let first = whole_samples(start / TRACK_SECONDS);
      let last = whole_samples((start + PEAK_WITHIN) / TRACK_SECONDS);
      let loudest = track
        .iter()
        .enumerate()
        .skip(first)
        .take(last.saturating_sub(first))
        .max_by(|a, b| a.1.total_cmp(b.1));

      match loudest {
        Some((index, rms)) => println!(
          "thunder: struck at {at:.2} s, {delay:.2} s away, level {level:.3}: the rules' peak at \
           {:.2} s, measured loudest 50 ms at {:.2}-{:.2} s ({:.1} dBFS rms)",
          start + THUNDER_ATTACK_SECONDS,
          whole(index) * TRACK_SECONDS,
          whole(index + 1) * TRACK_SECONDS,
          Measurement::decibels(*rms)
        ),
        None => println!(
          "thunder: struck at {at:.2} s, {delay:.2} s away, level {level:.3}: due after the \
           sound ends"
        ),
      }
    }
  }
}

/// The longest a crackle lasts, in seconds: between the crackle's 0.03 s (`CRACKLE`) and
/// the shortest footstep's 0.07 s (stone, in `step_shape`).
const CRACKLE_LONGEST: f64 = 0.05;

/// A count from a number of samples or windows, rounded down, zero or more.
fn whole_samples(count: f64) -> usize {
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a count of samples or windows, zero or more, far below usize's range"
  )]
  let whole = count.max(0.0) as usize;

  whole
}

/// A count as a number, exactly.
fn whole(count: usize) -> f64 {
  #[expect(
    clippy::cast_precision_loss,
    reason = "a count of windows is exact in a double"
  )]
  let number = count as f64;

  number
}
