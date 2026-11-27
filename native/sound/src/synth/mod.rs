//! What Web Audio gave the browser for free, one piece to a file, each plain arithmetic on
//! samples with no audio device.
//!
//! - `oscillator.rs`: [`Oscillator`], a tone of a sine, triangle or sawtooth wave.
//! - `noise_loop.rs`: [`NoiseLoop`], the loop of white noise, made by the rules.
//! - `noise_reader.rs`: [`NoiseReader`] and [`Reach`], one place in it playing at a speed.
//! - `biquad_coefficients.rs`: [`BiquadCoefficients`], a filter by Web Audio's formulas;
//!   `biquad.rs`: [`Biquad`], one running over samples, with [`RETUNE_EVERY`].
//! - `timeline.rs`: [`Timeline`] and [`Approach`], a value given set values and ramps ahead
//!   of time; `eased.rs`: [`Eased`], one easing toward whatever it was last told.
//! - `stereo_pan.rs`: [`stereo_pan`], where a sound is put between the ears.
//! - `soft_clip.rs`: [`soft_clip`] and [`CLIP_KNEE`], the last step before the speakers.

mod biquad;
mod biquad_coefficients;
mod eased;
mod noise_loop;
mod noise_reader;
mod oscillator;
mod soft_clip;
mod stereo_pan;
mod timeline;

pub use biquad::{Biquad, RETUNE_EVERY};
pub use biquad_coefficients::BiquadCoefficients;
pub use eased::Eased;
pub use noise_loop::NoiseLoop;
pub use noise_reader::{NoiseReader, Reach};
pub use oscillator::Oscillator;
pub use soft_clip::{CLIP_KNEE, soft_clip};
pub use stereo_pan::stereo_pan;
pub use timeline::{Approach, MOST_POINTS, Timeline};
