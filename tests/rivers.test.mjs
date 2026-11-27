// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { findCourse } from '../tools/worldgen/rivers.mjs'
import { TILE } from '../tools/worldgen/tiles.mjs'

/** Side of the made-up map, in tiles. */
const SIZE = 12

/** The row the made-up valley runs along, and where it begins and meets the sea. */
const VALLEY_ROW = 5
const SPRING_AT = 2
const SEA_AT = 10

/**
 * A map of crags, which no river crosses, with one row of meadow running east from a
 * spring to a column of sea.
 *
 * @returns {Uint8Array} Row-major tile numbers.
 */
function valley() {
  const grid = new Uint8Array(SIZE * SIZE).fill(TILE.CRAGS)

  for (let y = 0; y < SIZE; y++) {
    grid[y * SIZE + SEA_AT] = TILE.OPEN_SEA
  }

  for (let x = SPRING_AT; x < SEA_AT; x++) {
    grid[VALLEY_ROW * SIZE + x] = TILE.MEADOW
  }

  return grid
}

test('a river finds the sea when every step of its course costs a fraction rounded up', () => {
  // A step over meadow here costs 1.15, which the queue keeps in bucket 5 (4.6 rounded
  // up). A search that took a tile's best cost times four to be under its bucket as
  // stale passed over every tile of the valley and found no sea at all.
  const rough = new Float32Array(SIZE * SIZE).fill(1.15)
  const course = findCourse(valley(), SIZE, rough, VALLEY_ROW * SIZE + SPRING_AT)

  assert.ok(course, 'no course was found down the valley')
  assert.deepEqual(
    course.map((tile) => [tile % SIZE, Math.floor(tile / SIZE)]),
    Array.from({ length: SEA_AT - SPRING_AT + 1 }, (_, step) => [SPRING_AT + step, VALLEY_ROW]),
  )
})

test('a river takes the cheaper of two ways when one of them is rounded up', () => {
  // Two ways round a block of crags to the sea: the north one a step longer over cheap
  // fen, the south one shorter over dear desert. Each tile's cost is rounded into its
  // bucket; the course must still be the cheaper way.
  const grid = new Uint8Array(SIZE * SIZE).fill(TILE.CRAGS)
  const rough = new Float32Array(SIZE * SIZE).fill(1.15)

  for (let y = 0; y < SIZE; y++) {
    grid[y * SIZE + SEA_AT] = TILE.OPEN_SEA
  }

  for (let x = SPRING_AT; x < SEA_AT; x++) {
    grid[3 * SIZE + x] = TILE.FEN
    grid[7 * SIZE + x] = TILE.DESERT
  }

  for (let y = 3; y <= 7; y++) {
    grid[y * SIZE + SPRING_AT] = TILE.MEADOW
  }

  const course = findCourse(grid, SIZE, rough, 5 * SIZE + SPRING_AT)

  assert.ok(course, 'no course was found')
  assert.ok(
    course.every((tile) => grid[tile] !== TILE.DESERT),
    'the river ran over the dear desert instead of the cheap fen',
  )
})

test('a river with no water in reach has no course', () => {
  const grid = new Uint8Array(SIZE * SIZE).fill(TILE.CRAGS)
  const rough = new Float32Array(SIZE * SIZE).fill(1)

  grid[5 * SIZE + 5] = TILE.MEADOW
  grid[5 * SIZE + 6] = TILE.MEADOW

  assert.equal(findCourse(grid, SIZE, rough, 5 * SIZE + 5), null)
})
