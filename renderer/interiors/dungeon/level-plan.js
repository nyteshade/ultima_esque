// @ts-check

import {
  bones, boulder, chest, crate, mushrooms, pillar, sconce, stalagmite, tomb,
} from '../furniture.js'
import { AVATAR_RADIUS } from '../standing-room.js'
import { FACING } from '../wall-spot.js'
import { hashInts } from '../../../shared/rng.mjs'
import { GRID, layoutDungeon } from './layout.js'

/** Side of one dungeon cell, in meters. */
export const CELL = 4

/** Height of the dungeon's walls, in meters. */
export const WALL_HEIGHT = 4.4

/** How many levels a dungeon has. */
export const DEPTH = 3

/** How near a way up or down the avatar must stand to use it, in meters. */
const WAY_REACH = 1.8

/** How far from the ways up and down the furnishings keep, in meters. */
const WAY_CLEAR = 4.5

/** How far in front of the way up the avatar appears, in meters. */
const ENTRY = 1.2

/** The most flames on a level that cast light: a scene can afford only so many. */
const LIT_FLAMES = 7

/** Steps in the stair at the way up. */
const STEPS = 4

/** How light the most worn flagstone is, as a share of the floor's color. */
const FLAG_DARKEST = 0.82

/** How much lighter than that the least worn one is. */
const FLAG_RANGE = 0.3

/** One more than the largest hash: dividing by it gives a share from 0 up to 1. */
const HASH_RANGE = 4294967296

/** How far above a wall the camera keeps, and how low it comes over open floor, in meters. */
const OVER_WALL = 0.8
const CAMERA_FLOOR = 0.4

/** What each kind of dungeon is made of and filled with. */
export const STYLES = Object.freeze({
  cave: {
    name: 'cavern',
    wall: '#5c5750',
    floor: '#46423c',
    dress: [stalagmite, boulder, mushrooms, mushrooms, stalagmite, bones],
    masonry: false,
  },
  crypt: {
    name: 'crypt',
    wall: '#8f8a80',
    floor: '#5f5a53',
    dress: [pillar, tomb, bones, tomb, crate, bones],
    masonry: true,
  },
})

/**
 * @param {number} cell - A cell's number along one side of the level, from 0.
 * @returns {number} The middle of that cell, in meters from the middle of the level.
 */
export function cellToMeters(cell) {
  return (cell - GRID / 2 + 0.5) * CELL
}

/**
 * @param {number} meters - A distance from the middle of the level, in meters.
 * @returns {number} The number of the cell there, which may be off the level.
 */
export function metersToCell(meters) {
  return Math.floor(meters / CELL + GRID / 2)
}

/**
 * Plans one level of a dungeon: where its walls stand, the way up and the way down
 * (except on the deepest level, where a chest waits), and what furnishes and lights it.
 *
 * @param {keyof typeof STYLES} style - `cave` or `crypt`.
 * @param {number} seed - The dungeon's seed.
 * @param {number} level - Level number, from 1.
 * @returns The level's plan. Distances are in meters from the middle of the level.
 */
export function planLevel(style, seed, level) {
  const look = STYLES[style]
  const { open, rooms, rng } = layoutDungeon(seed, level)
  const at = (/** @type {number} */ cx, /** @type {number} */ cy) =>
    (cx >= 0 && cy >= 0 && cx < GRID && cy < GRID ? open[cy * GRID + cx] : 0)
  /** @type {{ x: number, z: number }[]} */
  const walls = []
  /** @type {{ x: number, z: number, worn: number }[]} */
  const flags = []
  /** @type {import('../furniture.js').Item[]} */
  const items = []

  for (let cy = 0; cy < GRID; cy++) {
    for (let cx = 0; cx < GRID; cx++) {
      let edge = false

      for (let dy = -1; dy <= 1; dy++) {
        for (let dx = -1; dx <= 1; dx++) {
          edge ||= at(cx + dx, cy + dy) === 1
        }
      }

      if (at(cx, cy) && look.masonry) {
        // A built floor is laid in flagstones, four to a cell, no two quite one color.
        for (const [sx, sz] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) {
          flags.push({
            x: cellToMeters(cx) + sx * CELL / 4,
            z: cellToMeters(cy) + sz * CELL / 4,
            worn: FLAG_DARKEST
              + FLAG_RANGE * (hashInts(cx * 2 + sx, cy * 2 + sz, seed) / HASH_RANGE),
          })
        }
      }

      // Rock is only built where it can be seen: beside open floor.
      if (!at(cx, cy) && edge) {
        walls.push({ x: cellToMeters(cx), z: cellToMeters(cy) })
      }
    }
  }

  const center = (/** @type {{ x: number, y: number, w: number, h: number }} */ room) => ({
    x: cellToMeters(room.x + Math.floor(room.w / 2)),
    z: cellToMeters(room.y + Math.floor(room.h / 2)),
  })
  const wayIn = center(rooms[0])
  const wayDown = center(rooms[rooms.length - 1])
  /** @type {import('../interior.js').Door[]} */
  const doors = [{
    x: wayIn.x, z: wayIn.z, r: WAY_REACH, to: null, label: level === 1 ? 'climb out' : 'go back up',
  }]

  if (level < DEPTH) {
    doors.push({
      x: wayDown.x,
      z: wayDown.z,
      r: WAY_REACH,
      to: `dungeon:${style}:${seed}:${level + 1}`,
      label: 'descend',
    })
  }
  else {
    items.push(chest(wayDown.x, wayDown.z))
  }

  rooms.forEach((room, index) => {
    const torchAt = room.x + Math.floor(rng() * room.w)

    if (!at(torchAt, room.y - 1)) {
      items.push(sconce(
        cellToMeters(torchAt),
        cellToMeters(room.y) - CELL / 2,
        FACING.south,
        index % 2 === 0,
      ))
    }

    const pieces = index === 0 || index === rooms.length - 1 ? 1 : 1 + Math.floor(rng() * 3)

    for (let piece = 0; piece < pieces; piece++) {
      const cx = room.x + Math.floor(rng() * room.w)
      const cy = room.y + Math.floor(rng() * room.h)
      const spot = {
        x: cellToMeters(cx) + (rng() - 0.5) * 2,
        z: cellToMeters(cy) + (rng() - 0.5) * 2,
      }
      const clear = [wayIn, wayDown].every((way) =>
        Math.hypot(way.x - spot.x, way.z - spot.z) > WAY_CLEAR)

      if (clear) {
        items.push(look.dress[Math.floor(rng() * look.dress.length)](spot.x, spot.z))
      }
    }
  })

  // Water stands in the low places of a cave and catches the lantern.
  const pools = look.masonry
    ? []
    : rooms.map((room) => {
      const spot = center(room)
      const x = spot.x + (rng() - 0.5) * 3
      const z = spot.z + 1.6 + rng()
      const wide = 0.7 + rng() * 1.1

      return { x, z, wide, long: 0.5 + rng() * 0.8 }
    })
  const colliders = items.flatMap((item) => (item.collider ? [item.collider] : []))
  const solid = (/** @type {number} */ x, /** @type {number} */ z) =>
    !at(metersToCell(x), metersToCell(z))

  return {
    title: `${look.name}, level ${level}`,
    look,
    open,
    rooms,
    walls,
    flags,
    wayIn,
    wayDown,
    doors,
    /** The stair at the way up: each step's middle and its height, in meters. */
    steps: Array.from({ length: STEPS }, (_, step) => ({
      x: wayIn.x, y: 0.15 * (step + 1), z: wayIn.z - 0.6 - step * 0.5, h: 0.3 * (step + 1),
    })),
    /** True where the way down is a pit; on the deepest level a chest stands there. */
    pit: level < DEPTH,
    items,
    pools,
    /** The flames that cast light. */
    lights: items.flatMap((item) => (item.light ? [item.light] : [])).slice(0, LIT_FLAMES),
    /** Where daylight falls down the way in, on the first level only. */
    daylight: level === 1 ? { x: wayIn.x, y: 3.6, z: wayIn.z - 1 } : null,
    spawn: { x: wayIn.x, z: wayIn.z + ENTRY },
    dens: rooms.map(center),
    verminSeed: seed * 31 + level,
    solid,
    blocked: (/** @type {number} */ x, /** @type {number} */ z) =>
      [[-AVATAR_RADIUS, -AVATAR_RADIUS], [AVATAR_RADIUS, -AVATAR_RADIUS],
        [-AVATAR_RADIUS, AVATAR_RADIUS], [AVATAR_RADIUS, AVATAR_RADIUS]]
        .some(([dx, dz]) => solid(x + dx, z + dz))
      || colliders.some((c) =>
        Math.abs(x - c.x) < c.hw + AVATAR_RADIUS && Math.abs(z - c.z) < c.hd + AVATAR_RADIUS),
    clearanceAt: (/** @type {number} */ x, /** @type {number} */ z) =>
      (solid(x, z) ? WALL_HEIGHT + OVER_WALL : CAMERA_FLOOR),
  }
}
