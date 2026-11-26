// @ts-check

import { hashInts, mulberry32 } from '/shared/rng.mjs'

/** Cells along one side of a dungeon level. */
export const GRID = 27

/**
 * @typedef {object} DungeonLayout
 * @property {Uint8Array} open - 1 for floor cells, 0 for rock, row by row.
 * @property {{ x: number, y: number, w: number, h: number }[]} rooms - Rooms, in the
 *   order they are linked. The way in is in the first and the way down in the last.
 * @property {() => number} rng - The level's random number generator, for dressing it.
 */

/**
 * Lays out one dungeon level: rooms scattered over a grid and joined, each to the one
 * before it, by corridors that turn one corner.
 *
 * @param {number} seed - The dungeon's seed. Every level of a dungeon shares it.
 * @param {number} level - Level number, from 1.
 * @returns {DungeonLayout} The layout. The same seed and level always give the same one.
 */
export function layoutDungeon(seed, level) {
  const rng = mulberry32(hashInts(seed, level, 7001))
  const open = new Uint8Array(GRID * GRID)
  const rooms = []
  const wanted = 6 + level

  for (let tries = 0; tries < 200 && rooms.length < wanted; tries++) {
    const w = 3 + Math.floor(rng() * 4)
    const h = 3 + Math.floor(rng() * 4)
    const x = 1 + Math.floor(rng() * (GRID - w - 2))
    const y = 1 + Math.floor(rng() * (GRID - h - 2))
    const clear = rooms.every((room) =>
      x + w + 1 < room.x || room.x + room.w + 1 < x
      || y + h + 1 < room.y || room.y + room.h + 1 < y)

    if (clear) {
      rooms.push({ x, y, w, h })
    }
  }

  const carve = (/** @type {number} */ x, /** @type {number} */ y) => {
    open[y * GRID + x] = 1
  }
  const middle = (/** @type {{ x: number, y: number, w: number, h: number }} */ room) => ({
    x: room.x + Math.floor(room.w / 2),
    y: room.y + Math.floor(room.h / 2),
  })

  rooms.forEach((room, index) => {
    for (let y = room.y; y < room.y + room.h; y++) {
      for (let x = room.x; x < room.x + room.w; x++) {
        carve(x, y)
      }
    }

    if (index > 0) {
      const from = middle(rooms[index - 1])
      const to = middle(room)

      for (let x = Math.min(from.x, to.x); x <= Math.max(from.x, to.x); x++) {
        carve(x, from.y)
      }

      for (let y = Math.min(from.y, to.y); y <= Math.max(from.y, to.y); y++) {
        carve(to.x, y)
      }
    }
  })

  return { open, rooms, rng }
}
