// @ts-check

import { own } from '../../shared/own.mjs'
import { hashInts } from '../../shared/rng.mjs'
import { nearestWrappedDelta, wrapCoord } from '../../shared/wrap.mjs'
import { FACINGS, facingTurn, GATE_FACINGS, toOwn } from '../sites/facing.mjs'
import { FOOTPRINTS_PATH, footprintOf } from '../sites/footprints.mjs'

/**
 * @typedef {object} Site
 * @property {string} kind - Landmark kind from the catalog.
 * @property {string} model - Model ID from the catalog.
 * @property {string} name - Display name.
 * @property {number} x - Its middle across the map, in tiles.
 * @property {number} y - Its middle down the map, in tiles.
 * @property {number} tiles - How many map tiles mark it. 0 for a waystone.
 * @property {string} facing - Which way its front looks, one of `FACINGS`.
 * @property {number} turn - The same as a rotation about the vertical, in radians.
 * @property {'yard' | 'natural'} ground - How its ground is made.
 * @property {number} halfWidth - Half its footprint across its front, in tiles.
 * @property {number} halfDepth - Half its footprint from front to back, in tiles.
 * @property {import('../sites/footprints.mjs').Footprint} footprint - Its model's row of
 *   the table of site footprints, in meters.
 * @property {any} spec - Its kind's entry in the catalog.
 */

/** A length this much over the one a place was sited for is the same length, in meters. */
const SAME_LENGTH = 1e-6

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
 * Lists every site of the map with the ground it covers: each landmark the tiles mark and
 * each waystone, its footprint read from the table of site footprints by its model.
 *
 * A settlement faces the way its place in the map document says, which is where
 * worldgen left room for it and led its road. A lone landmark is turned one of eight
 * ways by its tile's own number.
 *
 * @param {import('./classify.mjs').Classified} classified - Per-tile landmark data.
 * @param {any} mapData - The parsed map document, for `places` and `gates`.
 * @param {any} catalog - The parsed terrain catalog.
 * @param {{ seed: number, gateLandmark: string, tileSizeMeters: number }} config - World
 *   config.
 * @param {Map<string, import('../sites/footprints.mjs').Footprint>} footprints - The
 *   table of site footprints.
 * @returns {Site[]} The sites, sorted by kind, then position.
 * @throws {Error} When a kind is missing from the catalog, a settlement's place does not
 *   say which way its gate looks, or a model has outgrown the ground its place was sited
 *   for.
 */
export function planSites(classified, mapData, catalog, config, footprints) {
  const { size } = classified
  const ts = config.tileSizeMeters
  const drafts = groupLandmarkTiles(classified).map((group) => {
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
      place,
    }
  })

  ;(mapData.gates ?? []).forEach((/** @type {number[]} */ [x, y], /** @type {number} */ index) => {
    drafts.push({
      kind: config.gateLandmark,
      name: `Waystone ${index + 1}`,
      x: x + 0.5,
      y: y + 0.5,
      tiles: 0,
      place: undefined,
    })
  })

  drafts.sort((a, b) => a.kind.localeCompare(b.kind) || a.y - b.y || a.x - b.x)

  return drafts.map((draft) => {
    const spec = own(catalog.landmarks, draft.kind)

    if (!spec) {
      throw new Error(`Landmark kind "${draft.kind}" is missing from the catalog`)
    }

    const footprint = footprintOf(footprints, spec.model)
    const sited = draft.place?.footprint

    if (sited && (2 * footprint.halfWidth > sited.widthMeters + SAME_LENGTH
      || 2 * footprint.halfDepth > sited.depthMeters + SAME_LENGTH)) {
      throw new Error(
        `${draft.name}: its model "${spec.model}" now covers ${2 * footprint.halfWidth} by `
        + `${2 * footprint.halfDepth} m (${FOOTPRINTS_PATH}), and the map gave it `
        + `${sited.widthMeters} by ${sited.depthMeters} m. Run npm run worldgen to site `
        + 'the world again.',
      )
    }

    const yard = spec.ground === 'yard'

    if (yard && !GATE_FACINGS.includes(draft.place?.facing)) {
      throw new Error(
        `${draft.name}: a ${draft.kind} is walled, and its place in the map says its gate `
        + `faces "${draft.place?.facing}"; expected one of ${GATE_FACINGS.join(', ')}`,
      )
    }

    const eighths = hashInts(config.seed, Math.floor(draft.x), Math.floor(draft.y), 77) % 8
    const facing = yard
      ? draft.place.facing
      : draft.tiles === 1 || draft.tiles === 0 ? FACINGS[eighths] : FACINGS[0]

    return {
      kind: draft.kind,
      model: spec.model,
      name: draft.name,
      x: draft.x,
      y: draft.y,
      tiles: draft.tiles,
      facing,
      turn: facingTurn(facing),
      ground: spec.ground,
      halfWidth: footprint.halfWidth / ts,
      halfDepth: footprint.halfDepth / ts,
      footprint,
      spec,
    }
  })
}

/**
 * Says where a point of the map is in a site's own frame.
 *
 * @param {Site} site - The site.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} px - The point across the map, in tiles.
 * @param {number} py - The point down the map, in tiles.
 * @returns {{ x: number, z: number }} Along its own x (across its front) and z (out
 *   through its front), in tiles from its middle, the nearest way round the map.
 */
export function inSiteFrame(site, size, px, py) {
  return toOwn(
    site.turn,
    nearestWrappedDelta(px, site.x, size),
    nearestWrappedDelta(py, site.y, size),
  )
}

/**
 * Says how far outside a rectangle about a site's middle a point of its frame is.
 *
 * @param {number} x - The point along the site's own x.
 * @param {number} z - The point along its own z.
 * @param {number} halfWidth - Half the rectangle along x, in the same unit.
 * @param {number} halfDepth - Half the rectangle along z.
 * @returns {number} The distance to the rectangle; 0 inside it.
 */
export function outsideRect(x, z, halfWidth, halfDepth) {
  return Math.hypot(Math.max(0, Math.abs(x) - halfWidth), Math.max(0, Math.abs(z) - halfDepth))
}
