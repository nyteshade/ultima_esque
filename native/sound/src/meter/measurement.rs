//! How loud a stretch of sound is, overall and in bands of frequency.

use super::spectrum::{SPECTRUM_SAMPLES, power_spectrum};

/// The bands of frequency the sound's power is split into, as their upper edges in
/// hertz; the last runs to half the sample rate. Chosen to part the soundscape's layers:
/// below 200 Hz the rumble of thunder and of being under water, to 1 kHz the rush of wind
/// and surf, to 4 kHz footsteps, gusts and birds, above it the hiss of rain and crickets.
pub const BAND_TOPS: [f64; 3] = [200.0, 1000.0, 4000.0];

/// The names of the bands, lowest first: one more than [`BAND_TOPS`].
pub const BAND_NAMES: [&str; 4] = ["<200 Hz", "200-1k", "1k-4k", ">4k"];

/// Decibels for a ratio of amplitudes: twenty times its common logarithm.
const DECIBELS_PER_DECADE: f64 = 20.0;

/// How loud a stretch of stereo sound is: its peak, its root-mean-square level, and how
/// that level is shared among [`BAND_NAMES`]. Levels are in decibels relative to full
/// scale (dBFS) as plain `20 log10` of the amplitude, so a square wave of full scale is
/// 0 dB and a sine wave of full scale -3 dB; silence is negative infinity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measurement {
  /// The largest sample, of either channel, as a share of full scale.
  pub peak: f64,
  /// The root-mean-square level of both channels together, as a share of full scale.
  pub rms: f64,
  /// The root-mean-square level in each band, as a share of full scale: their powers add
  /// up to the whole's.
  pub bands: [f64; 4],
}

impl Measurement {
  /// Measures `frames` (left and right) of a device that plays `sample_rate` samples a
  /// second. The bands are taken from each channel's spectrum over every whole
  /// [`SPECTRUM_SAMPLES`] of the frames; with fewer frames than that they are all 0.
  #[must_use]
  pub fn of(frames: &[[f32; 2]], sample_rate: f64) -> Self {
    let mut peak: f64 = 0.0;
    let mut power = 0.0;

    for sample in frames.iter().flatten() {
      let sample = f64::from(*sample);

      peak = peak.max(sample.abs());
      power += sample * sample;
    }

    let count = whole(frames.len() * 2);
    let rms = if count > 0.0 {
      (power / count).sqrt()
    } else {
      0.0
    };
    let mut band_power = [0.0; 4];

    for channel in 0..2 {
      let samples: Vec<f64> = frames
        .iter()
        .map(|frame| f64::from(frame[channel]))
        .collect();
      let spectrum = power_spectrum(&samples);

      for (bin, power) in spectrum.iter().enumerate() {
        let hertz = whole(bin) * sample_rate / whole(SPECTRUM_SAMPLES);
        let band = BAND_TOPS.iter().filter(|top| hertz >= **top).count();

        if let Some(share) = band_power.get_mut(band) {
          *share += power;
        }
      }
    }

    let total: f64 = band_power.iter().sum();
    let bands = band_power.map(|share| {
      if total > 0.0 {
        rms * (share / total).sqrt()
      } else {
        0.0
      }
    });

    Self { peak, rms, bands }
  }

  /// A level, as a share of full scale, in decibels relative to it.
  #[must_use]
  pub fn decibels(level: f64) -> f64 {
    DECIBELS_PER_DECADE * level.log10()
  }

  /// The measurement as one line: peak and RMS in dBFS, then each band's RMS.
  #[must_use]
  pub fn line(&self) -> String {
    let bands: Vec<String> = BAND_NAMES
      .iter()
      .zip(self.bands)
      .map(|(name, level)| format!("{name} {:.1}", Self::decibels(level)))
      .collect();

    format!(
      "peak {:.1} dBFS, rms {:.1} dBFS; bands (dBFS rms): {}",
      Self::decibels(self.peak),
      Self::decibels(self.rms),
      bands.join(", ")
    )
  }
}

/// The root-mean-square level of `frames` (both channels) over each stretch of `window`
/// frames, in order: how the loudness moves through a sound.
#[must_use]
pub fn loudness_track(frames: &[[f32; 2]], window: usize) -> Vec<f64> {
  frames
    .chunks(window.max(1))
    .map(|stretch| {
      let power: f64 = stretch
        .iter()
        .flatten()
        .map(|sample| f64::from(*sample) * f64::from(*sample))
        .sum();

      (power / whole(stretch.len() * 2)).sqrt()
    })
    .collect()
}

/// A count as a number, exactly: every count here is far below 2^53.
fn whole(count: usize) -> f64 {
  #[expect(
    clippy::cast_precision_loss,
    reason = "counts of samples and bins are exact in a double"
  )]
  let number = count as f64;

  number
}
