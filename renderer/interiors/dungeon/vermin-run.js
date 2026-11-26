// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rules can be tested there.
import { mulberry32 } from '../../../shared/rng.mjs'
import { frameLength } from '../../frame-step.js'

/** The share of chambers that have bats, and the share that have a rat. */
const BAT_DENS = 0.6
const RAT_DENS = 0.7

/** How fast a rat runs, in meters per second. */
const RAT_PACE = 2.2

/** How fast a bat's wings beat, in radians a second, and how far they swing, in radians. */
const WINGBEAT = 19
const WING_SWING = 0.9

/**
 * @typedef {object} Bat
 * @property {{ x: number, z: number }} den - The middle of its chamber, in meters.
 * @property {number} lane - How wide a circle it flies, in meters.
 * @property {number} height - How high it flies, in meters.
 * @property {number} pace - How fast it circles, in radians a second.
 * @property {number} at - Where on the circle it started, in radians.
 * @property {number} x - Where it is, in meters.
 * @property {number} y - Where it is, in meters.
 * @property {number} z - Where it is, in meters.
 * @property {number} turn - Which way it faces, in radians about the vertical axis.
 * @property {number} flap - How far its right wing is raised, in radians; the left is
 *   the same the other way.
 */

/**
 * @typedef {object} Rat
 * @property {{ x: number, z: number }} den - The middle of its chamber, in meters.
 * @property {number} x - Where it is, in meters.
 * @property {number} z - Where it is, in meters.
 * @property {number} turn - Which way it faces, in radians about the vertical axis.
 * @property {number} rest - How long it still sits where it is, in seconds.
 */

/**
 * Decides what the small things that live in a dungeon level do: bats that circle under
 * the roof of each chamber, and rats that scurry along the floor and stop to sniff.
 *
 * @param {{ x: number, z: number }[]} dens - Middles of the chambers, in meters.
 * @param {(x: number, z: number) => boolean} blocked - True where nothing can go.
 * @param {number} seed - The level's seed.
 * @param {() => number} [random] - Gives a number from 0 up to 1 each time it is called:
 *   what decides when a rat turns and how long it sits.
 * @returns {{ bats: Bat[], rats: Rat[], update: (lasted: number) => void }} The bats and
 *   rats as they are now. Call `update` each frame with how long the frame lasted, in
 *   seconds (taken as `frameLength` takes it).
 */
export function createVerminRun(dens, blocked, seed, random = Math.random) {
  const rng = mulberry32(seed)
  /** @type {Bat[]} */
  const bats = dens.filter(() => rng() < BAT_DENS).flatMap((den) =>
    Array.from({ length: 2 + Math.floor(rng() * 3) }, () => ({
      den,
      lane: 1.2 + rng() * 2.4,
      height: 2.6 + rng() * 1.2,
      pace: 1.4 + rng(),
      at: rng() * 6,
      x: den.x,
      y: 0,
      z: den.z,
      turn: 0,
      flap: 0,
    })))
  /** @type {Rat[]} */
  const rats = dens.filter(() => rng() < RAT_DENS).map((den) =>
    ({ den, x: den.x, z: den.z, turn: rng() * 6, rest: rng() * 3 }))

  // Time as the frames have counted it, in seconds: it stops while the picture does.
  let seconds = 0

  return {
    bats,
    rats,
    update: (lasted) => {
      const dt = frameLength(lasted)

      seconds += dt

      for (const bat of bats) {
        const angle = bat.at + seconds * bat.pace

        bat.x = bat.den.x + Math.cos(angle) * bat.lane
        bat.y = bat.height + Math.sin(angle * 2.3) * 0.3
        bat.z = bat.den.z + Math.sin(angle) * bat.lane
        bat.turn = -angle
        bat.flap = Math.sin(seconds * WINGBEAT + bat.at) * WING_SWING
      }

      for (const rat of rats) {
        if (rat.rest > 0) {
          rat.rest -= dt
          continue
        }

        const x = rat.x + Math.sin(rat.turn) * RAT_PACE * dt
        const z = rat.z + Math.cos(rat.turn) * RAT_PACE * dt

        if (blocked(x, z) || random() < dt * 0.4) {
          rat.turn = Math.atan2(rat.den.x - rat.x, rat.den.z - rat.z) + (random() - 0.5) * 2.4
          rat.rest = random() < 0.5 ? 0.4 + random() * 2 : 0
        }
        else {
          rat.x = x
          rat.z = z
        }
      }
    },
  }
}
