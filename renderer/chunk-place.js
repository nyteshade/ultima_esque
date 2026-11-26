// @ts-check

// The plain rule of where a place on the map is inside the chunk that draws it. No
// imports, so this file loads under Node. `native/rules/src/chunk_place.rs` is the same
// rule in Rust.

/**
 * @typedef {object} ChunkPlace
 * @property {number} x - East of the chunk's corner, in meters.
 * @property {number} y - Height, in meters.
 * @property {number} z - South of the chunk's corner, in meters.
 */

/**
 * Says where a place on the map is, relative to the corner of a chunk.
 *
 * @param {{ chunkTiles: number, tileSizeMeters: number }} manifest - The world manifest.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @param {number} x - Across the map, in tiles.
 * @param {number} y - Down the map, in tiles.
 * @param {number} height - How high the place is, in tiles.
 * @returns {ChunkPlace} The place, in meters.
 */
export function chunkPlace(manifest, cx, cy, x, y, height) {
  const { chunkTiles, tileSizeMeters: ts } = manifest

  return { x: (x - cx * chunkTiles) * ts, y: height * ts, z: (y - cy * chunkTiles) * ts }
}

/**
 * Says where something standing on the ground is, relative to the corner of a chunk.
 *
 * @param {{ chunkTiles: number, tileSizeMeters: number }} manifest - The world manifest.
 * @param {{ heightAt: (tx: number, ty: number) => number }} sampler - World lookups.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @param {number} x - Across the map, in tiles.
 * @param {number} y - Down the map, in tiles.
 * @returns {ChunkPlace} Where its foot is, in meters.
 */
export function standingPlace(manifest, sampler, cx, cy, x, y) {
  return chunkPlace(manifest, cx, cy, x, y, sampler.heightAt(x, y))
}

/**
 * @param {{ chunkTiles: number }} manifest - The world manifest.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @param {number} x - Across the map, in tiles.
 * @param {number} y - Down the map, in tiles.
 * @returns {boolean} True if the place is inside that chunk.
 */
export function inChunk(manifest, cx, cy, x, y) {
  const { chunkTiles } = manifest

  return Math.floor(x / chunkTiles) === cx && Math.floor(y / chunkTiles) === cy
}
