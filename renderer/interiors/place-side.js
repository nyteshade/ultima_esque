// @ts-check

// The plain rule of how long a side of a place may be. Everything that is counted along
// a side (windows, beams, teeth of a parapet, flagstones, paving, plants) asks here
// first, so a side that is no length is refused once, in words, instead of being counted
// along without end. No imports, so this file loads under Node.
// `native/rules/src/interiors/place_side.rs` is the same rule in Rust.

/**
 * The longest side a place or a thing in it may have, in meters. The largest place
 * planned is the town, 130 m across, and nothing in a place is longer than its wall;
 * 1000 m is over seven times that, a hundred of Meridian's 10 m tiles, and no place one
 * walks into is that large. A side beyond it is a mistake in a plan, and what is counted
 * along a side is at most this over the count's spacing.
 */
export const LONGEST_SIDE = 1000

/**
 * Says how long a side of a place is, refusing what is not a length.
 *
 * @param {number} side - The side, in meters.
 * @param {string} what - What the side is, for the refusal: `a room's depth`.
 * @returns {number} The side as given. One of zero or less is a length nothing fits
 *   along, which the rule that counts decides.
 * @throws {RangeError} When the side is not a finite number or is over `LONGEST_SIDE`.
 */
export function placeSide(side, what) {
  if (!Number.isFinite(side) || side > LONGEST_SIDE) {
    throw new RangeError(
      `${what} is ${side} m: it must be a finite number of meters, no more than ${LONGEST_SIDE}`,
    )
  }

  return side
}
