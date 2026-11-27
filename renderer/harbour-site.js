// @ts-check

// Imported by a relative path, so this file loads under Node as well.
import { groundHalves } from '../shared/landmark-ground.mjs'

/** How far a pier runs out from the shore, in meters. The pier model is built to match. */
export const PIER_LENGTH = 16

/** Kinds of settlement that build a pier when the sea is close by. */
const PORTS = new Set(['town', 'village'])

/**
 * Nearest and farthest the shore is looked for, in tiles from the edge of the
 * settlement's footprint: a pier is built outside the walls.
 */
const NEAREST_REACH = 1.2
const FARTHEST_REACH = 6

/**
 * How much farther each ring of the search is than the last, in tiles, and how far
 * beyond the shore point the water's edge must be.
 */
const REACH_STEP = 0.4

/**
 * Rings in the search: every `REACH_STEP` from `NEAREST_REACH` to `FARTHEST_REACH`, both
 * ends included, which is 13. The rings are counted, and each one's reach worked out
 * from its number: adding the step to a running reach instead drifts, and the thirteenth
 * sum lands a hair above 6, so a loop that tested it against 6 stopped at 5.6.
 */
const RINGS = Math.round((FARTHEST_REACH - NEAREST_REACH) / REACH_STEP) + 1

/** Compass points tried on each ring. */
const COMPASS_POINTS = 16

/** The ground at the pier's far end must be below this, in tiles: deep enough to moor in. */
const MOORING_BELOW = -0.3

/**
 * The ground where the pier starts must be above the first of these, in tiles, and one
 * step farther out it must be below the second, so the pier starts at the water's edge.
 */
const SHORE_ABOVE = -0.02
const EDGE_BELOW = 0.02

/**
 * Where a harbour town's lighthouse stands from the root of its pier, in meters: along
 * the shore, and back from the water. The harbour's picture puts the tower there in the
 * pier's own frame (`chunk-harbour.js`).
 */
export const LIGHTHOUSE_ALONG = 13
export const LIGHTHOUSE_BACK = 5

/** The lighthouse's ground must be this far above the sea, in tiles, to be out of the tide. */
const LIGHTHOUSE_DRY = 0.03

/**
 * Looks outward from a settlement, ring by ring and compass point by compass point, for
 * the nearest water deep enough to moor in.
 *
 * @param {(tx: number, ty: number) => number} heightAt - Ground height, in tiles.
 * @param {number} x - The settlement's x, in tiles.
 * @param {number} y - The settlement's y, in tiles.
 * @param {number} pier - How far the pier runs out, in tiles.
 * @param {{ halfX: number, halfY: number }} ground - Half the settlement's footprint
 *   along the map's x and y, in tiles.
 * @returns {{ x: number, y: number, turn: number } | null} Where the pier meets the shore,
 *   in tiles, and which way it runs out, or `null` if the sea is too far.
 */
function findShore(heightAt, x, y, pier, ground) {
  const covers = ground.halfX > 0 && ground.halfY > 0

  for (let ring = 0; ring < RINGS; ring++) {
    for (let step = 0; step < COMPASS_POINTS; step++) {
      const turn = step / COMPASS_POINTS * Math.PI * 2
      const dx = Math.sin(turn)
      const dy = Math.cos(turn)
      // How far the footprint's edge is from its middle, looking this way.
      const wall = covers
        ? Math.min(ground.halfX / Math.abs(dx), ground.halfY / Math.abs(dy))
        : 0
      const reach = wall + (NEAREST_REACH + ring * REACH_STEP)
      const end = reach + pier
      const edge = reach + REACH_STEP

      if (heightAt(x + dx * end, y + dy * end) < MOORING_BELOW
        && heightAt(x + dx * reach, y + dy * reach) > SHORE_ABOVE
        && heightAt(x + dx * edge, y + dy * edge) < EDGE_BELOW) {
        return { x: x + dx * reach, y: y + dy * reach, turn }
      }
    }
  }

  return null
}

/**
 * Finds where a settlement's pier meets the shore.
 *
 * Both the picture of the harbour and the collision against its lighthouse ask here.
 *
 * @param {any} manifest - The world manifest, for the size of a tile: the pier is
 *   `PIER_LENGTH` meters long whatever that is.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @returns {{ x: number, y: number, turn: number } | null} The spot in tiles and which
 *   way the pier runs out, or `null` if the landmark is no port or the sea is too far.
 */
export function harbourShore(manifest, sampler, landmark) {
  return PORTS.has(landmark.kind)
    ? findShore(
      sampler.heightAt, landmark.x, landmark.y, PIER_LENGTH / manifest.tileSizeMeters,
      groundHalves(landmark),
    )
    : null
}

/**
 * Finds where a harbour town's lighthouse stands: a little way along the shore from the
 * pier and back from the water, if the ground there is above the tide.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @returns {{ x: number, y: number } | null} The spot in tiles, or `null` if the landmark
 *   is not a town with a harbour or has no dry ground there.
 */
export function lighthouseSite(manifest, sampler, landmark) {
  const shore = landmark.kind === 'town' ? harbourShore(manifest, sampler, landmark) : null

  if (!shore) {
    return null
  }

  const along = LIGHTHOUSE_ALONG / manifest.tileSizeMeters
  const back = LIGHTHOUSE_BACK / manifest.tileSizeMeters
  const x = shore.x + Math.cos(shore.turn) * along - Math.sin(shore.turn) * back
  const y = shore.y - Math.sin(shore.turn) * along - Math.cos(shore.turn) * back

  return sampler.heightAt(x, y) > manifest.seaLevel + LIGHTHOUSE_DRY ? { x, y } : null
}
