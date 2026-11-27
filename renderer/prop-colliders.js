// @ts-check

import { propChunkOf } from '/shared/prop-chunk-of.mjs'
import { decodePropRecord, MAX_SCALE } from '/shared/prop-record.mjs'
import { wrapIndex } from '/shared/wrap.mjs'

/**
 * How wide each solid prop is at the ground, as a radius in meters at scale 1. Trees
 * block with their trunks, not their crowns. Props not listed can be walked through.
 */
const GIRTH = [
  { match: /^boulder/, radius: 1.05 },
  { match: /^ember_rock/, radius: 0.6 },
  { match: /^haystack/, radius: 1.0 },
  { match: /^(broadleaf|conifer|acacia|palm|jungle|deadtree)/, radius: 0.32 },
  { match: /^(cactus|stump)/, radius: 0.3 },
]

/**
 * The widest a solid prop can be at the ground, as a radius in meters: the widest girth
 * at the largest scale a prop record can hold. A prop whose middle is farther than this
 * beyond a reach cannot come within it.
 */
const WIDEST = Math.max(...GIRTH.map((kind) => kind.radius)) * MAX_SCALE

/**
 * Finds the trees, boulders and other solid props the avatar can't walk through.
 *
 * Props are read from the world file a chunk at a time, the first time something asks
 * about that chunk, and kept.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @returns {(x: number, y: number, reach: number) => boolean} True if a point, in tiles,
 *   comes within `reach` tiles of the edge of a solid prop. Coordinates wrap, and a prop
 *   is measured to by the nearest way round the map. Any reach has an answer: an endless
 *   one is within reach of every solid prop there is, and one that is not a number, like
 *   a point that is not a number, is within reach of none.
 */
export function createPropColliders(world) {
  const {
    chunkTiles, tileSizeMeters: ts, widthTiles, heightTiles, propRecordBytes, models,
  } = world.manifest
  const across = widthTiles / chunkTiles
  const down = heightTiles / chunkTiles
  const girth = models.map((/** @type {string} */ id) =>
    GIRTH.find((kind) => kind.match.test(id))?.radius ?? 0)
  /** @type {Map<number, Float32Array>} */
  const cache = new Map()
  const widest = WIDEST / ts

  /**
   * @param {number} cx - Chunk column.
   * @param {number} cy - Chunk row.
   * @returns {Float32Array} The chunk's solid props as `x, y, radius` triples, in tiles.
   */
  const solidsIn = (cx, cy) => {
    const key = cy * across + cx
    let solids = cache.get(key)

    if (!solids) {
      const entry = propChunkOf(world.manifest, cx, cy)

      if (!entry) {
        throw new Error(`chunk ${cx},${cy} is not in the manifest's propChunks`)
      }

      const view = new DataView(world.props, entry.offset, entry.count * propRecordBytes)
      const found = []

      for (let i = 0; i < entry.count; i++) {
        const record = decodePropRecord(view, i * propRecordBytes)
        const radius = girth[record.model] * record.scale / ts

        if (radius > 0) {
          found.push((cx + record.localX) * chunkTiles, (cy + record.localZ) * chunkTiles, radius)
        }
      }

      solids = Float32Array.from(found)
      cache.set(key, solids)
    }

    return solids
  }

  return (x, y, reach) => {
    const px = ((x % widthTiles) + widthTiles) % widthTiles
    const py = ((y % heightTiles) + heightTiles) % heightTiles
    // How far a prop's middle may be from the point and still come within reach. Never
    // more than half the map on either axis: a prop farther off than that has a nearer
    // copy the other way round, so looking half the map each way sees every prop there
    // is, and the search ends however long the reach.
    const marginX = Math.min(reach + widest, widthTiles / 2)
    const marginY = Math.min(reach + widest, heightTiles / 2)

    const chunkOf = (/** @type {number} */ tile) => Math.floor(tile / chunkTiles)

    for (let cy = chunkOf(py - marginY); cy <= chunkOf(py + marginY); cy++) {
      for (let cx = chunkOf(px - marginX); cx <= chunkOf(px + marginX); cx++) {
        const solids = solidsIn(wrapIndex(cx, across), wrapIndex(cy, down))
        const ox = (cx - wrapIndex(cx, across)) * chunkTiles
        const oy = (cy - wrapIndex(cy, down)) * chunkTiles

        for (let i = 0; i < solids.length; i += 3) {
          const dx = solids[i] + ox - px
          const dy = solids[i + 1] + oy - py
          const near = solids[i + 2] + reach

          if (dx * dx + dy * dy < near * near) {
            return true
          }
        }
      }
    }

    return false
  }
}
