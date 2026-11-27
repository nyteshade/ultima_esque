//! Measuring sound by meter: how loud, and how loud in each band of frequency.
//!
//! - `measurement.rs`: [`Measurement`], peak, RMS and band levels of a stretch of sound,
//!   with [`BAND_TOPS`] and [`BAND_NAMES`]; [`loudness_track`], the level window by window.
//! - `spectrum.rs`: [`power_spectrum`] and [`SPECTRUM_SAMPLES`], the power at each
//!   frequency by a fast Fourier transform.

mod measurement;
mod spectrum;

pub use measurement::{BAND_NAMES, BAND_TOPS, Measurement, loudness_track};
pub use spectrum::{SPECTRUM_SAMPLES, power_spectrum};
