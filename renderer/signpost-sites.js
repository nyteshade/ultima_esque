// @ts-check

// The plain rule of where signposts stand: one at each place where three or more roads
// meet, with an arm for each way on. `chunk-signposts.js` draws them. No imports, so
// this file loads under Node and the rule can be tested there.
// `native/rules/src/signpost_sites.rs` is the same rule in Rust.

/** The four ways a road can leave a tile: east, west, south, north. */
const CROSSINGS = [[1, 0], [-1, 0], [0, 1], [0, -1]]

/**
 * The neighbours whose own post would stand too near: west, north and the two to the
 * north-west and north-east. Of two junction tiles side by side, only the first gets the
 * post.
 */
const EARLIER = [[-1, 0], [0, -1], [-1, -1], [1, -1]]

/** The fewest ways on that make a meeting of roads worth a post. */
export const WAYS_FOR_A_POST = 3

/** How far into its tile a post stands on both axes, in tiles: off the road's middle. */
export const POST_INTO_TILE = 0.82

/**
 * @typedef {object} SignpostSite
 * @property {number} x - East of the chunk's corner, in meters.
 * @property {number} y - Height of its foot, in meters.
 * @property {number} z - South of the chunk's corner, in meters.
 * @property {number[]} ways - The heading of each way on, in radians from south turning
 *   toward east, in the order east, west, south, north. One arm points along each.
 */

/**
 * Finds the signposts that stand inside one chunk, row by row and tile by tile.
 *
 * A way on counts only if the road keeps going that way, which rules out the corner
 * tiles of a road that merely bends.
 *
 * @param {{ chunkTiles: number, tileSizeMeters: number, terrains: { id: string }[] }}
 *   manifest - The world manifest.
 * @param {{ heightAt: (tx: number, ty: number) => number,
 *   terrainAt: (tx: number, ty: number) => number }} sampler - World lookups.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @returns {SignpostSite[]} The posts, relative to the chunk's corner.
 */
export function signpostSites(manifest, sampler, cx, cy) {
  const { chunkTiles, tileSizeMeters: ts } = manifest
  /** @type {SignpostSite[]} */
  const sites = []
  const road = manifest.terrains.findIndex((terrain) => terrain.id === 'road')
  const onRoad = (/** @type {number} */ tx, /** @type {number} */ ty) =>
    sampler.terrainAt(tx + 0.5, ty + 0.5) === road
  const leadsOn = (
    /** @type {number} */ tx,
    /** @type {number} */ ty,
    /** @type {number} */ dx,
    /** @type {number} */ dy,
  ) => onRoad(tx + dx, ty + dy) && (
    onRoad(tx + 2 * dx, ty + 2 * dy)
    || onRoad(tx + 2 * dx + dy, ty + 2 * dy + dx)
    || onRoad(tx + 2 * dx - dy, ty + 2 * dy - dx)
  )

  for (let ty = cy * chunkTiles; ty < (cy + 1) * chunkTiles; ty++) {
    for (let tx = cx * chunkTiles; tx < (cx + 1) * chunkTiles; tx++) {
      if (!onRoad(tx, ty)) {
        continue
      }

      const ways = CROSSINGS.filter(([dx, dy]) => leadsOn(tx, ty, dx, dy))
        .map(([dx, dy]) => Math.atan2(dx, dy))
      const crowded = EARLIER.some(([dx, dy]) =>
        onRoad(tx + dx, ty + dy)
        && CROSSINGS.filter(([ex, ey]) => leadsOn(tx + dx, ty + dy, ex, ey)).length
          >= WAYS_FOR_A_POST)

      if (ways.length >= WAYS_FOR_A_POST && !crowded) {
        sites.push({
          x: (tx + POST_INTO_TILE - cx * chunkTiles) * ts,
          y: sampler.heightAt(tx + POST_INTO_TILE, ty + POST_INTO_TILE) * ts,
          z: (ty + POST_INTO_TILE - cy * chunkTiles) * ts,
          ways,
        })
      }
    }
  }

  return sites
}
