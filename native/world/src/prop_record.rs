//! One prop in the world file. Mirrors `decodePropRecord` in `shared/prop-record.mjs`.
//!
//! `encodePropRecord` is not ported: the native program reads records and never writes
//! them.

use crate::world_error::WorldError;

/// Size of one prop record in the world file, in bytes: 2 + 2 + 2 + 1 + 1 + 1 + 1.
/// Same value as `PROP_RECORD_BYTES` in prop-record.mjs.
pub const PROP_RECORD_BYTES: usize = 10;

/// Byte offset of the model index (u16). Same value as `offset` in `decodePropRecord`.
const MODEL_OFFSET: usize = 0;

/// Byte offset of the position across the chunk (u16). Same value as `offset + 2`.
const LOCAL_X_OFFSET: usize = 2;

/// Byte offset of the position down the chunk (u16). Same value as `offset + 4`.
const LOCAL_Z_OFFSET: usize = 4;

/// Byte offset of the rotation (u8). Same value as `offset + 6`.
const ROTATION_OFFSET: usize = 6;

/// Byte offset of the scale (u8). Same value as `offset + 7`.
const SCALE_OFFSET: usize = 7;

/// Byte offset of the tint (u8). Same value as `offset + 8`. Offset 9 is reserved and
/// not read.
const TINT_OFFSET: usize = 8;

/// A 16-bit position is a fraction of this: 2^16. Same value as `/ 65536` in
/// prop-record.mjs.
const POSITION_STEPS: f64 = 65536.0;

/// The rotation byte is a fraction of a turn out of this: 2^8. Same value as `/ 256`.
const ROTATION_STEPS: f64 = 256.0;

/// The scale and tint bytes are fractions of the largest byte. Same value as `/ 255`.
const BYTE_MAX: f64 = 255.0;

/// Largest prop scale a record can hold. Same value as `MAX_SCALE` in prop-record.mjs.
pub const MAX_PROP_SCALE: f64 = 4.0;

/// Dimmest tint a record can hold. Same value as `TINT_MIN` in prop-record.mjs.
const TINT_MIN: f64 = 0.5;

/// Brightest tint a record can hold. Same value as `TINT_MAX` in prop-record.mjs.
const TINT_MAX: f64 = 1.5;

/// One decoded prop. The fractions are `f64` because JavaScript computes them as
/// doubles; a renderer narrows them when it builds instance data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropRecord {
  /// Index into the manifest's `models` list.
  pub model: u16,
  /// Position across its chunk, `[0, 1)`.
  pub local_x: f64,
  /// Position down its chunk, `[0, 1)`.
  pub local_z: f64,
  /// Rotation about the vertical axis as a turn, `[0, 1)`.
  pub rotation: f64,
  /// Uniform scale, 0 to 4.
  pub scale: f64,
  /// Brightness multiplier, 0.5 to 1.5.
  pub tint: f64,
}

impl PropRecord {
  /// Reads the record that starts at byte `offset` of the prop data.
  ///
  /// Layout, little-endian: model (u16), local x (u16), local z (u16), rotation (u8),
  /// scale (u8), tint (u8), reserved (u8).
  ///
  /// # Errors
  ///
  /// [`WorldError::PropRecordOutOfRange`] when fewer than [`PROP_RECORD_BYTES`] bytes
  /// follow `offset`. (JavaScript's `DataView` throws there.)
  pub fn decode(bytes: &[u8], offset: usize) -> Result<Self, WorldError> {
    let record = offset
      .checked_add(PROP_RECORD_BYTES)
      .and_then(|end| bytes.get(offset..end))
      .ok_or(WorldError::PropRecordOutOfRange {
        offset,
        available: bytes.len(),
      })?;
    let word = |at: usize| u16::from_le_bytes([record[at], record[at + 1]]);
    let byte = |at: usize| f64::from(record[at]);

    Ok(Self {
      model: word(MODEL_OFFSET),
      local_x: f64::from(word(LOCAL_X_OFFSET)) / POSITION_STEPS,
      local_z: f64::from(word(LOCAL_Z_OFFSET)) / POSITION_STEPS,
      rotation: byte(ROTATION_OFFSET) / ROTATION_STEPS,
      scale: byte(SCALE_OFFSET) / BYTE_MAX * MAX_PROP_SCALE,
      tint: TINT_MIN + byte(TINT_OFFSET) / BYTE_MAX * (TINT_MAX - TINT_MIN),
    })
  }
}
