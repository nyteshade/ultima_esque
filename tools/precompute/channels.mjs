// @ts-check

import { wrapIndex } from '../../shared/wrap.mjs'
import { SWIM } from './classify.mjs'

/**
 * A brook's channel where a river rises: the base height of its tile and the most it
 * may stand after the blur, in tiles. Its bed is shallower than a river's (-0.7 in the
 * catalog), so after the blur the water in it is a few meters wide, as a stream near its
 * spring is, where the river below it is fifteen meters across. Its most is lower than
 * the river's (-0.14), because a brook runs down between the hills, whose banks the
 * blur would otherwise carry over its narrow bed: two meters under the tile's own
 * height keeps water in it at the foot of banks ten meters high.
 */
export const BROOK = Object.freeze({ base: -0.45, max: -0.2 })

/**
 * How much river runs above a point before its channel is the full river's, in tiles:
 * 150, a kilometre and a half. A channel's width goes as the square root of the water it
 * carries, and that as the ground it drains, which grows with the length of the river
 * and its tributaries above; past this the river is as wide as the catalog makes it.
 */
export const FULL_RIVER_TILES = 150

/** The eight neighbours of a tile. */
const AROUND = Object.freeze([[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]])

/**
 * Measures how much river runs above each tile of a channel: the river is walked up
 * from every mouth, where it meets the sea or a lake, and each tile counts itself and
 * every tile it was reached through on the way up. A tributary that joins carries its
 * own length into the river below.
 *
 * @param {import('./classify.mjs').Classified} classified - Per-tile terrain.
 * @param {(t: number) => boolean} isChannel - True for a terrain that is a river's
 *   channel (or a bridge over one).
 * @returns {Float32Array} Tiles of river at and above each tile; 0 off the channels.
 */
export function riverAbove(classified, isChannel) {
  const { size, terrainIndex, walkClass } = classified
  const count = size * size
  const channel = (/** @type {number} */ i) => isChannel(terrainIndex[i])
  const parent = new Int32Array(count).fill(-1)
  const above = new Float32Array(count)
  /** @type {number[]} */
  const order = []
  const neighbours = (/** @type {number} */ i) => {
    const x = i % size
    const y = (i - x) / size

    return AROUND.map(([dx, dy]) => wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size))
  }

  // Breadth first up the channels from the tiles queued since `from`.
  const walkUp = (/** @type {number} */ from) => {
    for (let at = from; at < order.length; at++) {
      for (const next of neighbours(order[at])) {
        if (channel(next) && parent[next] < 0) {
          parent[next] = order[at]
          order.push(next)
        }
      }
    }
  }

  for (let i = 0; i < count; i++) {
    if (channel(i) && neighbours(i).some((j) => !channel(j) && walkClass[j] === SWIM)) {
      parent[i] = i
      order.push(i)
    }
  }

  walkUp(0)

  // A channel cut off from any water is walked up from its first tile, so it still
  // counts its own length.
  for (let i = 0; i < count; i++) {
    if (channel(i) && parent[i] < 0) {
      const from = order.length

      parent[i] = i
      order.push(i)
      walkUp(from)
    }
  }

  // Up the tree from its leaves: each tile adds itself and what is above it to the tile
  // below it.
  for (let at = order.length - 1; at >= 0; at--) {
    const i = order[at]

    above[i] += 1

    if (parent[i] !== i) {
      above[parent[i]] += above[i]
    }
  }

  return above
}

/**
 * The base height and the most a channel's tile may stand, in tiles, by how much river
 * runs above it: a brook's at the source, the full river's from `FULL_RIVER_TILES` on.
 *
 * @param {{ base: number, max?: number }} river - The channel terrain's own heights: the
 *   full river's.
 * @param {number} above - Tiles of river at and above the tile.
 * @returns {{ base: number, max: number }} Its heights.
 */
export function channelHeights(river, above) {
  const share = Math.sqrt(Math.min(1, above / FULL_RIVER_TILES))
  const max = river.max ?? BROOK.max

  return {
    base: BROOK.base + (river.base - BROOK.base) * share,
    max: BROOK.max + (max - BROOK.max) * share,
  }
}

/**
 * Where a river's channel (or a bridge over it) is most of the ground, its bed is never
 * above the sea: the share of a vertex's ground that must be channel for that, and how
 * deep under the sea the bed is cut where the channel is all of it, in tiles (one
 * meter). Between the two the cut deepens evenly. A channel one tile wide is a little
 * under 0.6 of the ground at its middle after the materials' blur, and 0.47 at the end
 * where a brook rises, so the share is 0.45: the cut runs down the middle of every
 * channel and leaves its banks to the blur. The blur that softens every edge of the
 * land would otherwise carry high banks, a hill's or a crag's, over a brook's narrow bed
 * and leave it dry.
 */
export const CHANNEL_CORE = 0.45
export const CORE_DEPTH = 0.1

/**
 * @param {number} height - A vertex's height, in tiles.
 * @param {number} share - How much of its ground is a river's channel, 0–1.
 * @param {number} seaLevel - The sea's height, in tiles.
 * @returns {number} Its height with the channel cut into it.
 */
export function cutChannel(height, share, seaLevel) {
  if (share < CHANNEL_CORE) {
    return height
  }

  return Math.min(height, seaLevel - CORE_DEPTH * (share - CHANNEL_CORE) / (1 - CHANNEL_CORE))
}
