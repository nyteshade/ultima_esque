// @ts-check

// The plain rule of one grazing animal of a herd: how it wanders, grazes, bolts and beds
// down in a frame, and how it is carried a whole map with all it knows. `herd-range.js`
// settles the herds and says which are alive. Imported by relative paths, so that this
// file loads under Node and the rule can be tested there.
// `native/rules/src/wildlife/herds/animal.rs` is the same rule in Rust.
import { isDryGround } from '../dry-ground.js'
import { facing } from '../facing.js'
import { frameLength } from '../frame-step.js'
import { grazerNeck } from './grazer-gait.js'

/** How far a herd strays from its home, in meters. */
export const ROAM = 22

/** How close the avatar may come before an animal bolts, in meters. */
const SHY = 9

/** How far an animal's body sinks when it lies down, in meters. */
const LYING_DROP = 0.5

/** Ground this blocked or more, 0–1, is no home for a herd and no way for an animal. */
export const BLOCKED_FROM = 0.5

/** An animal this close to the avatar, in meters, is on top of it and has no way to bolt. */
const TOO_CLOSE = 0.01

/** A startled animal runs this many times `SHY` away, and stays alarmed this long, in seconds. */
const BOLT_REACH = 1.8
const ALARM = 2.5

/** Below this much daylight, 0–1, the herd beds down. */
const BEDTIME = 0.25

/** An animal takes a second to lie down and gets up this many times as fast. */
const RISING = 2.5

/** An animal within this of where it is going, in meters, has arrived. */
const ARRIVED = 0.5

/** How fast an animal bolts and how fast it ambles, in meters per second. */
const BOLT = 5.2
const AMBLE = 0.9

/** An animal that meets water or a wall waits this long, in seconds, then picks again. */
const BALKED = 0.01

/** How fast the stride runs, in radians per second, at a bolt and at an amble. */
const BOLT_STRIDE = 13
const AMBLE_STRIDE = 5

/** An animal that has grazed its fill rests this many seconds, plus up to `REST_RANGE`. */
const SHORTEST_REST = 4
const REST_RANGE = 14

/**
 * One grazing animal of a herd.
 *
 * @typedef {object} Animal
 * @property {number} size - How large it is, as a share of a cow.
 * @property {number} x - Where it is, in meters east.
 * @property {number} z - Where it is, in meters south.
 * @property {number} goalX - Where it is going, in meters east.
 * @property {number} goalZ - Where it is going, in meters south.
 * @property {number} rest - How much longer it grazes where it is, in seconds.
 * @property {number} stride - How far through its stride it is, in radians.
 * @property {number} homeX - The herd's home, in meters east.
 * @property {number} homeZ - The herd's home, in meters south.
 * @property {number} alarm - How much longer it is alarmed, in seconds.
 * @property {number} down - How far it has lain down, 0–1.
 * @property {number} heading - Which way it faces, in radians: 0 is south.
 * @property {number} neck - How far its neck is lowered, in radians.
 * @property {boolean} walking - True while it is walking.
 * @property {number} y - Its height, in meters, as last shown.
 */

/**
 * Moves one animal on by a frame.
 *
 * Each animal wanders near the herd's home, stops to graze with its head down, and walks
 * on. Grazing animals are shy: one that finds the avatar close bolts directly away and
 * settles again once it has put some ground between them. At night the herd beds down
 * where it stands, and only a fright gets it up.
 *
 * @param {Animal} animal - The animal. It is changed.
 * @param {number} length - The frame's length, in seconds, taken as `frameLength` has it.
 * @param {number} ax - Where the avatar is, in meters east.
 * @param {number} az - Where the avatar is, in meters south.
 * @param {number} day - How much daylight there is, 0–1.
 * @param {import('../../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {{ tileSizeMeters: number, seaLevel: number }} manifest - The world manifest, for
 *   the side of a tile, in meters, and the height of mean sea level, in tiles.
 * @param {() => number} random - A source of numbers from 0 up to but not 1.
 */
export function stepAnimal(animal, length, ax, az, day, sampler, manifest, random) {
  const { tileSizeMeters: ts, seaLevel } = manifest
  const dt = frameLength(length)
  const toX = ax - animal.x
  const toZ = az - animal.z
  const close = Math.hypot(toX, toZ)

  if (close < SHY && close > TOO_CLOSE) {
    animal.goalX = animal.x - toX / close * SHY * BOLT_REACH
    animal.goalZ = animal.z - toZ / close * SHY * BOLT_REACH
    animal.rest = 0
    animal.alarm = ALARM
  }

  animal.alarm = Math.max(0, animal.alarm - dt)

  const dx = animal.goalX - animal.x
  const dz = animal.goalZ - animal.z
  const far = Math.hypot(dx, dz)
  // At night the herd beds down where it stands, and only a fright gets it up.
  const bedded = day < BEDTIME && animal.alarm <= 0

  animal.down = Math.min(1, Math.max(0, animal.down + (bedded ? dt : -dt * RISING)))

  const walking = animal.rest <= 0 && far > ARRIVED && animal.down <= 0
  const pace = animal.alarm > 0 ? BOLT : AMBLE

  if (walking) {
    const nx = animal.x + dx / far * pace * dt
    const nz = animal.z + dz / far * pace * dt

    // Dry is measured from the sea's own level, and clear of all the sea is ever drawn at.
    const dry = isDryGround(sampler.heightAt(nx / ts, nz / ts), seaLevel, ts)

    if (dry && sampler.blockedAt(nx / ts, nz / ts) < BLOCKED_FROM) {
      animal.x = nx
      animal.z = nz
      animal.heading = facing(dx, dz)
    }
    else {
      animal.rest = BALKED
    }

    animal.stride += dt * (animal.alarm > 0 ? BOLT_STRIDE : AMBLE_STRIDE)
  }
  else if (animal.rest > 0) {
    animal.rest -= dt
  }
  else {
    const turn = random() * Math.PI * 2

    animal.goalX = animal.homeX + Math.cos(turn) * random() * ROAM
    animal.goalZ = animal.homeZ + Math.sin(turn) * random() * ROAM
    animal.rest = SHORTEST_REST + random() * REST_RANGE
  }

  animal.walking = walking
  animal.y = sampler.heightAt(animal.x / ts, animal.z / ts) * ts - LYING_DROP * animal.down
  animal.neck = grazerNeck(animal.neck, walking, animal.down, dt)
}

/**
 * Carries an animal east and south with everything it knows: where it is, where it is
 * going and where its herd's home is.
 *
 * @param {Animal} animal - The animal. It is changed.
 * @param {number} east - How far east, in meters.
 * @param {number} south - How far south, in meters.
 */
export function carryAnimal(animal, east, south) {
  animal.x += east
  animal.goalX += east
  animal.homeX += east
  animal.z += south
  animal.goalZ += south
  animal.homeZ += south
}
