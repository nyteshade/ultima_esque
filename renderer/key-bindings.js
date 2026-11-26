// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rules can be tested there.
import { own } from '../shared/own.mjs'
import { frameLength } from './frame-step.js'
import { DRIVEN_IN } from './weather/outlook.js'

/** Longest gap between two Space presses that still counts as a double tap. */
export const DOUBLE_TAP_MS = 350

/** How long something said stays on screen, in seconds. */
export const SPEECH_SECONDS = 5

/** How many hours on the G key moves the clock. */
export const SKIP_HOURS = 2

/** What a traveller's place is multiplied by, along x and y, to choose what they say. */
const HAIL_X = 3
const HAIL_Y = 5

/**
 * What each key does. `Space` is here as `tap`: only two taps close together do anything.
 *
 * - 1, 2, 3: near, middle and far zoom.
 * - Space twice: fly. Ctrl: land.
 * - E: go through the door or entrance at hand, or speak to whoever is near.
 * - F: first or third person. T: next weather. G: two hours on. M: mute. H: hide or show
 *   the text on screen.
 */
export const BINDINGS = Object.freeze({
  Digit1: 'zoom-near',
  Digit2: 'zoom-middle',
  Digit3: 'zoom-far',
  Space: 'tap',
  ControlLeft: 'land',
  ControlRight: 'land',
  KeyT: 'next-weather',
  KeyG: 'skip-hours',
  KeyM: 'mute',
  KeyH: 'hide-text',
  KeyF: 'first-person',
  KeyE: 'use',
})

/**
 * @param {string} code - A key's code, as the browser names it: `KeyE`, `Digit1`.
 * @returns {string | undefined} What the key does, from `BINDINGS`, or `undefined` for a
 *   key that does nothing.
 */
export function actionFor(code) {
  return own(BINDINGS, code)
}

/**
 * Tells a double tap from a single one.
 *
 * @returns {(now: number) => boolean} Call with the time of each tap, in milliseconds.
 *   True for a tap that comes less than `DOUBLE_TAP_MS` after the one before.
 */
export function createDoubleTap() {
  let last = -Infinity

  return (now) => {
    const double = now - last < DOUBLE_TAP_MS

    last = now

    return double
  }
}

/**
 * Holds what was last said to the avatar, for as long as it stays on screen.
 *
 * @returns {{ say: (reply: string) => void, tick: (dt: number) => void,
 *   speech: () => string }} `say` takes what someone said; an empty reply changes
 *   nothing. `tick` lets time pass, in seconds. `speech` is what was just said, in
 *   quotation marks, or an empty string once it has been on screen long enough.
 */
export function createSpeech() {
  let said = ''
  let left = 0

  return {
    say: (reply) => {
      if (reply) {
        said = reply
        left = SPEECH_SECONDS
      }
    },
    tick: (dt) => {
      left -= frameLength(dt)
    },
    speech: () => (left > 0 ? `“${said}”` : ''),
  }
}

/**
 * @param {number} fall - How hard rain or snow is falling, 0–1.
 * @param {number} day - How much daylight there is, 0–1.
 * @returns {number} The daylight people at work outdoors go by: none in weather that
 *   has driven them in.
 */
export function workingDaylight(fall, day) {
  return fall < DRIVEN_IN ? day : 0
}

/**
 * @param {{ x: number, y: number }} met - Someone met out in the world, by where they
 *   stand, in tiles.
 * @returns {number} The number that chooses what they say.
 */
export function hailNumber(met) {
  return met.x * HAIL_X + met.y * HAIL_Y
}

/**
 * Decides what the E key does out of everything it could do.
 *
 * Out in the world, a traveller within hail or someone at their work is spoken to unless
 * the avatar is standing at a place's entrance, which comes first. Inside a place, or in
 * the air, there is nobody of the open world to speak to.
 *
 * @param {object} at
 * @param {boolean} at.inside - True inside a place.
 * @param {boolean} at.flying - True in the air.
 * @param {boolean} at.doorway - True at the entrance of a place that can be entered.
 * @param {{ x: number, y: number, trade?: string } | undefined} at.traveller - The
 *   traveller within hail, if there is one.
 * @param {() => { x: number, y: number, trade?: string } | undefined} at.bystander -
 *   Finds whoever is at their work near the avatar. Only asked with no traveller near.
 * @returns {{ who: number, trade: string | undefined } | null} Who is spoken to, as the number that
 *   chooses their words and their calling; or `null` to use the door or entrance, or
 *   whoever the place itself puts at hand.
 */
export function spokenTo({ inside, flying, doorway, traveller, bystander }) {
  const met = inside || flying ? undefined : traveller ?? bystander()

  if (!met || doorway) {
    return null
  }

  // Someone with no post at all is a traveller on the road.
  const trade = Object.hasOwn(met, 'trade') ? met.trade : 'traveller'

  return { who: hailNumber(met), trade }
}
