// @ts-check

/**
 * The world wraps: a whole map further on is the same place. Anything laid over it as a
 * repeating pattern (the floes of the sea ice, the swell, the wave pattern, the lapping
 * of the shore) must therefore repeat a whole number of times across the map, or the
 * pattern at a place would depend on how many times the map had been gone round to reach
 * it. These two functions give the nearest size that does.
 *
 * `native/rules/src/map_repeat.rs` is the same rule in Rust.
 */

/** A whole turn, in radians. */
const TURN = Math.PI * 2

/**
 * The size nearest `span` that fits the map a whole number of times.
 *
 * @param {number} span - The size wanted for one repeat of a pattern, in meters. Above
 *   zero.
 * @param {number} mapMeters - How far the map runs before it wraps, in meters. Above zero.
 * @returns {number} The size of one repeat, in meters: the map over a whole number, at
 *   least one, so a pattern wanted larger than the map repeats once across it.
 */
export function repeatFitting(span, mapMeters) {
  return mapMeters / Math.max(1, Math.round(mapMeters / span))
}

/**
 * The wave number nearest `perMeter` whose wave fits the map a whole number of times.
 *
 * @param {number} perMeter - The wave number wanted, in radians per meter. Above zero.
 * @param {number} mapMeters - How far the map runs before it wraps, in meters. Above zero.
 * @returns {number} The wave number, in radians per meter: a whole number of turns, at
 *   least one, over the map.
 */
export function waveNumberFitting(perMeter, mapMeters) {
  return Math.max(1, Math.round(perMeter * mapMeters / TURN)) * TURN / mapMeters
}
