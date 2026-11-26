// @ts-check

import { between, seeded } from './inputs.mjs'

/** Lattice places sit this far into their tile, so none is on a vertex or a tile edge. */
const INTO_TILE = 0.37

/** Drawn places reach this many map widths either side of the map, across its seams. */
const REACH_MAPS = 2

/**
 * Places where a rule that takes any number has to cope: not a number, endless, signed
 * zero, on each seam of the 24-tile made-up map, a hair inside it, far off it on the
 * negative side and a million tiles away.
 */
export const ODD_PLACES = Object.freeze([
  [NaN, 3.5], [3.5, NaN], [Infinity, 2.5], [2.5, -Infinity], [0, 0], [-0, -0], [0, 24],
  [24, 0], [24, 24], [23.999999, 0.000001], [-0.25, -0.75], [-24.5, 47.25], [-13.37, -9.63],
  [1e6 + 0.3, -1e6 - 0.7],
])

/**
 * Places to try a rule at over the made-up world: a lattice over the whole map, then
 * drawn places that run off its edges on every side.
 *
 * @param {number} tiles - The map's side, in tiles.
 * @param {number} step - Distance between lattice places, in tiles.
 * @param {number} seed - Seed for the drawn places. Use a different one per group.
 * @param {number} drawn - How many drawn places to add.
 * @returns {number[][]} `[x, y]` for each place, in tiles.
 */
export function placesOver(tiles, step, seed, drawn) {
  const lattice = []

  // Counted by whole steps, each place worked out from its number: adding the step to a
  // running position drifts.
  const along = Math.ceil((tiles - INTO_TILE) / step)

  for (let row = 0; row < along; row++) {
    for (let column = 0; column < along; column++) {
      lattice.push([INTO_TILE + column * step, INTO_TILE + row * step])
    }
  }

  const reach = REACH_MAPS * tiles
  const off = /** @type {number[][]} */ (seeded(seed, drawn, (random) =>
    [between(random, -reach, reach + tiles), between(random, -reach, reach + tiles)]))

  return [...lattice, ...off]
}
