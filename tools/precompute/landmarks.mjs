// @ts-check

import { bilinearWrapped } from '../../shared/grid.mjs'
import { smoothstep } from '../../shared/noise.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { BLOCKED, SWIM } from './classify.mjs'
import { gateOf } from './settlement-ground.mjs'

/**
 * @typedef {object} Landmark
 * @property {string} kind - Landmark kind from the catalog.
 * @property {string} model - Model ID from the catalog.
 * @property {string} name - Display name.
 * @property {number} x - Center x, in tiles.
 * @property {number} y - Center y, in tiles.
 * @property {number} rotation - Rotation about the vertical axis, in radians: how far a
 *   front that looks south is turned toward the east.
 * @property {string} facing - Which way its front looks, as a compass word. A
 *   settlement's gate is in its front; its walls stand square to the map.
 * @property {number} height - Height of its ground at its middle, in tiles.
 * @property {number} widthTiles - The ground it covers across its front, in tiles.
 * @property {number} depthTiles - The ground it covers from front to back, in tiles.
 * @property {number} footprintTiles - The greater of the two: the side of the square
 *   that holds it.
 * @property {number} riseTiles - How high its tallest part stands above its ground, in
 *   tiles.
 * @property {import('./settlement-ground.mjs').Gate} [gate] - For a walled settlement:
 *   where its gateway is.
 * @property {number} collisionRadiusTiles - Radius the avatar can't enter, in tiles.
 * @property {number} visibleFromTiles - Distance the model is meant to be seen from.
 * @property {number} tiles - How many map tiles this landmark covers. 0 for list entries.
 */

/**
 * A bridge's abutment: the ground at each end of its deck is raised to this share of
 * the deck's height, if it is lower, over this radius in tiles, so the deck lands on dry
 * ground.
 */
const ABUTMENT_SHARE = 0.8
const ABUTMENT_RADIUS = 0.9

/**
 * Flattens the ground around a point, blending back to the terrain at the radius.
 *
 * @param {Float32Array} heights - Vertex heights, changed in place.
 * @param {number} n - Vertex grid width and height.
 * @param {number} vpt - Vertices per tile edge.
 * @param {number} cx - Center x, in tiles.
 * @param {number} cy - Center y, in tiles.
 * @param {number} radius - Flatten radius, in tiles.
 * @param {number} target - Height to flatten to, in tiles.
 */
function flatten(heights, n, vpt, cx, cy, radius, target) {
  const reach = Math.ceil(radius * vpt)
  const vx0 = Math.round(cx * vpt)
  const vy0 = Math.round(cy * vpt)

  for (let oy = -reach; oy <= reach; oy++) {
    for (let ox = -reach; ox <= reach; ox++) {
      const distance = Math.hypot((vx0 + ox) / vpt - cx, (vy0 + oy) / vpt - cy)
      const blend = 1 - smoothstep(radius * 0.5, radius, distance)
      const i = wrapIndex(vy0 + oy, n) * n + wrapIndex(vx0 + ox, n)

      heights[i] += (target - heights[i]) * blend
    }
  }
}

/**
 * Writes every site as the manifest's landmark: where it stands, which way it faces, the
 * ground it covers and, for a walled settlement, where its gate is.
 *
 * @param {import('./sites.mjs').Site[]} sites - Every site, from `planSites`.
 * @param {import('./grading.mjs').Grade[]} grades - Each site's grade, in the same order.
 * @param {number} size - Map width and height, in tiles.
 * @param {{ tileSizeMeters: number }} config - World config.
 * @returns {Landmark[]} The landmarks, in the sites' order.
 */
export function buildLandmarks(sites, grades, size, config) {
  return sites.map((site, at) => {
    const ts = config.tileSizeMeters
    const gate = gateOf(site, size, ts)

    return {
      kind: site.kind,
      model: site.model,
      name: site.name,
      x: site.x,
      y: site.y,
      rotation: site.turn,
      facing: site.facing,
      height: grades[at].height,
      widthTiles: 2 * site.footprint.halfWidth / ts,
      depthTiles: 2 * site.footprint.halfDepth / ts,
      footprintTiles: 2 * Math.max(site.footprint.halfWidth, site.footprint.halfDepth) / ts,
      riseTiles: site.footprint.rise / ts,
      ...(gate ? { gate } : {}),
      // A walled settlement is closed by its wall, which is in the walk grid.
      collisionRadiusTiles: site.spec.collisionRadiusTiles ?? 0,
      visibleFromTiles: site.spec.visibleFromTiles,
      tiles: site.tiles,
    }
  })
}

/**
 * Describes each bridge tile: which way its deck runs and how high it sits. Also raises a
 * small abutment on the bank at each end, so the deck always lands on dry ground.
 *
 * @param {import('./classify.mjs').Classified} classified - Per-tile walk classes.
 * @param {{ bridgeDeckHeightTiles: number, verticesPerTile: number }} config - World config.
 * @param {Float32Array} heights - Vertex heights, raised in place at the abutments.
 * @returns {{ x: number, y: number, axis: 'ew' | 'ns', deckHeight: number }[]} Bridges.
 */
export function buildBridges(classified, config, heights) {
  const { size, walkClass, bridgeTiles } = classified
  const vpt = config.verticesPerTile
  const n = size * vpt
  const deckHeight = config.bridgeDeckHeightTiles
  const open = (/** @type {number} */ x, /** @type {number} */ y) => {
    const walk = walkClass[wrapIndex(y, size) * size + wrapIndex(x, size)]

    return walk !== BLOCKED && walk !== SWIM
  }

  const bridged = new Set(bridgeTiles.map(({ x, y }) =>
    wrapIndex(y, size) * size + wrapIndex(x, size)))
  // Ground an abutment may be raised on: dry land that is not itself under a bridge. Where
  // a road crosses a river on the slant, a bridge's end can be the river or the next
  // bridge, and raising it would dam the river.
  const bank = (/** @type {number} */ x, /** @type {number} */ y) =>
    open(x, y) && !bridged.has(wrapIndex(y, size) * size + wrapIndex(x, size))

  return bridgeTiles.map(({ x, y }) => {
    const eastWest = open(x - 1, y) && open(x + 1, y)

    for (const end of [-1, 1]) {
      const ex = x + (eastWest ? end : 0)
      const ey = y + (eastWest ? 0 : end)
      const ground = bilinearWrapped(heights, n, (ex + 0.5) * vpt, (ey + 0.5) * vpt)

      if (bank(ex, ey)) {
        flatten(heights, n, vpt, ex + 0.5, ey + 0.5, ABUTMENT_RADIUS,
          Math.max(ground, deckHeight * ABUTMENT_SHARE))
      }
    }

    return {
      x,
      y,
      axis: eastWest ? /** @type {const} */ ('ew') : /** @type {const} */ ('ns'),
      deckHeight,
    }
  })
}
