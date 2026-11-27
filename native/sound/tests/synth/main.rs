//! The sound crate's tests, with no audio device: each piece of the synthesiser measured
//! against what it is meant to be, and the mixer held to its promises.

// Each `mod` carries `#[cfg(test)]` (always true in a test crate) so that the
// allow-*-in-tests settings in clippy.toml reach the helpers inside.
#[cfg(test)]
mod biquad;
#[cfg(test)]
mod measure;
#[cfg(test)]
mod meter;
#[cfg(test)]
mod mixer;
#[cfg(test)]
mod oscillator;
#[cfg(test)]
mod soft_clip;
#[cfg(test)]
mod soundscape;
#[cfg(test)]
mod timeline;
#[cfg(test)]
mod voice_pool;
#[cfg(test)]
mod wav;
