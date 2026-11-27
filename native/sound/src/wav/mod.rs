//! Sound written to a file.
//!
//! - `write_wav.rs`: [`write_wav`], a 16-bit stereo WAV file, and [`sixteen_bits`], one
//!   sample as it is written.

mod write_wav;

pub use write_wav::{sixteen_bits, write_wav};
