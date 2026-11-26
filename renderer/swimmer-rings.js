// @ts-check

// The plain rule of the rings the avatar itself leaves on the water: one with every
// stroke of a swimmer or step of a wader, and a burst when it breaks the surface.
// `outdoor-life.js` starts the rings this asks for. It imports only a plain rule, by a
// relative path, so this file loads under Node and the rule can be tested there.
// `native/rules/src/swimmer_rings/` is the same rule in Rust.

import { frameLength } from './frame-step.js'

/** How far across the rings of a burst grow, in meters: breaking the surface sends three. */
export const SPLASH_SIZES = Object.freeze([2.4, 4.2, 6])

/** How far across the ring of one stroke grows, in meters, moving and keeping still. */
export const STROKE_SIZE = 3.2
export const TREADING_SIZE = 2.2

/** Strokes a second while moving, and while treading water. */
export const STROKES_MOVING = 2.2
export const STROKES_TREADING = 0.5

/** The avatar is moving when it is faster than this, in tiles per second. */
export const MOVING_FROM = 0.01

/** Water shallower than this, in meters, is not waded in: the feet are on the beach. */
export const WADING_FROM = 0.15

/**
 * @typedef {object} Swimmer
 * @property {number} speed - Current speed, in tiles per second.
 * @property {boolean} flying - True while flying.
 * @property {boolean} swimming - True while afloat, out of its depth.
 * @property {boolean} submerged - True while its head is under the sea.
 */

/**
 * Says whether the avatar is in the water's surface: swimming at it or wading through
 * the shallows, and not standing on a bridge or a floe over it.
 *
 * @param {Swimmer} avatar - The avatar.
 * @param {number} ground - Height of the ground under it, in meters.
 * @param {number} footing - Height of what there is to stand on there, in meters.
 * @param {number} sea - Height of the sea's surface where the avatar is, in meters: mean
 *   sea level and how far the tide and the swell stand above it there (`Sea.riseAt`).
 * @returns {boolean} True where it disturbs the surface.
 */
export function isWading(avatar, ground, footing, sea) {
  return !avatar.flying && !avatar.submerged && ground < sea - WADING_FROM && footing < sea
}

/**
 * Creates the rule for the rings the avatar leaves.
 *
 * @returns {(dt: number, avatar: Swimmer, wading: boolean) => number[]} Call each frame
 *   with the frame's length in seconds (taken as `frameLength` takes it), the avatar and
 *   whether it `isWading`. Gives the
 *   sizes, in meters across, of the rings to start where it is this frame: usually none.
 */
export function createSwimmerRings() {
  let stroke = 0
  let wasUnder = false
  let wasAfloat = false

  return (length, avatar, wading) => {
    const dt = frameLength(length)
    /** @type {number[]} */
    const sizes = []
    const moving = avatar.speed > MOVING_FROM

    stroke -= dt * (moving ? STROKES_MOVING : STROKES_TREADING)

    // Breaking the surface, going under or coming up, sends out a burst of rings.
    if (avatar.submerged !== wasUnder || (avatar.swimming && !wasAfloat)) {
      sizes.push(...SPLASH_SIZES)
    }

    wasUnder = avatar.submerged
    wasAfloat = avatar.swimming

    if (stroke <= 0) {
      // In the water the next stroke is due one stroke after this one was due, not after
      // the frame that found it, so strokes come evenly whatever the frame's length. Out
      // of it the stroke is held ready: the first step into the water makes a ring.
      stroke = wading ? Math.max(0, stroke + 1) : 0

      if (wading) {
        sizes.push(moving ? STROKE_SIZE : TREADING_SIZE)
      }
    }

    return sizes
  }
}
