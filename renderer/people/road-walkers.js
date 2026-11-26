// @ts-check

// The plain rule of the travellers on the roads: where one appears and what they wear,
// how they follow a road, stop when hailed, camp at nightfall and sleep by a fire, how a
// pack mule follows on its lead, and when a traveller is gone. `travellers.js` draws
// them. Imported by relative paths, so that this file loads under Node and the rule can
// be tested there. `native/rules/src/people/travellers/` is the same rule in Rust.
import { mulberry32 } from '../../shared/rng.mjs'
import { nearestWrappedDelta } from '../../shared/wrap.mjs'
import { facing } from '../facing.js'
import { frameLength } from '../frame-step.js'
import { muleSwing } from '../wildlife/grazer-gait.js'
import {
  fireFed, fireFlare, fireHeard, fireLight, firePlace, flameSize,
} from './campfire-burn.js'

/** Most travellers on the roads near the avatar at once. */
export const COMPANY = 7

/** How far from the avatar travellers are looked for and kept, in tiles. */
const HORIZON = 46

/** How many travellers stay out on the roads through the night, camped by a fire. */
export const CAMPERS = 3

/** How close the avatar must come to a traveller to speak to them, in meters. */
const HAIL = 2.4

/** How long a pack mule's lead is, in meters. */
const LEAD = 2.2

/** What travellers wear: each tunic and cloak is one of these. The hose is always the same. */
export const CLOAKS = Object.freeze([
  '#5a4a3a', '#4a5a4a', '#6a5a3a', '#3f4f6a', '#7a4a3a', '#55504a',
])
export const HOSE = '#4a3f34'

/** A traveller's hair: dark, or grey. */
export const HAIR = Object.freeze(['#2a2018', '#8a8a8a'])

/** Terrains a traveller walks on. */
const WAYS = Object.freeze(['road', 'bridge'])

/** The tiles round a tile, by how far east and south: the four beside it, then the corners. */
const NEIGHBOURS = Object.freeze(
  [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]],
)

/** Seed of where travellers appear, what they wear and which way they turn. */
const SEED = 246810

/** With more daylight than this, 0–1, the roads fill to `COMPANY`; with less, to `CAMPERS`. */
const BUSY_FROM = 0.4

/** How long between looks for a new traveller, in seconds, and how many tiles a look tries. */
const LOOKOUT = 1.5
const TRIES = 60

/** A traveller appears no nearer the avatar than this, in tiles. */
const OUT_OF_SIGHT = 12

/** The chances that a traveller is dark-haired, wears a hood and not a straw hat, leads a mule. */
const DARK_HAIRED = 0.5
const HOODED = 0.6
const WITH_MULE = 0.4

/** A traveller's girth and height, as shares of the usual: the least, and how much more. */
const GIRTH = Object.freeze([0.9, 0.25])
const HEIGHT = Object.freeze([0.9, 0.15])

/** A traveller's pace, in meters per second: the slowest, and how much faster. */
const PACE = Object.freeze([1.2, 0.5])

/** A traveller is dropped once this many times `HORIZON` from the avatar. */
const LEFT_BEHIND = 1.4

/** Below this much daylight travellers camp; below `INDOORS` those with no fire go in. */
const NIGHTFALL = 0.3
const INDOORS = 0.25

/** A traveller within this of the middle of the tile it makes for, in tiles, has arrived. */
const ARRIVED = 0.05

/** With more than this much of everyone abed, 0–1, a camper is asleep. */
const SMALL_HOURS = 0.5

/** How far a sleeper is lifted off the ground it lies on, in meters. */
export const ASLEEP_LIFT = 0.2

/** How far a sleeper lies back, in radians: a quarter turn, flat on the ground. */
export const ASLEEP_LEAN = -Math.PI / 2

/** A mule nearer its master than this, in tiles, keeps the heading it had. */
const MULE_STILL = 1e-5

/** How far a mule's stride runs on for each meter it is pulled, in radians. */
const MULE_STRIDE = 4

/**
 * @typedef {object} Look
 * @property {string} tunic - Color of the tunic.
 * @property {string} cloak - Color of the cloak.
 * @property {string} hose - Color of the hose.
 * @property {string} hair - Color of the hair.
 * @property {'hood' | 'straw'} hat - What is worn on the head.
 * @property {number} girth - How stout, as a share of the usual.
 * @property {number} height - How tall, as a share of the usual.
 */

/**
 * @typedef {object} Mule
 * @property {number} x - Where it is, in tiles east.
 * @property {number} y - Where it is, in tiles south.
 * @property {number} stride - How far through its stride it is, in radians.
 * @property {number} turn - Which way it faces, in radians.
 * @property {number} px - Where it shows, in meters east.
 * @property {number} py - The height of the ground under it, in meters.
 * @property {number} pz - Where it shows, in meters south.
 * @property {number} swing - How far its legs swing each way, in radians.
 */

/**
 * @typedef {object} Fire
 * @property {boolean} burning - True while the fire burns: from nightfall till morning.
 * @property {number} x - Where it burns, in meters east.
 * @property {number} y - The height of the ground under it, in meters.
 * @property {number} z - Where it burns, in meters south.
 * @property {number} light - How bright its light is, in three.js's units.
 * @property {number[]} flame - The flame's size, as shares of the model's.
 */

/**
 * @typedef {object} Walker
 * @property {number} id - The traveller's number, counted from 0, never used twice.
 * @property {Look} look - What they look like.
 * @property {Mule | null} mule - The pack mule they lead, if any.
 * @property {Fire | null} fire - Their campfire, once they have camped.
 * @property {number} x - Where they are, in tiles east.
 * @property {number} y - Where they are, in tiles south.
 * @property {number[]} from - The tile they last left.
 * @property {number[]} to - The tile they make for.
 * @property {number} pace - How fast they walk, in meters per second.
 * @property {number} turn - Which way they face, in radians.
 * @property {number} px - Where they show, in meters east: the copy nearest the avatar.
 * @property {number} py - The height of the ground under them, in meters.
 * @property {number} pz - Where they show, in meters south.
 * @property {number} speed - How fast their legs go, in meters per second: 0 standing.
 * @property {boolean} seated - True while they are camped by their fire.
 * @property {boolean} asleep - True while they lie asleep by it, feet to the fire.
 */

/**
 * Puts travellers on the roads.
 *
 * A traveller stands on a road tile, picks a neighbouring road tile other than the one
 * it just left, and walks to it. Repeating that carries it along the road, through its
 * bends and over its bridges, turning back only at a dead end. Travellers appear on roads
 * near the avatar and are dropped once left far behind. Some lead a loaded pack mule.
 * At nightfall most go in, and the few still out sit down beside a campfire, sleep by it
 * through the small hours and are up before dawn.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {(x: number, y: number) => number} groundAt - Height to stand at, in tiles.
 * @returns {{ update: (dt: number, x: number, y: number, day: number, abed: number,
 *   fall: number) => Walker[], near: (x: number, y: number) =>
 *   { x: number, y: number } | undefined, fireside: (x: number, y: number) => number }}
 *   Call `update` each frame with the frame time, the avatar's position in tiles, how
 *   much daylight there is, how much of everyone is abed and how hard it is falling,
 *   each 0–1: it gives the travellers on the roads, oldest first. `near` gives the
 *   traveller within speaking distance of a point, in tiles, if there is one awake.
 *   `fireside` says how loud the nearest campfire is from a point, 0–1.
 */
export function createRoadWalkers(manifest, sampler, groundAt) {
  const { tileSizeMeters: ts, widthTiles, heightTiles } = manifest
  const ways = new Set(WAYS.map((id) =>
    manifest.terrains.findIndex((/** @type {any} */ terrain) => terrain.id === id)))
  const rng = mulberry32(SEED)
  // A tile is a road when the terrain at its middle is one, as the sampler reads it.
  const onRoad = (/** @type {number} */ x, /** @type {number} */ y) =>
    ways.has(sampler.terrainAt(x + 0.5, y + 0.5))
  const awayFrom = (/** @type {{ x: number, y: number }} */ walker, /** @type {number} */ x,
    /** @type {number} */ y) => Math.hypot(
    nearestWrappedDelta(walker.x, x, widthTiles), nearestWrappedDelta(walker.y, y, heightTiles),
  )
  /** @type {Walker[]} */
  const walkers = []
  let search = 0
  let met = 0
  // Time as the frames have counted it, in seconds: it stops while the picture does.
  let seconds = 0

  const inHail = (/** @type {number} */ x, /** @type {number} */ y) =>
    walkers.find((walker) => awayFrom(walker, x, y) < HAIL / ts)

  /** Looks for a road tile out of the avatar's sight for one more traveller to appear on. */
  const lookOut = (/** @type {number} */ x, /** @type {number} */ y) => {
    for (let tries = 0; tries < TRIES; tries++) {
      const tx = Math.floor(x + (rng() * 2 - 1) * HORIZON)
      const ty = Math.floor(y + (rng() * 2 - 1) * HORIZON)

      if (onRoad(tx, ty) && Math.hypot(tx - x, ty - y) > OUT_OF_SIGHT) {
        /** @type {Look} */
        const look = {
          tunic: CLOAKS[Math.floor(rng() * CLOAKS.length)],
          cloak: CLOAKS[Math.floor(rng() * CLOAKS.length)],
          hose: HOSE,
          hair: rng() < DARK_HAIRED ? HAIR[0] : HAIR[1],
          hat: rng() < HOODED ? 'hood' : 'straw',
          girth: GIRTH[0] + GIRTH[1] * rng(),
          height: HEIGHT[0] + HEIGHT[1] * rng(),
        }
        const mule = rng() < WITH_MULE
          ? { x: tx + 0.5, y: ty + 0.5, stride: 0, turn: 0, px: 0, py: 0, pz: 0, swing: 0 }
          : null

        walkers.push({
          id: met++, look, mule, fire: null, x: tx + 0.5, y: ty + 0.5, from: [tx, ty],
          to: [tx, ty], pace: PACE[0] + rng() * PACE[1], turn: 0, px: 0, py: 0, pz: 0, speed: 0,
          seated: false, asleep: false,
        })

        return
      }
    }
  }

  /** The mule plods along on its lead behind its master, cutting the corners they turn. */
  const lead = (/** @type {Walker} */ walker, /** @type {Mule} */ mule, /** @type {number} */ x,
    /** @type {number} */ y) => {
    const lag = Math.hypot(walker.x - mule.x, walker.y - mule.y)
    const pull = Math.max(0, lag - LEAD / ts)

    if (lag > MULE_STILL) {
      mule.turn = facing(walker.x - mule.x, walker.y - mule.y)
      mule.x += (walker.x - mule.x) / lag * pull
      mule.y += (walker.y - mule.y) / lag * pull
    }

    mule.stride += pull * ts * MULE_STRIDE
    mule.px = (x + nearestWrappedDelta(mule.x, x, widthTiles)) * ts
    mule.py = groundAt(mule.x, mule.y) * ts
    mule.pz = (y + nearestWrappedDelta(mule.y, y, heightTiles)) * ts
    mule.swing = muleSwing(pull)
  }

  /** Moves one traveller on by a frame. */
  const step = (/** @type {Walker} */ walker, /** @type {number} */ dt,
    /** @type {number} */ x, /** @type {number} */ y, /** @type {boolean} */ camped,
    /** @type {number} */ abed, /** @type {number} */ fall) => {
    const dx = walker.to[0] + 0.5 - walker.x
    const dy = walker.to[1] + 0.5 - walker.y
    const far = Math.hypot(dx, dy)
    // Someone hailed on the road stops and turns to the one who hailed them.
    const hailed = !camped && inHail(x, y) === walker

    if (hailed) {
      walker.turn = facing(
        nearestWrappedDelta(x, walker.x, widthTiles), nearestWrappedDelta(y, walker.y, heightTiles),
      )
    }

    // A camped traveller stays where it sat down.
    if (!camped && !hailed && far < ARRIVED) {
      const onward = NEIGHBOURS
        .map(([ox, oy]) => [walker.to[0] + ox, walker.to[1] + oy])
        .filter(([nx, ny]) => onRoad(nx, ny) && (nx !== walker.from[0] || ny !== walker.from[1]))

      walker.from = walker.to
      walker.to = onward.length > 0 ? onward[Math.floor(rng() * onward.length)] : walker.from
    }
    else if (!camped && !hailed) {
      const stride = Math.min(far, walker.pace * dt / ts)

      walker.x += dx / far * stride
      walker.y += dy / far * stride
      walker.turn = facing(dx, dy)
    }

    walker.px = (x + nearestWrappedDelta(walker.x, x, widthTiles)) * ts
    walker.py = groundAt(walker.x, walker.y) * ts
    walker.pz = (y + nearestWrappedDelta(walker.y, y, heightTiles)) * ts
    walker.seated = camped && Boolean(walker.fire)
    // In the small hours a camper is stretched out asleep, feet to the fire.
    walker.asleep = walker.seated && abed > SMALL_HOURS
    walker.speed = far < ARRIVED || camped || hailed ? 0 : walker.pace

    if (walker.fire) {
      // The fire flares to its owner's own number, which stays theirs: their place among
      // the travellers changes whenever one ahead of them is gone.
      const flare = fireFlare(seconds, walker.id)
      // A fire is built up in the evening, burns down to embers while its owner sleeps,
      // and gutters in the rain.
      const fed = fireFed(abed, fall)
      const [fx, fz] = firePlace(walker.px, walker.pz, walker.turn)

      Object.assign(walker.fire, {
        burning: camped, x: fx, y: walker.py, z: fz, light: fireLight(flare, fed),
        flame: flameSize(flare, fed),
      })
    }

    if (walker.mule) {
      lead(walker, walker.mule, x, y)
    }
  }

  const update = (/** @type {number} */ length, /** @type {number} */ x,
    /** @type {number} */ y, /** @type {number} */ day, /** @type {number} */ abed,
    /** @type {number} */ fall) => {
    const dt = frameLength(length)

    seconds += dt

    search -= dt

    // By day the roads fill up. After dark only a few are still out, and those have
    // stopped for the night.
    if (search <= 0 && walkers.length < (day > BUSY_FROM ? COMPANY : CAMPERS)) {
      search = LOOKOUT
      lookOut(x, y)
    }

    for (let i = walkers.length - 1; i >= 0; i--) {
      const walker = walkers[i]
      const gone = awayFrom(walker, x, y) > HORIZON * LEFT_BEHIND
      const camped = day < NIGHTFALL

      // Night on the road: a traveller sits down by a fire until morning. Only a few
      // fires burn at once; anyone else still walking at dark goes in.
      if (camped && !walker.fire && walkers.filter((other) => other.fire).length < CAMPERS) {
        walker.fire = { burning: true, x: 0, y: 0, z: 0, light: 0, flame: [0, 0, 0] }
      }

      if (gone || (day < INDOORS && !walker.fire)) {
        walkers.splice(i, 1)
        continue
      }

      step(walker, dt, x, y, camped, abed, fall)
    }

    return walkers
  }

  return {
    update,
    fireside: (x, y) => walkers.reduce((loudest, walker) => (walker.fire?.burning
      ? Math.max(loudest, fireHeard(awayFrom(walker, x, y) * ts))
      : loudest), 0),
    near: (x, y) => {
      const walker = inHail(x, y)

      // Someone asleep by their fire is left to sleep.
      return walker && !walker.asleep ? { x: walker.x, y: walker.y } : undefined
    },
  }
}
