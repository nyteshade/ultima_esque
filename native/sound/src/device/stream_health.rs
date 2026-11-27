//! What the audio thread says about how it is keeping up, without a lock.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use cpal::ErrorKind;

/// Nanoseconds in a second.
const NANOSECONDS_PER_SECOND: f64 = 1e9;

/// Milliseconds in a second, for the slowest buffer in the report.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// A share as a percentage.
const PERCENT: f64 = 100.0;

/// What the stream's two callbacks have seen, kept in atomics so that the audio thread
/// can record it without a lock or an allocation and the game can read it at any time.
#[derive(Debug, Default)]
pub struct StreamHealth {
  /// Buffers filled.
  callbacks: AtomicU64,
  /// Frames filled.
  frames: AtomicU64,
  /// Time spent filling them, in nanoseconds.
  busy: AtomicU64,
  /// The longest one buffer took, in nanoseconds.
  worst: AtomicU64,
  /// The longest buffer asked for, in frames.
  largest: AtomicU64,
  /// Buffers that took longer to fill than they last when played: each a likely gap.
  late: AtomicU64,
  /// Underruns and overruns the system reported.
  xruns: AtomicU64,
  /// Times the system moved the stream to another device by itself.
  rerouted: AtomicU64,
  /// Other errors the system reported.
  other_errors: AtomicU64,
  /// Set once the device is gone or the stream can no longer play.
  lost: AtomicBool,
}

/// A reading of a [`StreamHealth`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HealthReport {
  /// Buffers filled.
  pub callbacks: u64,
  /// Frames filled.
  pub frames: u64,
  /// Time spent filling them, in seconds.
  pub busy_seconds: f64,
  /// The longest one buffer took, in seconds.
  pub worst_seconds: f64,
  /// The longest buffer asked for, in frames.
  pub largest_buffer: u64,
  /// Buffers that took longer to fill than they last when played.
  pub late: u64,
  /// Underruns and overruns the system reported.
  pub xruns: u64,
  /// Times the system moved the stream to another device by itself.
  pub rerouted: u64,
  /// Other errors the system reported.
  pub other_errors: u64,
  /// Whether the device is gone or the stream can no longer play.
  pub lost: bool,
}

impl StreamHealth {
  /// Notes one buffer of `frames` filled in `took`, on a device of `sample_rate` samples a
  /// second. Called on the audio thread: atomics only.
  pub fn filled(&self, frames: usize, took: Duration, sample_rate: f64) {
    let frames = u64::try_from(frames).unwrap_or(u64::MAX);
    let nanoseconds = u64::try_from(took.as_nanos()).unwrap_or(u64::MAX);
    // How long the buffer lasts when it is played.
    #[expect(
      clippy::cast_precision_loss,
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      reason = "a buffer of a few thousand frames lasts a few million nanoseconds"
    )]
    let lasts = (frames as f64 / sample_rate * NANOSECONDS_PER_SECOND) as u64;

    self.callbacks.fetch_add(1, Ordering::Relaxed);
    self.frames.fetch_add(frames, Ordering::Relaxed);
    self.busy.fetch_add(nanoseconds, Ordering::Relaxed);
    self.worst.fetch_max(nanoseconds, Ordering::Relaxed);
    self.largest.fetch_max(frames, Ordering::Relaxed);

    if nanoseconds > lasts {
      self.late.fetch_add(1, Ordering::Relaxed);
    }
  }

  /// Notes an error the system reported for the stream, of `kind`.
  pub fn error(&self, kind: ErrorKind) {
    match kind {
      ErrorKind::Xrun => self.xruns.fetch_add(1, Ordering::Relaxed),
      ErrorKind::DeviceChanged => self.rerouted.fetch_add(1, Ordering::Relaxed),
      ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated => {
        self.lost.store(true, Ordering::Relaxed);
        self.other_errors.fetch_add(1, Ordering::Relaxed)
      }
      _ => self.other_errors.fetch_add(1, Ordering::Relaxed),
    };
  }

  /// Marks the stream as no longer able to play.
  pub fn lose(&self) {
    self.lost.store(true, Ordering::Relaxed);
  }

  /// What has been seen so far.
  #[must_use]
  pub fn report(&self) -> HealthReport {
    let seconds = |nanoseconds: u64| {
      #[expect(
        clippy::cast_precision_loss,
        reason = "a time in nanoseconds, read to a few significant figures"
      )]
      let nanoseconds = nanoseconds as f64;

      nanoseconds / NANOSECONDS_PER_SECOND
    };

    HealthReport {
      callbacks: self.callbacks.load(Ordering::Relaxed),
      frames: self.frames.load(Ordering::Relaxed),
      busy_seconds: seconds(self.busy.load(Ordering::Relaxed)),
      worst_seconds: seconds(self.worst.load(Ordering::Relaxed)),
      largest_buffer: self.largest.load(Ordering::Relaxed),
      late: self.late.load(Ordering::Relaxed),
      xruns: self.xruns.load(Ordering::Relaxed),
      rerouted: self.rerouted.load(Ordering::Relaxed),
      other_errors: self.other_errors.load(Ordering::Relaxed),
      lost: self.lost.load(Ordering::Relaxed),
    }
  }
}

impl HealthReport {
  /// The report as one line, given the device's `sample_rate`: buffers and frames filled,
  /// the share of the time played that was spent filling them, the slowest buffer, and
  /// every trouble seen.
  #[must_use]
  pub fn line(&self, sample_rate: f64) -> String {
    #[expect(
      clippy::cast_precision_loss,
      reason = "a count of frames, read to a few significant figures"
    )]
    let played = self.frames as f64 / sample_rate;
    let share = if played > 0.0 {
      self.busy_seconds / played * PERCENT
    } else {
      0.0
    };

    format!(
      "{} buffers, {:.1} s of sound, {share:.2}% of it spent mixing, slowest buffer {:.3} ms \
       (largest {} frames); {} late, {} underruns or overruns, {} reroutes, {} other errors{}",
      self.callbacks,
      played,
      self.worst_seconds * MILLISECONDS_PER_SECOND,
      self.largest_buffer,
      self.late,
      self.xruns,
      self.rerouted,
      self.other_errors,
      if self.lost {
        "; the device was lost"
      } else {
        ""
      }
    )
  }
}
