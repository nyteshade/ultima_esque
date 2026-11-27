//! Writes sound as a WAV file: 16-bit samples, two channels.

use std::fs;
use std::path::Path;

use crate::sound_error::SoundError;

/// Channels in the file: left and right.
const CHANNELS: u16 = 2;

/// Bits in each sample.
const BITS_PER_SAMPLE: u16 = 16;

/// Bytes in one frame: a sample for each channel.
const BYTES_PER_FRAME: u16 = CHANNELS * BITS_PER_SAMPLE / 8;

/// The size of the `fmt ` chunk's body for plain PCM, in bytes.
const FORMAT_CHUNK_BYTES: u32 = 16;

/// The format code of plain integer PCM.
const PCM: u16 = 1;

/// The bytes before the samples: "RIFF", its size, "WAVE", the 8-byte head and 16-byte
/// body of the `fmt ` chunk and the 8-byte head of the `data` chunk.
const HEADER_BYTES: usize = 44;

/// What the RIFF size counts besides the samples: everything after its own 8 bytes.
const RIFF_OVERHEAD: u32 = 36;

/// A sample of full scale, 1, is written as this: the largest 16-bit number, so that -1
/// and 1 are equally far from 0 and neither wraps.
const FULL_SCALE: f64 = 32767.0;

/// Writes `frames` (left and right, each -1 to 1; anything beyond is held to full scale)
/// to `path` as a WAV file of `sample_rate` samples a second, 16 bits a sample, rounding
/// each to the nearest step.
///
/// # Errors
///
/// [`SoundError::TooLong`] when the samples would not fit in a WAV file's 32-bit sizes,
/// and [`SoundError::Write`] when the file cannot be written.
pub fn write_wav(path: &Path, sample_rate: u32, frames: &[[f32; 2]]) -> Result<(), SoundError> {
  let frame_bytes = usize::from(BYTES_PER_FRAME);
  let most = usize::try_from(u32::MAX - RIFF_OVERHEAD).unwrap_or(usize::MAX) / frame_bytes;
  let too_long = || SoundError::TooLong {
    frames: frames.len(),
    most,
  };
  let data_bytes = frames
    .len()
    .checked_mul(frame_bytes)
    .and_then(|bytes| u32::try_from(bytes).ok())
    .ok_or_else(too_long)?;
  let riff_bytes = data_bytes.checked_add(RIFF_OVERHEAD).ok_or_else(too_long)?;
  let mut bytes = Vec::with_capacity(HEADER_BYTES + frames.len() * frame_bytes);

  bytes.extend_from_slice(b"RIFF");
  bytes.extend_from_slice(&riff_bytes.to_le_bytes());
  bytes.extend_from_slice(b"WAVE");
  bytes.extend_from_slice(b"fmt ");
  bytes.extend_from_slice(&FORMAT_CHUNK_BYTES.to_le_bytes());
  bytes.extend_from_slice(&PCM.to_le_bytes());
  bytes.extend_from_slice(&CHANNELS.to_le_bytes());
  bytes.extend_from_slice(&sample_rate.to_le_bytes());
  bytes.extend_from_slice(
    &sample_rate
      .saturating_mul(u32::from(BYTES_PER_FRAME))
      .to_le_bytes(),
  );
  bytes.extend_from_slice(&BYTES_PER_FRAME.to_le_bytes());
  bytes.extend_from_slice(&BITS_PER_SAMPLE.to_le_bytes());
  bytes.extend_from_slice(b"data");
  bytes.extend_from_slice(&data_bytes.to_le_bytes());

  for sample in frames.iter().flatten() {
    bytes.extend_from_slice(&sixteen_bits(*sample).to_le_bytes());
  }

  fs::write(path, bytes).map_err(|source| SoundError::Write {
    path: path.to_owned(),
    source,
  })
}

/// A sample, -1 to 1, as the nearest 16-bit step; beyond full scale it is held there, and
/// one that is not a number is silence.
#[must_use]
pub fn sixteen_bits(sample: f32) -> i16 {
  let held = if sample.is_nan() {
    0.0
  } else {
    f64::from(sample).clamp(-1.0, 1.0)
  };

  // Within -32767 to 32767 after the clamp, so the cast cannot saturate.
  #[expect(
    clippy::cast_possible_truncation,
    reason = "a whole number within the 16-bit range after the clamp"
  )]
  let step = (held * FULL_SCALE).round() as i16;

  step
}
