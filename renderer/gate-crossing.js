// @ts-check

// The plain rule of stepping through a waystone's gate: when the traveller is taken,
// where beside the far stone they are set down, how the view fades across, and that the
// gate they arrive at does not take them straight back. `waystone-gates.js` says which
// gates are open and where they lead; `waystone-travel.js` moves the avatar. It imports
// only the plain rule of a frame's length, so this file loads under Node and the rule can
// be tested there.
// `native/rules/src/gate_crossing/` is the same rule in Rust.

import { frameLength } from './frame-step.js'

/**
 * How near the middle of a waystone the traveller must come to be taken, in meters. A
 * stone is 1.2 m thick at most and the traveller half a meter, so this is a pace from
 * its side.
 */
export const GATE_RADIUS = 2.4

/**
 * How far from the middle of the far stone the traveller is set down, in meters: outside
 * `GATE_RADIUS`, so they stand clear of the gate they arrive at.
 */
export const ARRIVE_AWAY = 3.6

/**
 * Where else to look when the first spot will not do: this many ways round the stone,
 * evenly spaced, nearest the first way first, and then this many times again, each time
 * this much farther out, in meters.
 */
export const ARRIVE_WAYS = 16
export const ARRIVE_RINGS = 6
export const ARRIVE_STEP = 1.2

/** How long the view takes to fade out on stepping in, and to fade back in, in seconds. */
export const FADE_OUT_SECONDS = 0.5
export const FADE_IN_SECONDS = 0.7

/** The ground a traveller is set down on must be this far above the sea, in tiles. */
const DRY_ABOVE = 0.02

/** A blocked value of this or more is ground nothing can stand on, as the sampler has it. */
const BLOCKED_FROM = 0.5

/**
 * Says whether the ground at a place can be arrived on: dry land that can be walked.
 * What stands on it, a tree or a wall, is for the caller to ask its collision.
 *
 * @param {{ seaLevel: number }} manifest - The world manifest.
 * @param {{ heightAt: (tx: number, ty: number) => number,
 *   blockedAt: (tx: number, ty: number) => number }} sampler - World lookups.
 * @param {number} x - Across the map, in tiles.
 * @param {number} y - Down the map, in tiles.
 * @returns {boolean} True for dry, open ground.
 */
export function arrivalGround(manifest, sampler, x, y) {
  return sampler.heightAt(x, y) > manifest.seaLevel + DRY_ABOVE
    && sampler.blockedAt(x, y) < BLOCKED_FROM
}

/**
 * Finds where a traveller is set down beside the stone a gate leads to: on the side
 * facing the way they were walking, so they walk on out of it, facing away from the stone.
 *
 * If that spot will not do, the others at the same distance are tried, turning a little
 * farther to the left and to the right by turns until the far side is reached, and then
 * the same again farther out.
 *
 * @param {{ tileSizeMeters: number }} manifest - The world manifest.
 * @param {{ x: number, y: number }} stone - The stone arrived at, in tiles.
 * @param {number} heading - The way the traveller faces, in radians about the vertical:
 *   0 faces down the map, a quarter turn faces across it.
 * @param {(x: number, y: number) => boolean} standable - True where the traveller can
 *   stand: dry, open ground with nothing solid on it.
 * @returns {{ x: number, y: number, heading: number } | null} Where they stand, in tiles,
 *   and the way they then face, away from the stone; `null` if nowhere round the stone
 *   will do, and the gate then takes nobody.
 */
export function arrivalSpot(manifest, stone, heading, standable) {
  for (let ring = 0; ring < ARRIVE_RINGS; ring++) {
    const away = (ARRIVE_AWAY + ring * ARRIVE_STEP) / manifest.tileSizeMeters

    for (let way = 0; way < ARRIVE_WAYS; way++) {
      // 0, one step left, one right, two left, two right and so on round.
      const steps = way % 2 === 1 ? (way + 1) / 2 : -way / 2
      const facing = heading + steps / ARRIVE_WAYS * Math.PI * 2
      const x = stone.x + Math.sin(facing) * away
      const y = stone.y + Math.cos(facing) * away

      if (standable(x, y)) {
        return { x, y, heading: facing }
      }
    }
  }

  return null
}

/**
 * @typedef {object} GateApproach
 * @property {number} stone - The nearest waystone's place among the stones, or -1.
 * @property {number} meters - How far off it is, in meters.
 * @property {number} open - How far open its gate stands, 0–1.
 * @property {number} destination - The stone its gate leads to, or -1 for none, or for
 *   one with nowhere beside it to stand.
 * @property {boolean} afoot - True while the traveller walks: nobody is taken from the
 *   air or from the water.
 */

/**
 * @typedef {object} GateStep
 * @property {number} dark - How far the view has faded, 0 clear to 1 black.
 * @property {number} arrive - The stone the traveller is to be set down beside in this
 *   frame, or -1 in every frame but the one in which they cross.
 */

/**
 * Creates the rule of one traveller's crossings.
 *
 * A gate takes whoever comes within `GATE_RADIUS` of its stone on foot while it stands
 * fully open. The view fades out, the traveller is set down beside the far stone, and
 * the view fades in. The gate arrived at cannot take them again until they have stepped
 * out of its radius, so nobody is carried straight back. The fades run by the frames'
 * own time.
 *
 * @returns {{ update: (dt: number, approach: GateApproach) => GateStep,
 *   state: () => { stage: 'free' | 'leaving' | 'arriving', dark: number, bound: number,
 *   held: number } }} `update` moves the crossing on by a frame of `dt` seconds. `state`
 *   gives what is carried from frame to frame: the stage, the fade, the stone bound for
 *   and the stone whose gate is held shut to this traveller, each -1 for none.
 */
export function createGateCrossing() {
  /** @type {'free' | 'leaving' | 'arriving'} */
  let stage = 'free'
  let dark = 0
  let bound = -1
  let held = -1

  return {
    state: () => ({ stage, dark, bound, held }),
    update: (dt, approach) => {
      let arrive = -1
      // A frame of no length, or of a length that is not a finite number, moves nothing on.
      const step = frameLength(dt)
      const within = approach.stone >= 0 && approach.meters < GATE_RADIUS

      if (held >= 0 && !(within && approach.stone === held)) {
        held = -1
      }

      if (stage === 'leaving') {
        dark = Math.min(1, dark + step / FADE_OUT_SECONDS)

        if (dark >= 1) {
          arrive = bound
          held = bound
          bound = -1
          stage = 'arriving'
        }
      }
      else if (stage === 'arriving') {
        dark = Math.max(0, dark - step / FADE_IN_SECONDS)

        if (dark <= 0) {
          stage = 'free'
        }
      }
      else if (
        within && approach.afoot && approach.open >= 1 && approach.destination >= 0
        && approach.stone !== held
      ) {
        stage = 'leaving'
        bound = approach.destination
      }

      return { dark, arrive }
    },
  }
}
