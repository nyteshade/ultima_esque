// @ts-check

// How the generator's features scale with the size of the map. A feature is either part
// of the map's layout, which grows with the map (continents, the long bends of a coast,
// mountain ranges, the wander of the climate's belts), or a feature of the ground at its
// real size, which keeps its size in tiles and of which a larger map holds more (the
// roughness of a shore, islets, the neck of a pass, a river's meanders). Every noise,
// length and count in `tools/worldgen` says which it is by the helper it goes through or,
// for a ground feature given in tiles, by its comment.

/**
 * The side of the map, in tiles, that the generator's proportions were first set on:
 * Meridian at 5.12 km. A layout feature given at this size keeps its share of a map of
 * any other; a ground feature keeps its size in tiles.
 */
export const REFERENCE_MAP_TILES = 512

/**
 * How many cycles a noise makes across the map for a feature of the layout: the same
 * number on any map, so the feature grows with it.
 *
 * @param {number} cycles - Cycles across the reference map.
 * @returns {number} Cycles across any map: the same, a whole number so the noise wraps.
 */
export function layoutCycles(cycles) {
  return Math.max(1, Math.round(cycles))
}

/**
 * How many cycles a noise makes across the map for a feature at its real size: as many
 * more as the map is wider, so each cycle keeps its length in tiles.
 *
 * @param {number} cycles - Cycles across the reference map.
 * @param {number} size - Side of the map, in tiles.
 * @returns {number} Cycles across this map, a whole number so the noise wraps.
 */
export function groundCycles(cycles, size) {
  return Math.max(1, Math.round(cycles * size / REFERENCE_MAP_TILES))
}

/**
 * A length of the layout: the share of the map it had on the reference map.
 *
 * @param {number} tiles - The length on the reference map, in tiles.
 * @param {number} size - Side of the map, in tiles.
 * @returns {number} The length on this map, in tiles.
 */
export function layoutLength(tiles, size) {
  return tiles * size / REFERENCE_MAP_TILES
}

/**
 * How many of a ground feature a map holds: as many more as it has more area.
 *
 * @param {number} count - How many the reference map holds.
 * @param {number} size - Side of the map, in tiles.
 * @returns {number} How many this map holds, rounded, and at least one.
 */
export function groundCount(count, size) {
  return Math.max(1, Math.round(count * (size / REFERENCE_MAP_TILES) ** 2))
}
