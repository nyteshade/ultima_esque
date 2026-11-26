// @ts-check

import { bilinearWrapped } from '../../shared/grid.mjs'
import { smoothstep } from '../../shared/noise.mjs'
import { own } from '../../shared/own.mjs'
import { hashInts } from '../../shared/rng.mjs'
import { nearestWrappedDelta, wrapCoord, wrapIndex } from '../../shared/wrap.mjs'
import { BLOCKED, SWIM } from './classify.mjs'

/**
 * @typedef {object} Landmark
 * @property {string} kind - Landmark kind from the catalog.
 * @property {string} model - Model ID from the catalog.
 * @property {string} name - Display name.
 * @property {number} x - Center x, in tiles.
 * @property {number} y - Center y, in tiles.
 * @property {number} rotation - Rotation about the vertical axis, in radians.
 * @property {number} height - Ground height under the model, in tiles.
 * @property {number} footprintTiles - Width of the model's footprint, in tiles.
 * @property {number} collisionRadiusTiles - Radius the avatar can't enter, in tiles.
 * @property {number} visibleFromTiles - Distance the model is meant to be seen from.
 * @property {number} tiles - How many map tiles this landmark covers. 0 for list entries.
 */

/**
 * Groups landmark tiles so adjacent parts of a multi-tile landmark become one entry.
 *
 * @param {import('./classify.mjs').Classified} classified - Per-tile landmark data.
 * @returns {{ kind: string, tiles: { x: number, y: number }[] }[]} One group per landmark.
 */
function groupLandmarkTiles(classified) {
  const { size, landmarkTiles } = classified
  const groups = []
  const claimed = new Set()

  for (const tile of landmarkTiles) {
    const key = tile.y * size + tile.x

    if (claimed.has(key)) {
      continue
    }

    const group = { kind: tile.kind, tiles: [{ x: tile.x, y: tile.y }] }

    claimed.add(key)

    for (let cursor = 0; tile.part && cursor < group.tiles.length; cursor++) {
      const from = group.tiles[cursor]

      for (const other of landmarkTiles) {
        const otherKey = other.y * size + other.x
        const dx = Math.abs(nearestWrappedDelta(other.x, from.x, size))
        const dy = Math.abs(nearestWrappedDelta(other.y, from.y, size))

        if (!claimed.has(otherKey) && other.part && other.kind === tile.kind && dx + dy === 1) {
          claimed.add(otherKey)
          group.tiles.push({ x: other.x, y: other.y })
        }
      }
    }

    groups.push(group)
  }

  return groups
}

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
 * Places every landmark, flattens the ground under it and records where it stands.
 *
 * @param {import('./classify.mjs').Classified} classified - Per-tile landmark data.
 * @param {any} mapData - The parsed map document, for `places` and `gates`.
 * @param {any} catalog - The parsed terrain catalog.
 * @param {{ seed: number, verticesPerTile: number, gateLandmark: string }} config
 * @param {Float32Array} heights - Vertex heights, flattened in place.
 * @returns {Landmark[]} Landmarks sorted by kind, then position.
 */
export function buildLandmarks(classified, mapData, catalog, config, heights) {
  const { size } = classified
  const vpt = config.verticesPerTile
  const n = size * vpt
  const sites = groupLandmarkTiles(classified).map((group) => {
    const [first] = group.tiles
    let sx = 0
    let sy = 0

    for (const tile of group.tiles) {
      sx += nearestWrappedDelta(tile.x, first.x, size)
      sy += nearestWrappedDelta(tile.y, first.y, size)
    }

    const place = (mapData.places ?? []).find((/** @type {any} */ candidate) =>
      group.tiles.some((tile) => tile.x === candidate.x && tile.y === candidate.y))

    return {
      kind: group.kind,
      name: place?.name ?? group.kind,
      x: wrapCoord(first.x + sx / group.tiles.length + 0.5, size),
      y: wrapCoord(first.y + sy / group.tiles.length + 0.5, size),
      tiles: group.tiles.length,
      turns: group.tiles.length === 1,
    }
  })

  ;(mapData.gates ?? []).forEach((/** @type {number[]} */ [x, y], /** @type {number} */ index) => {
    sites.push({
      kind: config.gateLandmark,
      name: `Waystone ${index + 1}`,
      x: x + 0.5,
      y: y + 0.5,
      tiles: 0,
      turns: true,
    })
  })

  sites.sort((a, b) => a.kind.localeCompare(b.kind) || a.y - b.y || a.x - b.x)

  return sites.map((site) => {
    const spec = own(catalog.landmarks, site.kind)

    if (!spec) {
      throw new Error(`Landmark kind "${site.kind}" is missing from the catalog`)
    }

    const ground = bilinearWrapped(heights, n, site.x * vpt, site.y * vpt)
    const height = Math.max(0.08, ground)
    const quarterTurns = hashInts(config.seed, Math.floor(site.x), Math.floor(site.y), 77) % 8

    flatten(heights, n, vpt, site.x, site.y, spec.flattenRadiusTiles, height)

    return {
      kind: site.kind,
      model: spec.model,
      name: site.name,
      x: site.x,
      y: site.y,
      rotation: site.turns ? quarterTurns * Math.PI / 4 : 0,
      height,
      footprintTiles: spec.footprintTiles,
      collisionRadiusTiles: spec.collisionRadiusTiles ?? 0,
      visibleFromTiles: spec.visibleFromTiles,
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

  return bridgeTiles.map(({ x, y }) => {
    const eastWest = open(x - 1, y) && open(x + 1, y)

    for (const end of [-1, 1]) {
      const bx = x + 0.5 + (eastWest ? end : 0)
      const by = y + 0.5 + (eastWest ? 0 : end)
      const ground = bilinearWrapped(heights, n, bx * vpt, by * vpt)

      flatten(heights, n, vpt, bx, by, 0.9, Math.max(ground, deckHeight * 0.8))
    }

    return {
      x,
      y,
      axis: eastWest ? /** @type {const} */ ('ew') : /** @type {const} */ ('ns'),
      deckHeight,
    }
  })
}
