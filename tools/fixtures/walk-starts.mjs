// @ts-check

import { MAX_CLIMB } from '../../renderer/avatar.js'
import { createWorldSampler } from '../../shared/world-sampler.mjs'
import { runWalks } from './walk-script.mjs'

/**
 * How the scripted walks over the real world find where to begin: by what the ground
 * there is, not by a tile written down, so the next survey of the world does not leave a
 * walk on the wrong ground. Each finder lists the places that pass its rule in a fixed
 * order; the walk is tried from each in turn and the first from which it does what it
 * is for is kept. A walk that does what it is for from none of them stops the fixture.
 */

/** Tiles between the places a finder looks at, along each axis. */
const LOOK_EVERY = 7

/** The most places a walk is tried from before the fixture is stopped. */
const MOST_TRIES = 60

/** Ground a walk on level ground starts on: open country. */
const OPEN = new Set(['grass', 'scrub', 'savanna', 'tundra', 'desert'])

/** How level is level, in meters of rise over the whole way looked along. */
const LEVEL_WITHIN = 1.5

/** The least a start stands above the sea, in meters: dry and out of the tide. */
const DRY_BY = 0.6

/** The share of the walk grid's blocked value from which ground is shut, as collision has it. */
const BLOCKED_FROM = 0.5

/** Steps along a way, in tiles, at which the ground is looked at. */
const STEP = 0.25

/**
 * @typedef {object} Look
 * @property {number} width - The map's width, in tiles.
 * @property {number} height - The map's height, in tiles.
 * @property {number} tileMeters - Side of a tile, in meters.
 * @property {(x: number, y: number) => string} terrain - What the ground is.
 * @property {(x: number, y: number) => number} meters - Its height above the sea.
 * @property {(x: number, y: number) => boolean} blocked - True where none may walk.
 * @property {(x0: number, y0: number, dx: number, dy: number, tiles: number,
 *   ok: (x: number, y: number) => boolean) => boolean} along - True if every step of a
 *   way passes.
 * @property {(x: number, y: number) => boolean} open - Dry open country, not blocked.
 * @property {(x: number, y: number) => boolean} walkable - Dry ground of any kind, not
 *   blocked: snow and forest too.
 * @property {(test: (x: number, y: number) => boolean, from?: number[],
 *   every?: number) => number[][]} places - Every place on the map's lattice, `every`
 *   tiles apart, that passes, nearest `from` first.
 */

/**
 * @param {import('../../shared/world-loader.mjs').World} world - The world.
 * @returns {Look} What the finders ask of the ground.
 */
export function lookAt(world) {
  const sampler = createWorldSampler(world)
  const { manifest } = world
  const ts = manifest.tileSizeMeters
  const terrain = (/** @type {number} */ x, /** @type {number} */ y) =>
    manifest.terrains[sampler.terrainAt(x, y)].id
  const meters = (/** @type {number} */ x, /** @type {number} */ y) =>
    (sampler.heightAt(x, y) - manifest.seaLevel) * ts
  const blocked = (/** @type {number} */ x, /** @type {number} */ y) =>
    sampler.blockedAt(x, y) >= BLOCKED_FROM
  /** @type {Look['along']} */
  const along = (x0, y0, dx, dy, tiles, ok) => {
    for (let t = 0; t <= tiles; t += STEP) {
      if (!ok(x0 + dx * t, y0 + dy * t)) {
        return false
      }
    }

    return true
  }
  const open = (/** @type {number} */ x, /** @type {number} */ y) =>
    OPEN.has(terrain(x, y)) && meters(x, y) > DRY_BY && !blocked(x, y)
  const dryGround = (/** @type {number} */ x, /** @type {number} */ y) =>
    meters(x, y) > DRY_BY && !blocked(x, y)

  return {
    width: manifest.widthTiles,
    height: manifest.heightTiles,
    tileMeters: ts,
    terrain,
    meters,
    blocked,
    along,
    open,
    walkable: (x, y) => dryGround(x, y),
    places(test, from = [0, 0], every = LOOK_EVERY) {
      const found = []

      for (let y = 0.5; y < manifest.heightTiles; y += every) {
        for (let x = 0.5; x < manifest.widthTiles; x += every) {
          if (test(x, y)) {
            found.push([x, y])
          }
        }
      }

      return found.sort((a, b) =>
        Math.hypot(a[0] - from[0], a[1] - from[1]) - Math.hypot(b[0] - from[0], b[1] - from[1]))
    },
  }
}

/** Ways along which the ground is level, flat for a walk of this many tiles. */
export const levelFor = (/** @type {Look} */ look, /** @type {number} */ tiles) =>
  (/** @type {number} */ x, /** @type {number} */ y) => {
    const base = look.meters(x, y)

    return [-1, 0, 1].every((side) => look.along(x, y + side, 1, 0, tiles, (px, py) =>
      look.open(px, py) && Math.abs(look.meters(px, py) - base) < LEVEL_WITHIN))
  }

/**
 * A slope steeper than can be climbed, east of a place within a reach, and walkable
 * ground up to it.
 *
 * @param {Look} look - The ground.
 * @param {number} reach - How far east to look, in tiles.
 * @returns {(x: number, y: number) => boolean} The test.
 */
export const steepEastWithin = (look, reach) => (x, y) => {
  if (!look.open(x, y) && look.terrain(x, y) !== 'hills') {
    return false
  }

  for (let t = STEP; t <= reach; t += STEP) {
    if (look.blocked(x + t, y) || look.meters(x + t, y) < DRY_BY) {
      return false
    }

    // Rise over run, both in meters.
    const rise = (look.meters(x + t, y) - look.meters(x + t - STEP, y)) / (STEP * look.tileMeters)

    if (rise > MAX_CLIMB) {
      return t > 1
    }
  }

  return false
}

/**
 * @param {Look} look - The ground.
 * @param {number} x - A place, in tiles.
 * @param {number} y - The place.
 * @param {number} reach - How far east to look, in tiles.
 * @returns {number} How far east the blocked ground begins, in tiles; infinity if not
 *   within the reach.
 */
export function blockedEast(look, x, y, reach) {
  for (let t = 0; t <= reach; t += STEP) {
    if (look.blocked(x + t, y)) {
      return t
    }
  }

  return Infinity
}

/**
 * @typedef {object} FoundWalk
 * @property {string} name - What the walk is.
 * @property {boolean} exact - See `WalkScript`.
 * @property {import('./walk-script.mjs').Leg[]} legs - Its stretches.
 * @property {(look: Look) => number[][]} starts - The places it may begin, in order.
 * @property {(end: import('../../renderer/avatar.js').AvatarState, seen: Set<string>,
 *   start: number[], look: Look) => boolean} proves - Whether it did what it is for, from
 *   where it began.
 */

/**
 * Settles where each walk begins: the first of its places from which it does what it is
 * for.
 *
 * @param {import('../../shared/world-loader.mjs').World} world - The world.
 * @param {FoundWalk[]} walks - The walks.
 * @returns {import('./walk-script.mjs').WalkScript[]} The walks, each with its start.
 * @throws {Error} Naming a walk that does what it is for from none of its places.
 */
export function placeWalks(world, walks) {
  const look = lookAt(world)

  return walks.map((walk) => {
    const starts = walk.starts(look).slice(0, MOST_TRIES)

    for (const start of starts) {
      /** @type {import('./walk-script.mjs').WalkScript} */
      const script = {
        name: walk.name,
        exact: walk.exact,
        legs: walk.legs,
        start: /** @type {[number, number]} */ (start),
        proves: (end, seen) => walk.proves(end, seen, start, look),
      }

      try {
        runWalks(world, [script])

        return script
      }
      catch (error) {
        if (!String(error).includes('did not do what it is for')) {
          throw error
        }
      }
    }

    throw new Error(`the walk "${walk.name}" does what it is for from none of the `
      + `${starts.length} places its rule found; look at the world, or the rule`)
  })
}
