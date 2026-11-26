// @ts-check

import { crc32, deflateSync } from 'node:zlib'

/**
 * @param {string} type - Four-letter chunk type.
 * @param {Buffer} data - Chunk payload.
 * @returns {Buffer} A complete PNG chunk.
 */
function chunk(type, data) {
  const body = Buffer.concat([Buffer.from(type, 'ascii'), data])
  const out = Buffer.alloc(body.length + 8)

  out.writeUInt32BE(data.length, 0)
  body.copy(out, 4)
  out.writeUInt32BE(crc32(body), body.length + 4)

  return out
}

/**
 * Encodes 8-bit RGB pixels as a PNG.
 *
 * @param {Uint8Array} rgb - Row-major pixels, 3 bytes each.
 * @param {number} width - Image width, in pixels.
 * @param {number} height - Image height, in pixels.
 * @returns {Buffer} The PNG file contents.
 */
export function encodePng(rgb, width, height) {
  const header = Buffer.alloc(13)
  const rows = Buffer.alloc(height * (width * 3 + 1))

  header.writeUInt32BE(width, 0)
  header.writeUInt32BE(height, 4)
  header.set([8, 2, 0, 0, 0], 8)

  for (let y = 0; y < height; y++) {
    rows.set(rgb.subarray(y * width * 3, (y + 1) * width * 3), y * (width * 3 + 1) + 1)
  }

  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(rows)),
    chunk('IEND', Buffer.alloc(0)),
  ])
}
