// @ts-check

// The plain rule of the flock that wheels in the sky: where it circles, where each bird
// is in it, how many are out and whether they are gulls. `birds.js` draws them. Imported
// by a relative path, so that this file loads under Node and the rule can be tested
// there. `native/rules/src/wildlife/birds.rs` is the same rule in Rust.
import { mulberry32 } from '../../shared/rng.mjs'
import { facing, stepAcross } from '../facing.js'
import { frameLength } from '../frame-step.js'

/** How many birds fly in the flock. */
export const FLOCK = 16

/** Color of the flock inland, and by the sea, where the birds are gulls. */
export const INLAND_COLOR = '#2b2a2e'
export const GULL_COLOR = '#e4e8ee'

/** Seed of the places the birds keep in the flock. */
const SEED = 90210

/** How much of the flock must be flying, 0–1, before it is seen at all. */
const OUT_FROM = 0.02

/** The box the birds' own places fill, in meters: across and along, and up and down. */
const FLOCK_WIDTH = 26
const FLOCK_HEIGHT = 9

/** How fast a bird's wings beat, in radians per second: this, plus up to `BEAT_RANGE`. */
const SLOWEST_BEAT = 5
const BEAT_RANGE = 3

/** Where in its weave a bird starts, in radians: up to this. */
const WEAVE_RANGE = 10

/** The share of the way to the coast's look, or back, the flock goes in a second. */
const SHORE_EASE = 0.4

/** How fast the flock's middle goes round the camera, in radians per second. */
const WHEELING = 0.11

/**
 * The flock's middle circles the camera `CIRCLE` meters off and strays `STRAY` meters
 * more, east and south, at these shares of the circling's pace.
 */
const CIRCLE = 70
const STRAY = 40
const STRAY_PACE_EAST = 0.37
const STRAY_PACE_SOUTH = 0.29

/**
 * How high the flock flies, in meters: at least `ABOVE_CAMERA` over the camera, and
 * otherwise `CEILING` with a rise and fall of `CEILING_SWING` at `CEILING_PACE` of the
 * circling's pace. Gulls fly `GULLS_NEARER` nearer the camera and `GULLS_LOWER` lower.
 */
const ABOVE_CAMERA = 14
const GULLS_NEARER = 8
const CEILING = 55
const GULLS_LOWER = 30
const CEILING_SWING = 16
const CEILING_PACE = 0.8

/**
 * A bird weaves round its own place: `WEAVE_PACE` radians per second, `WEAVE` meters
 * across and along, and `BOB` meters up and down at `BOB_PACE` times that pace.
 */
const WEAVE_PACE = 0.35
const WEAVE = 9
const BOB = 2
const BOB_PACE = 1.3

/** How far a wing swings each way, in radians. */
const WING_SWING = 0.7

/** A bird turns to face the way it went only if it moved this far, squared, in meters. */
const MOVED = 1e-8

/**
 * @typedef {object} ShownBird
 * @property {boolean} visible - True while this bird is flying.
 * @property {number} x - Where it is, in meters east.
 * @property {number} y - Its height, in meters.
 * @property {number} z - Where it is, in meters south.
 * @property {number} heading - Which way it faces, in radians: 0 is south.
 * @property {number} flap - How far its wings are raised, in radians: one wing is turned
 *   by this and the other by its opposite.
 */

/**
 * @typedef {object} ShownFlock
 * @property {boolean} visible - True while any of the flock is flying.
 * @property {number} shore - How much the flock is gulls, 0–1: its color lies this far
 *   from `INLAND_COLOR` to `GULL_COLOR`.
 * @property {ShownBird[]} birds - Every one of the `FLOCK`, in a fixed order.
 */

/**
 * Creates a flock of birds that wheels in the sky near the camera.
 *
 * The flock circles a point that drifts around the camera, and every bird weaves about
 * its own place in the flock, so they never fly in formation. They come out by day in
 * fair weather.
 *
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(dt: number, cx: number, cy: number, cz: number, out: number,
 *   coast?: number) => ShownFlock} Call each frame with the frame time, where the camera
 *   is, in meters, how much of the flock is flying, 0–1, and 1 by the sea, where the birds
 *   are gulls. Gives the flock as it now shows.
 */
export function createBirdFlock(map) {
  const rng = mulberry32(SEED)
  const birds = Array.from({ length: FLOCK }, () => ({
    slotX: (rng() - 0.5) * FLOCK_WIDTH,
    slotY: (rng() - 0.5) * FLOCK_HEIGHT,
    slotZ: (rng() - 0.5) * FLOCK_WIDTH,
    beat: SLOWEST_BEAT + rng() * BEAT_RANGE,
    weave: rng() * WEAVE_RANGE,
  }))
  /** @type {ShownFlock} */
  const shown = {
    visible: false,
    shore: 0,
    birds: birds.map(() => ({ visible: false, x: 0, y: 0, z: 0, heading: 0, flap: 0 })),
  }
  let turn = 0
  // Time as the frames have counted it, in seconds: it stops while the picture does.
  let seconds = 0

  return (length, cx, cy, cz, out, coast = 0) => {
    const dt = frameLength(length)

    seconds += dt

    // Inland the flock is dark and high. By the sea it is gulls: pale, and low over
    // the water.
    shown.shore += (coast - shown.shore) * Math.min(1, dt * SHORE_EASE)

    turn += dt * WHEELING
    shown.visible = out > OUT_FROM

    const { shore } = shown
    const centerX = cx + Math.cos(turn) * CIRCLE + Math.sin(turn * STRAY_PACE_EAST) * STRAY
    const centerY = Math.max(
      cy + ABOVE_CAMERA - GULLS_NEARER * shore,
      CEILING - GULLS_LOWER * shore + Math.sin(turn * CEILING_PACE) * CEILING_SWING,
    )
    const centerZ = cz + Math.sin(turn) * CIRCLE + Math.cos(turn * STRAY_PACE_SOUTH) * STRAY

    birds.forEach(({ slotX, slotY, slotZ, beat, weave }, index) => {
      const bird = shown.birds[index]
      const spin = seconds * WEAVE_PACE + weave
      const x = centerX + slotX + Math.cos(spin) * WEAVE
      const y = centerY + slotY + Math.sin(spin * BOB_PACE) * BOB
      const z = centerZ + slotZ + Math.sin(spin) * WEAVE
      const aheadX = stepAcross(x, bird.x, map.width)
      const aheadY = y - bird.y
      const aheadZ = stepAcross(z, bird.z, map.depth)

      bird.visible = index < FLOCK * out
      bird.x = x
      bird.y = y
      bird.z = z

      if (aheadX * aheadX + aheadY * aheadY + aheadZ * aheadZ > MOVED) {
        bird.heading = facing(aheadX, aheadZ)
      }

      bird.flap = Math.sin(seconds * beat + weave) * WING_SWING
    })

    return shown
  }
}
