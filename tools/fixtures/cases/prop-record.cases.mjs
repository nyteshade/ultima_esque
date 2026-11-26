// @ts-check

import { decodePropRecord, PROP_RECORD_BYTES } from '../../../shared/prop-record.mjs'
import { seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn records. */
const SEED_RECORDS = 601

/** How many drawn records to add to the fixed ones. */
const DRAWN = 64

/** A byte holds 256 values, so the three one-byte fields can be tried with every one. */
const BYTE_VALUES = 256

/** 16-bit values at the ends, at the byte boundary and at the sign bit. */
const WORDS = [0, 1, 0xff, 0x100, 0x7fff, 0x8000, 0xfffe, 0xffff]

/**
 * @param {number} model - Model index, 16 bits.
 * @param {number} x - Local x, 16 bits.
 * @param {number} z - Local z, 16 bits.
 * @param {number} rotation - Rotation byte.
 * @param {number} scale - Scale byte.
 * @param {number} tint - Tint byte.
 * @param {number} reserved - The unused last byte.
 * @returns {number[]} The ten bytes of one record, little-endian.
 */
function record(model, x, z, rotation, scale, tint, reserved) {
  return [
    model & 0xff, model >> 8, x & 0xff, x >> 8, z & 0xff, z >> 8, rotation, scale, tint, reserved,
  ]
}

/**
 * Only `decodePropRecord` is covered: the native program reads records and never writes
 * them, so `encodePropRecord` has no native port.
 *
 * @type {import('../fixture-source.mjs').FixtureSource}
 */
export default {
  module: 'shared/prop-record.mjs',
  tracked: true,
  build() {
    const decode = (/** @type {number[]} */ bytes, /** @type {number} */ offset) =>
      decodePropRecord(new DataView(Uint8Array.from(bytes).buffer), offset)
    const everyByte = Array.from({ length: BYTE_VALUES }, (_, value) =>
      record(value, value << 8, 0xffff - value, value, (value * 7) % BYTE_VALUES, 255 - value, 0))
    const everyWord = WORDS.flatMap((word) => [
      record(word, 0, 0, 0, 0, 0, 0),
      record(0, word, 0, 0, 0, 0, 0),
      record(0, 0, word, 0, 0, 0, 0),
    ])
    const drawn = seeded(SEED_RECORDS, DRAWN, (random) =>
      Array.from({ length: PROP_RECORD_BYTES }, () => Math.floor(random() * BYTE_VALUES)))
    const two = [...record(1, 2, 3, 4, 5, 6, 0), ...record(513, 0x8000, 0x4000, 64, 128, 255, 9)]

    return {
      propRecordBytes: PROP_RECORD_BYTES,
      groups: {
        decodePropRecord: table(decode, [
          ...[...everyByte, ...everyWord, ...drawn].map((bytes) => [bytes, 0]),
          [record(0xffff, 0xffff, 0xffff, 255, 255, 255, 255), 0],
          [two, 0],
          [two, PROP_RECORD_BYTES],
        ]),
      },
    }
  },
}
