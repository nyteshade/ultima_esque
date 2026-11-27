// @ts-check

// The plain rule of the school of fish that swims round the camera under the sea: each
// fish's lane, depth and pace, and where it is now. `fish.js` draws them. Imported by a
// relative path, so that this file loads under Node and the rule can be tested there.
// `native/rules/src/wildlife/fish.rs` is the same rule in Rust.
import { mulberry32 } from '../../shared/rng.mjs'
import { facing, stepAcross } from '../facing.js'
import { frameLength } from '../frame-step.js'

/** How many fish swim in the school. */
export const SCHOOL = 26

/** Colors of the fish: each takes the next in turn. */
export const FISH_COLORS = Object.freeze(['#c9d6dc', '#e0a04a', '#7fb0c8', '#d8d07a'])

/** Seed of the fish's sizes, lanes, depths and paces. */
const SEED = 31415

/** A fish's size, as a share of the model's: this, plus up to `SIZE_RANGE`. */
const SMALLEST = 0.7
const SIZE_RANGE = 0.9

/** How far from the camera a fish circles, in meters: this, plus up to `LANE_RANGE`. */
const NEAREST_LANE = 3
const LANE_RANGE = 11

/** How fast a fish circles, in radians per second: this, plus up to `PACE_RANGE`. */
const SLOWEST = 0.25
const PACE_RANGE = 0.35

/** The chance that a fish circles one way and not the other. */
const SUNWISE = 0.5

/** The seabed must lie below this height, in meters, for a fish to swim over it. */
const SHOAL = -1.2

/** A fish keeps this far above the seabed, in meters. */
const OFF_THE_BED = 0.5

/** The least depth of water the fish spread themselves through, in meters. */
const LEAST_WATER = 0.3

/** How fast a tail wags, in radians per second, and how far each way, in radians. */
const WAG = 9
const WAG_SWING = 0.6

/**
 * @typedef {object} ShownFish
 * @property {boolean} visible - True while it has water enough to swim in.
 * @property {number} x - Where it is, in meters east.
 * @property {number} y - Its height, in meters.
 * @property {number} z - Where it is, in meters south.
 * @property {number} heading - Which way it faces, in radians: 0 is south.
 * @property {number} tail - How far its tail is turned, in radians.
 */

/**
 * @typedef {object} ShownSchool
 * @property {boolean} visible - True while the camera is under the sea.
 * @property {ShownFish[]} fish - Every one of the `SCHOOL`, in a fixed order.
 */

/**
 * Creates a school of fish that swims around the camera while it is under the sea.
 *
 * The school circles the camera at mixed depths, and each fish keeps its own lane, speed
 * and depth.
 *
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {{ sizes: number[], update: (dt: number, cx: number, cz: number,
 *   underwater: boolean, floorAt: (x: number, z: number) => number) => ShownSchool }}
 *   `sizes` is how large each fish is, as a share of the model's. Call `update` each
 *   frame with the frame time, where the camera is, in meters, whether it is under the
 *   sea, and `floorAt`, which gives the height of the seabed in meters, so fish stay
 *   above it. While the camera is above the water the fish stay where they were.
 */
export function createFishSchool(map) {
  const rng = mulberry32(SEED)
  const school = Array.from({ length: SCHOOL }, () => ({
    size: SMALLEST + rng() * SIZE_RANGE,
    lane: NEAREST_LANE + rng() * LANE_RANGE,
    depth: rng(),
    pace: (SLOWEST + rng() * PACE_RANGE) * (rng() < SUNWISE ? 1 : -1),
    start: rng() * Math.PI * 2,
  }))
  /** @type {ShownSchool} */
  const shown = {
    visible: false,
    fish: school.map(() => ({ visible: true, x: 0, y: 0, z: 0, heading: 0, tail: 0 })),
  }

  // Time as the frames have counted it, in seconds: it stops while the picture does.
  let seconds = 0

  return {
    sizes: school.map(({ size }) => size),
    update: (length, cx, cz, underwater, floorAt) => {
      seconds += frameLength(length)

      shown.visible = underwater

      if (!underwater) {
        return shown
      }

      school.forEach(({ lane, depth, pace, start }, index) => {
        const fish = shown.fish[index]
        const angle = start + seconds * pace
        const x = cx + Math.cos(angle) * lane
        const z = cz + Math.sin(angle) * lane
        const floor = floorAt(x, z)

        fish.visible = floor < SHOAL
        fish.heading = facing(
          stepAcross(x, fish.x, map.width), stepAcross(z, fish.z, map.depth),
        )
        fish.x = x
        fish.y = floor + OFF_THE_BED + depth * Math.max(LEAST_WATER, -floor + SHOAL)
        fish.z = z
        fish.tail = Math.sin(seconds * WAG + start) * WAG_SWING
      })

      return shown
    },
  }
}
