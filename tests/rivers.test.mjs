// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { drainage, gatherRain } from '../tools/worldgen/drainage.mjs'

/** Side of the made-up maps, in tiles. */
const SIZE = 12

/** The column of sea on the made-up maps' east side. */
const SEA_AT = 10

/** Seed of the drainage's random choice among lower neighbours. */
const SEED = 7

/**
 * @param {number} x - Tile column.
 * @param {number} y - Tile row.
 * @returns {number} The tile's index on a made-up map.
 */
const at = (x, y) => y * SIZE + x

/** @param {number} i - A tile's index. @returns {boolean} True on the made-up sea. */
const sea = (i) => i % SIZE === SEA_AT

/**
 * Follows a tile's water down to the sea.
 *
 * @param {import('../tools/worldgen/drainage.mjs').Drainage} drained - Where water runs.
 * @param {number} from - The tile to start at.
 * @returns {number[]} The tiles it runs through, the last of them the sea.
 */
function course(drained, from) {
  const way = [from]

  while (drained.down[way[way.length - 1]] >= 0) {
    way.push(drained.down[way[way.length - 1]])
  }

  return way
}

test('water runs down the fall of the land to the sea, and never up it', () => {
  // A plain falling from west to east, with a valley down its middle row.
  const fall = Float32Array.from({ length: SIZE * SIZE }, (_, i) =>
    SEA_AT - (i % SIZE) + Math.abs(Math.floor(i / SIZE) - 5))
  const drained = drainage(fall, sea, () => true, SIZE, SEED)
  const way = course(drained, at(1, 2))

  assert.ok(sea(way[way.length - 1]), 'the water did not reach the sea')

  for (let step = 1; step < way.length - 1; step++) {
    assert.ok(fall[way[step]] <= fall[way[step - 1]],
      `the water climbs from ${fall[way[step - 1]]} to ${fall[way[step]]}`)
  }
})

test('a hollow is cut through at its lowest way out, not filled', () => {
  // A basin in the west closed by a rim at column 6, with a notch at row 8, and by a
  // rim without a notch at column 0, where the map wraps round to the sea; beyond the
  // notched rim the land falls to the sea. The basin's water leaves through the notch.
  const RIM = 6
  const NOTCH = 8
  const HIGH = 9
  const LOW = 3
  const fall = Float32Array.from({ length: SIZE * SIZE }, (_, i) => {
    const x = i % SIZE
    const y = Math.floor(i / SIZE)

    if (x === 0 || x === RIM) {
      return x === RIM && y === NOTCH ? LOW : HIGH
    }

    return x < RIM ? 1 : SEA_AT - x
  })
  const drained = drainage(fall, sea, () => true, SIZE, SEED)
  const way = course(drained, at(2, 2))
  const through = way.find((i) => i % SIZE === RIM)

  assert.equal(through, at(RIM, NOTCH), 'the water left the basin over its rim')
  assert.ok(way.every((i) => i % SIZE !== RIM || i === at(RIM, NOTCH)))
})

test('water runs round rock it does not cross', () => {
  // A wall of rock at column 5, open only at row 0: the water from the west goes round.
  const WALL = 5
  const fall = Float32Array.from({ length: SIZE * SIZE }, (_, i) => SEA_AT - (i % SIZE))
  const rock = (/** @type {number} */ i) => i % SIZE === WALL && Math.floor(i / SIZE) !== 0
  const drained = drainage(fall, sea, (i) => !rock(i), SIZE, SEED)
  const way = course(drained, at(1, 6))

  assert.ok(sea(way[way.length - 1]))
  assert.ok(way.every((i) => !rock(i)), 'the water ran over the rock')
  assert.equal(drained.down[at(WALL, 6)], -1, 'rock drains nowhere')
})

test('rain gathers downstream: each tile carries its own and all that drains through it', () => {
  const fall = Float32Array.from({ length: SIZE * SIZE }, (_, i) =>
    SEA_AT - (i % SIZE) + Math.abs(Math.floor(i / SIZE) - 5))
  const drained = drainage(fall, sea, () => true, SIZE, SEED)
  const through = gatherRain(drained, () => 1, SIZE * SIZE)
  // Every tile of land drains to the sea, so the sea gathers all the land's rain.
  const land = SIZE * SIZE - SIZE
  const intoSea = Array.from({ length: SIZE }, (_, y) => through[at(SEA_AT, y)])
    .reduce((sum, rain) => sum + rain, 0)

  assert.equal(drained.reached, land)
  assert.equal(intoSea, land)

  for (let i = 0; i < SIZE * SIZE; i++) {
    if (!sea(i)) {
      assert.ok(through[drained.down[i]] >= through[i] + (sea(drained.down[i]) ? 0 : 1),
        `rain is lost below tile ${i}`)
    }
  }
})
