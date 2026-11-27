// @ts-check

import { mulberry32 } from '../../shared/rng.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { facingStep } from '../sites/facing.mjs'
import { TILE } from './tiles.mjs'

/**
 * Ground that can be put under the plough: open ground, and forest, which a settlement
 * clears for its fields as medieval villages assarted the woods round them. Desert,
 * tundra and the hills are left as they are.
 */
const ARABLE = new Set([
  TILE.MEADOW, TILE.HEATH, TILE.SAVANNA, TILE.WOODLAND, TILE.TAIGA, TILE.JUNGLE,
])

/**
 * How many fields each kind of settlement works: a village sixteen, two to five hectares
 * of strips and closes round it, a town half as many again, a keep its lord's demesne
 * and the citadel its home farms. (A medieval village's open fields ran to hundreds of
 * hectares; a land of 10 km with two dozen settlements cannot give them that and keep its
 * woods and heaths, so this is the infield nearest the walls.)
 */
const FIELDS = new Map([['village', 16], ['town', 24], ['castle', 10], ['citadel', 20]])

/**
 * How near a settlement's footprint its nearest field's middle may be, and how much
 * farther the farthest, in tiles: from a tile and a half off its wall, room for the
 * apron's bank and a headland to turn a plough on, out to twenty, a few minutes' walk.
 */
export const NEAREST_FIELD = 1.5
export const FIELD_SPREAD = 18.5

/** Tries at each field wanted before a settlement makes do with fewer. */
const TRIES_EACH = 20

/**
 * The least side of a field, in tiles, and how many sizes each way it comes in: 30 to
 * 60 m by 30 to 50 m, a tenth to a third of a hectare. (A one-tile settlement had fields
 * of 20 to 40 m, smaller than its own true footprint.)
 */
export const FIELD_LEAST = 3
export const FIELD_SIZES = Object.freeze({ wide: 4, deep: 3 })

/** How far round a footprint no field comes, in tiles: the wall's own foot. */
const CLEAR_OF_WALL = 1

/**
 * How long and how wide the ground kept unploughed before a gate is, in tiles: the way
 * out to the road, out to the end of the apron and a tile each side of the gate's own.
 */
const GATE_WAY = Object.freeze({ long: 4, aside: 1 })

/**
 * Lays out farmland around settlements.
 *
 * Each village, town and keep gets a few rectangular fields a short walk from its wall,
 * wherever the ground can be ploughed. Fields are kept square to the map, as fields are
 * to their neighbours, and never run over water, desert, hills, a site's own ground or
 * the way out of a gate; forest is cleared for them.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {import('./siting.mjs').Site[]} sites - Every place's site.
 * @param {Uint8Array} built - 1 for every tile under a footprint.
 * @param {number} seed - Generator seed.
 * @returns {number} How many tiles were turned into fields.
 */
export function ploughFields(grid, size, sites, built, seed) {
  const rng = mulberry32(seed + 9700)
  const index = (/** @type {number} */ x, /** @type {number} */ y) =>
    wrapIndex(y, size) * size + wrapIndex(x, size)
  const unploughed = Uint8Array.from(built)
  let ploughed = 0

  for (const { place, halfX, halfY, gateTile } of sites) {
    const reachX = halfX + CLEAR_OF_WALL
    const reachY = halfY + CLEAR_OF_WALL

    const firstY = Math.floor(place.y + 0.5 - reachY)
    const firstX = Math.floor(place.x + 0.5 - reachX)

    for (let y = firstY; y <= Math.ceil(place.y + 0.5 + reachY) - 1; y++) {
      for (let x = firstX; x <= Math.ceil(place.x + 0.5 + reachX) - 1; x++) {
        unploughed[index(x, y)] = 1
      }
    }

    if (gateTile && place.facing) {
      const step = facingStep(place.facing)

      for (let along = -GATE_WAY.long; along < GATE_WAY.long; along++) {
        for (let aside = -GATE_WAY.aside; aside <= GATE_WAY.aside; aside++) {
          unploughed[index(
            gateTile[0] + step.x * along + step.y * aside,
            gateTile[1] + step.y * along + step.x * aside,
          )] = 1
        }
      }
    }
  }

  for (const { place, halfX, halfY } of sites) {
    const wanted = FIELDS.get(place.kind) ?? 0

    for (let field = 0, tries = 0; field < wanted && tries < wanted * TRIES_EACH; tries++) {
      const turn = rng() * Math.PI * 2
      // How far the footprint's edge is from its middle, looking this way.
      const edge = Math.min(
        halfX / Math.max(1e-9, Math.abs(Math.cos(turn))),
        halfY / Math.max(1e-9, Math.abs(Math.sin(turn))),
      )
      const reach = edge + NEAREST_FIELD + rng() * FIELD_SPREAD
      const w = FIELD_LEAST + Math.floor(rng() * FIELD_SIZES.wide)
      const h = FIELD_LEAST + Math.floor(rng() * FIELD_SIZES.deep)
      const x0 = Math.round(place.x + Math.cos(turn) * (reach + w / 2) - w / 2)
      const y0 = Math.round(place.y + Math.sin(turn) * (reach + h / 2) - h / 2)
      const tiles = []

      for (let y = y0; y < y0 + h; y++) {
        for (let x = x0; x < x0 + w; x++) {
          tiles.push(wrapIndex(y, size) * size + wrapIndex(x, size))
        }
      }

      if (tiles.every((tile) => ARABLE.has(grid[tile]) && unploughed[tile] === 0)) {
        for (const tile of tiles) {
          grid[tile] = TILE.FARMLAND
        }

        ploughed += tiles.length
        field++
      }
    }
  }

  return ploughed
}
