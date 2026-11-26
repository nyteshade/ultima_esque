// @ts-check

/**
 * How fixture files spell the JavaScript values that JSON cannot hold. Every other number
 * is written as a plain JSON number: `JSON.stringify` prints the shortest digits that read
 * back as the same double, so a reader that parses decimals with correct rounding gets
 * the identical 64 bits.
 */
export const NUMBER_ENCODING =
  'JSON numbers are exact doubles (shortest digits that read back the same). ' +
  'The strings "NaN", "Infinity", "-Infinity" and "-0" stand for those numbers, ' +
  'and "undefined" for a missing answer.'

/**
 * What a string from JavaScript starts with in a fixture, so it cannot be taken for one
 * of the spellings above.
 */
export const TEXT_PREFIX = 'str:'

/** How fixture files spell the values that are not numbers. */
export const TEXT_ENCODING =
  `A JavaScript string is written after "${TEXT_PREFIX}", which is not part of it. ` +
  'true, false and null are themselves.'

/**
 * Turns an answer or an input into something JSON can hold without losing a bit.
 *
 * @param {unknown} value - A number, a string, a boolean, `null`, `undefined`, an array,
 *   a typed array or a plain object of those.
 * @returns {unknown} The same shape, with the unprintable numbers spelled as strings and
 *   every string marked as one.
 */
export function encodeValue(value) {
  if (typeof value === 'number') {
    return encodeNumber(value)
  }

  if (typeof value === 'string') {
    return TEXT_PREFIX + value
  }

  if (typeof value === 'boolean' || value === null) {
    return value
  }

  if (value === undefined) {
    return 'undefined'
  }

  if (Array.isArray(value)) {
    return value.map(encodeValue)
  }

  if (ArrayBuffer.isView(value)) {
    const numbers = /** @type {ArrayLike<number>} */ (/** @type {unknown} */ (value))

    return Array.from(numbers, encodeNumber)
  }

  if (typeof value === 'object' && value !== null) {
    return Object.fromEntries(
      Object.entries(value).map(([key, inner]) => [key, encodeValue(inner)]),
    )
  }

  throw new Error(`a fixture cannot hold ${typeof value}: ${String(value)}`)
}

/**
 * @param {number} value - Any JavaScript number.
 * @returns {number | string} The number, or its spelling where JSON has none.
 */
function encodeNumber(value) {
  if (Number.isNaN(value)) {
    return 'NaN'
  }

  if (!Number.isFinite(value)) {
    return value > 0 ? 'Infinity' : '-Infinity'
  }

  return Object.is(value, -0) ? '-0' : value
}
