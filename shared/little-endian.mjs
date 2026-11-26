// @ts-check

/** Bytes in one float32. */
const FLOAT32_BYTES = 4

/**
 * Says which byte order this machine keeps numbers in. A typed array over a buffer reads
 * and writes in that order, whatever order a file was written in.
 *
 * @returns {boolean} True on a little-endian host, which nearly every machine is.
 */
export function hostIsLittleEndian() {
  return new Uint8Array(Uint16Array.of(1).buffer)[0] === 1
}

/**
 * Reads a file of float32 values stored little-endian, as the world file stores its
 * heights, on a host of either byte order.
 *
 * On a little-endian host the values are read in place, without copying. On a big-endian
 * one each is read byte by byte into a new array.
 *
 * @param {ArrayBuffer} buffer - The file's bytes. A whole number of float32 values.
 * @param {boolean} [littleEndianHost] - The host's byte order. Leave it out: it is here
 *   so a test can take the big-endian path on a little-endian machine, which gives the
 *   same answer, since that path reads the same on any host.
 * @returns {Float32Array} The values.
 */
export function float32FromLittleEndian(buffer, littleEndianHost = hostIsLittleEndian()) {
  if (littleEndianHost) {
    return new Float32Array(buffer)
  }

  const view = new DataView(buffer)
  const values = new Float32Array(buffer.byteLength / FLOAT32_BYTES)

  for (let index = 0; index < values.length; index++) {
    values[index] = view.getFloat32(index * FLOAT32_BYTES, true)
  }

  return values
}

/**
 * Lays float32 values out as bytes in little-endian order, as the world file stores its
 * heights, on a host of either byte order.
 *
 * @param {Float32Array} values - The values.
 * @param {boolean} [littleEndianHost] - The host's byte order. Leave it out, as for
 *   `float32FromLittleEndian`.
 * @returns {Uint8Array} The bytes: the values' own on a little-endian host, a copy on a
 *   big-endian one.
 */
export function float32ToLittleEndian(values, littleEndianHost = hostIsLittleEndian()) {
  if (littleEndianHost) {
    return new Uint8Array(values.buffer, values.byteOffset, values.byteLength)
  }

  const bytes = new Uint8Array(values.length * FLOAT32_BYTES)
  const view = new DataView(bytes.buffer)

  values.forEach((value, index) => view.setFloat32(index * FLOAT32_BYTES, value, true))

  return bytes
}
