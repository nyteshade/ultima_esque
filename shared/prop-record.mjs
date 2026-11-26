// @ts-check

/** Size of one prop record in the world file, in bytes. */
export const PROP_RECORD_BYTES = 10

/** Largest prop scale a record can hold. */
export const MAX_SCALE = 4

/** Tint brightness range a record can hold. */
const TINT_MIN = 0.5
const TINT_MAX = 1.5

/**
 * @typedef {object} PropRecord
 * @property {number} model - Index into the manifest's `models` list.
 * @property {number} localX - Position across its chunk, `[0, 1)`.
 * @property {number} localZ - Position down its chunk, `[0, 1)`.
 * @property {number} rotation - Rotation about the vertical axis as a turn, `[0, 1)`.
 * @property {number} scale - Uniform scale, up to 4.
 * @property {number} tint - Brightness multiplier, 0.5 to 1.5.
 */

/**
 * Appends one prop record to a byte list.
 *
 * Layout, little-endian: model (Uint16), local x (Uint16), local z (Uint16),
 * rotation (Uint8), scale (Uint8), tint (Uint8), reserved (Uint8).
 *
 * @param {number[]} bytes - Byte list to append to.
 * @param {PropRecord} record - The prop to encode.
 */
export function encodePropRecord(bytes, record) {
  const x = Math.min(65535, Math.floor(record.localX * 65536))
  const z = Math.min(65535, Math.floor(record.localZ * 65536))
  const tint = (record.tint - TINT_MIN) / (TINT_MAX - TINT_MIN)

  bytes.push(
    record.model & 0xff,
    (record.model >> 8) & 0xff,
    x & 0xff,
    x >> 8,
    z & 0xff,
    z >> 8,
    Math.floor(record.rotation * 256) & 0xff,
    Math.min(255, Math.max(0, Math.round(record.scale / MAX_SCALE * 255))),
    Math.min(255, Math.max(0, Math.round(tint * 255))),
    0,
  )
}

/**
 * Reads one prop record.
 *
 * @param {DataView} view - View over the prop data.
 * @param {number} offset - Byte offset of the record.
 * @returns {PropRecord} The decoded prop.
 */
export function decodePropRecord(view, offset) {
  return {
    model: view.getUint16(offset, true),
    localX: view.getUint16(offset + 2, true) / 65536,
    localZ: view.getUint16(offset + 4, true) / 65536,
    rotation: view.getUint8(offset + 6) / 256,
    scale: view.getUint8(offset + 7) / 255 * MAX_SCALE,
    tint: TINT_MIN + view.getUint8(offset + 8) / 255 * (TINT_MAX - TINT_MIN),
  }
}
