// @ts-check

// The plain rule of the rabbits in the grass round the avatar: where one is found, when
// it is out, how it nibbles, shuffles and bolts. `rabbits.js` draws them. Imports nothing
// from the page, so this file loads under Node and the rule can be tested there.
// `native/rules/src/wildlife/rabbits/` is the same rule in Rust.
import { nearestCopy } from '../../shared/wrap.mjs'
import { isDryGround } from '../dry-ground.js'
import { facing } from '../facing.js'
import { frameLength } from '../frame-step.js'
import { waveNumberFitting } from '../map-repeat.js'
import { terrainIdAt } from '../terrain-id-at.js'

/** How many rabbits are kept near the avatar. */
export const WARREN = 7

/** How near the avatar may come before a rabbit runs, in meters. */
const NERVE = 7

/** How far off a rabbit is given up and found again somewhere nearer, in meters. */
const LOST = 60

/** Country where rabbits live. */
export const RABBIT_HOME = Object.freeze([
  'grass', 'scrub', 'farmland', 'hills', 'savanna', 'forest', 'tundra', 'snow',
])

/** Country where the hares are white, to be lost against the snow. */
export const WHITE_COUNTRY = Object.freeze(['tundra', 'snow'])

/** Coat of a hare of the snows, and the coats of the others: each takes the next in turn. */
export const WINTER_COAT = '#eceae4'
export const RABBIT_COATS = Object.freeze(['#8a7358', '#6f6252', '#a08a6a', '#5c5248'])

/** A rabbit is found this far from the avatar, in meters: this, plus up to `FOUND_RANGE`. */
const FOUND_NEAREST = 24
const FOUND_RANGE = 22

/** How willing rabbits must be to be out, 0–1, before any is seen. */
const OUT_FROM = 0.3

/**
 * How long one dash of a frightened rabbit lasts, in seconds. It runs the whole dash the
 * way it set off; one that finds the avatar still near when the dash is run sets off
 * again, away from where the avatar is by then.
 */
const FRIGHT = 1.6

/**
 * A rabbit sets off straight away from the avatar, give or take half of this, in radians.
 * The way is drawn once, as the dash begins.
 */
const BOLT_SPREAD = 0.5

/** How fast a rabbit bolts and how fast it shuffles, in meters per second. */
const BOLT = 7
const SHUFFLE = 1.1

/** A rabbit nibbles this long between shuffles, in seconds: this, plus up to `NIBBLE_RANGE`. */
const NIBBLE = 3
const NIBBLE_RANGE = 6

/** Before a shuffle a rabbit turns by up to half of this either way, in radians. */
const SHUFFLE_TURN = 2

/** A rabbit shuffles for the last this many seconds of its nibbling. */
const SHUFFLING = 0.6

/** A rabbit that meets ground it cannot cross turns this far, in radians, and tries again. */
const BALK = 1.3

/** A rabbit going faster than this, in meters per second, is running, not shuffling. */
const RUNNING_FROM = 3

/** How fast the hops come, in radians per second, at a run and at a shuffle. */
const RUN_HOPS = 11
const SHUFFLE_HOPS = 7

/** How high a hop is, in meters, at a run and at a shuffle. */
const RUN_LEAP = 0.28
const SHUFFLE_LEAP = 0.07

/** How far a rabbit tips nose-up for each meter it is off the ground, in radians. */
const TILT = 1.2

/**
 * The ears, in radians: flat along the back at a run; at rest standing at `EARS_UP`
 * and twitching by `EAR_TWITCH` each way, `EAR_PACE` radians for each second of nibbling.
 */
const EARS_FLAT = -1.2
const EARS_UP = -0.25
const EAR_TWITCH = 0.08
const EAR_PACE = 2

/**
 * Rabbits a meter apart, east to west, twitch their ears this far out of step, in
 * radians, so that no two twitch together. `waveNumberFitting` fits it to the map, so
 * that a rabbit's ears keep their rhythm whichever copy of the map it is in.
 */
const EARS_APART = 1

/**
 * One rabbit: where it is, what it is doing and how it shows.
 *
 * @typedef {object} Rabbit
 * @property {number} x - Where it is, in meters east.
 * @property {number} z - Where it is, in meters south.
 * @property {boolean} placed - True once it has ground of its own.
 * @property {number} turn - Which way it faces, in radians: 0 is south.
 * @property {number} fear - How much longer it runs from a fright, in seconds.
 * @property {number} hop - How far through its hopping it is, in radians.
 * @property {number} rest - How much longer it nibbles before its next shuffle, in seconds.
 * @property {boolean} white - True for a hare of the snows, whose coat is `WINTER_COAT`.
 * @property {boolean} visible - True while it is out to be seen.
 * @property {number} y - Its height, in meters, as last shown.
 * @property {number} leap - How far off the ground its hop has it, in meters.
 * @property {number} tilt - How far it is tipped nose-up, in radians, below zero.
 * @property {number} ears - How its ears are laid, in radians.
 */

/**
 * The ground as rabbits know it.
 *
 * @typedef {object} RabbitLand
 * @property {number} width - How far the map runs before it wraps, west to east, in meters.
 * @property {number} depth - How far it runs north to south, in meters.
 * @property {(x: number, z: number) => boolean} homely - True where a rabbit can be, at a
 *   point in meters: its own kind of country, open, and above all the sea is drawn at.
 * @property {(x: number, z: number) => boolean} white - True where hares are white.
 * @property {(x: number, z: number) => number} height - Ground height at a point, all in
 *   meters.
 */

/**
 * @param {number} index - Which rabbit of the warren, from 0.
 * @returns {Rabbit} The rabbit before it has been found ground: each starts its nibbling
 *   a second later than the last, so they do not all shuffle together.
 */
export function newRabbit(index) {
  return {
    x: 0, z: 0, placed: false, turn: 0, fear: 0, hop: 0, rest: index, white: false,
    visible: false, y: 0, leap: 0, tilt: 0, ears: EARS_UP,
  }
}

/**
 * Describes the ground as rabbits know it.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {(x: number, y: number) => boolean} blocked - True where nothing can stand, in
 *   tiles: water, walls, trees, boulders and hedges.
 * @returns {RabbitLand} The ground.
 */
export function rabbitLand(manifest, sampler, blocked) {
  const ts = manifest.tileSizeMeters

  return {
    width: manifest.widthTiles * ts,
    depth: manifest.heightTiles * ts,
    homely: (x, z) =>
      RABBIT_HOME.includes(manifest.terrains[sampler.terrainAt(x / ts, z / ts)]?.id)
      && !blocked(x / ts, z / ts)
      && isDryGround(sampler.heightAt(x / ts, z / ts), manifest.seaLevel, ts),
    white: (x, z) => WHITE_COUNTRY.includes(terrainIdAt(manifest, sampler, x / ts, z / ts)),
    height: (x, z) => sampler.heightAt(x / ts, z / ts) * ts,
  }
}

/**
 * @param {number} place - Where a rabbit is along one axis, in meters.
 * @param {number} avatar - Where the avatar is along it, in meters.
 * @param {number} map - How far the map runs along it before it wraps, in meters.
 * @returns {number} The copy of the rabbit's place nearest the avatar: its own place
 *   unless the avatar is more than half a map off, and its own place where the avatar's
 *   is not a finite number, which is near nothing.
 */
function carried(place, avatar, map) {
  const copy = nearestCopy(place, avatar, map)

  return Number.isFinite(copy) ? copy : place
}

/**
 * Moves one rabbit on by a frame.
 *
 * A rabbit sits and nibbles, shuffling a step now and then. Come too close and it bolts
 * in long hops away from you, a dash at a time, each dash straight, and sits up again
 * once a dash ends with you no longer near. One that
 * has been left behind, or has no ground of its own yet, is looked for again a little
 * way off, where it won't be seen to appear.
 *
 * @param {Rabbit} rabbit - The rabbit. It is changed.
 * @param {number} length - The frame's length, in seconds, taken as `frameLength` has it.
 * @param {number} x - Where the avatar is, in meters east, wrapped or not.
 * @param {number} z - Where the avatar is, in meters south, wrapped or not.
 * @param {number} out - How willing rabbits are to be out, 0–1.
 * @param {RabbitLand} land - The ground.
 * @param {() => number} random - A source of numbers from 0 up to but not 1.
 */
export function stepRabbit(rabbit, length, x, z, out, land, random) {
  const dt = frameLength(length)

  // The avatar may be given a whole map from where it last was: the same place. The
  // rabbit is then at the copy of its own place nearest the avatar, not lost.
  rabbit.x = carried(rabbit.x, x, land.width)
  rabbit.z = carried(rabbit.z, z, land.depth)

  const dx = rabbit.x - x
  const dz = rabbit.z - z
  const away = Math.hypot(dx, dz)

  if (!rabbit.placed || away > LOST) {
    const bearing = random() * Math.PI * 2
    const reach = FOUND_NEAREST + random() * FOUND_RANGE
    const px = x + Math.sin(bearing) * reach
    const pz = z + Math.cos(bearing) * reach

    rabbit.placed = land.homely(px, pz)

    if (rabbit.placed) {
      rabbit.x = px
      rabbit.z = pz
      rabbit.turn = random() * Math.PI * 2
      rabbit.fear = 0
      rabbit.white = land.white(px, pz)
    }

    rabbit.visible = false

    return
  }

  rabbit.visible = out > OUT_FROM

  if (!rabbit.visible) {
    return
  }

  // A dash is run the way it was begun: only a rabbit not already running draws a way.
  if (away < NERVE && !(rabbit.fear > 0)) {
    rabbit.fear = FRIGHT
    rabbit.turn = facing(dx, dz) + (random() - 0.5) * BOLT_SPREAD
  }

  let speed = 0

  if (rabbit.fear > 0) {
    rabbit.fear -= dt
    speed = BOLT
  }
  else {
    // Nibbling: mostly still, with a short shuffle to a new patch now and then.
    rabbit.rest -= dt

    if (rabbit.rest < 0) {
      rabbit.rest = NIBBLE + random() * NIBBLE_RANGE
      rabbit.turn += (random() - 0.5) * SHUFFLE_TURN
    }

    speed = rabbit.rest < SHUFFLING ? SHUFFLE : 0
  }

  const running = speed > RUNNING_FROM

  if (speed > 0) {
    const nx = rabbit.x + Math.sin(rabbit.turn) * speed * dt
    const nz = rabbit.z + Math.cos(rabbit.turn) * speed * dt

    if (land.homely(nx, nz)) {
      rabbit.x = nx
      rabbit.z = nz
      rabbit.hop += dt * (running ? RUN_HOPS : SHUFFLE_HOPS)
    }
    else {
      rabbit.turn += BALK
    }
  }
  else {
    rabbit.hop = 0
  }

  rabbit.leap = Math.abs(Math.sin(rabbit.hop)) * (running ? RUN_LEAP : SHUFFLE_LEAP)
  rabbit.y = land.height(rabbit.x, rabbit.z) + rabbit.leap
  rabbit.tilt = -rabbit.leap * TILT
  // Ears go flat along the back at a run and stand up to listen at rest.
  rabbit.ears = running
    ? EARS_FLAT
    : EARS_UP + Math.sin(
      rabbit.rest * EAR_PACE + rabbit.x * waveNumberFitting(EARS_APART, land.width),
    ) * EAR_TWITCH
}

/**
 * Puts rabbits in the grass around the avatar. Rabbits are out by day and at dusk, in
 * dry weather, and keep to open country. In the far north and south they are white.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {(x: number, y: number) => boolean} blocked - True where nothing can stand, in
 *   tiles: water, walls, trees, boulders and hedges.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1.
 * @returns {(dt: number, x: number, z: number, out: number) => Rabbit[]} Call each frame
 *   with the frame's length, the avatar's position in meters, wrapped or not, and how
 *   willing rabbits are
 *   to be out, 0–1. Gives every one of the `WARREN`, in a fixed order, as it now is.
 */
export function createRabbitWarren(manifest, sampler, blocked, random = Math.random) {
  const land = rabbitLand(manifest, sampler, blocked)
  const rabbits = Array.from({ length: WARREN }, (_, index) => newRabbit(index))

  return (dt, x, z, out) => {
    for (const rabbit of rabbits) {
      stepRabbit(rabbit, dt, x, z, out, land, random)
    }

    return rabbits
  }
}
