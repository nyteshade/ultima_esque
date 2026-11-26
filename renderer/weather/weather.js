// @ts-check

import { frameLength } from '../frame-step.js'

/**
 * @typedef {object} Conditions
 * @property {number} cover - How much of the sky cloud hides, 0–1.
 * @property {number} gray - How overcast the light and sky are, 0–1.
 * @property {number} sun - Sunlight, as a share of a clear day.
 * @property {number} ambient - Sky light, as a share of a clear day.
 * @property {number} visibility - How far you can see, as a share of a clear day.
 * @property {number} fall - How hard rain or snow is coming down, 0–1.
 * @property {number} wind - How hard the wind is blowing, 0–1.
 * @property {number} storm - How much of a thunderstorm it is, 0–1.
 */

/** The kinds of weather, in the order T steps through them. */
export const WEATHER = Object.freeze({
  clear: {
    cover: 0.2, gray: 0, sun: 1, ambient: 1, visibility: 1, fall: 0, wind: 0.2, storm: 0,
  },
  cloudy: {
    cover: 0.8, gray: 0.55, sun: 0.55, ambient: 0.9, visibility: 0.85, fall: 0, wind: 0.45,
    storm: 0,
  },
  rain: {
    cover: 1, gray: 0.92, sun: 0.28, ambient: 0.72, visibility: 0.45, fall: 0.7, wind: 0.55,
    storm: 0,
  },
  storm: {
    cover: 1, gray: 1, sun: 0.14, ambient: 0.55, visibility: 0.3, fall: 1, wind: 1, storm: 1,
  },
  fog: {
    cover: 0.6, gray: 0.97, sun: 0.45, ambient: 0.9, visibility: 0.12, fall: 0, wind: 0.05,
    storm: 0,
  },
})

/** How long one kind of weather lasts before it changes by itself, in seconds. */
export const SPELL = [150, 320]

/** How long it takes one kind of weather to turn into the next, in seconds. */
export const TURN = 9

/**
 * How fast the weather closes the gap to the new kind: what is left of the gap falls by
 * e (to 37 in 100) `TURN_PACE` times in one `TURN`, so after a turn 5 in 100 is left
 * (`Math.exp(-3)`), which no eye sees. A frame of `step` seconds closes
 * `1 - Math.exp(-step / TURN * TURN_PACE)` of the gap, which is the same weather after
 * the same time however many frames the time was cut into.
 */
export const TURN_PACE = 3

/**
 * How much of the gap to the new kind one frame closes.
 *
 * @param {number} step - The frame's length, in seconds, from `frameLength`.
 * @returns {number} 0 for a frame of no length, toward 1 for a very long one.
 */
export function turnShare(step) {
  return 1 - Math.exp(-step / TURN * TURN_PACE)
}

/**
 * How likely each kind is when the weather changes by itself. A draw from 0 up to 1 picks
 * the first kind whose figure it falls below, in the order of `WEATHER`; fog takes what is
 * left. So clear comes 45 times in 100, cloud 27, rain 15, a storm 7 and fog 6.
 */
export const ODDS = [0.45, 0.72, 0.87, 0.94]

/** How much of the way back to clear the driest country pulls every measure but the wind. */
export const DRY_SPARES = 0.88

/** Country drier than this, 0–1, calls weather that would bring rain a dry wind. */
export const PARCHED_FROM = 0.6

/**
 * Picks the kind of weather that follows when it changes by itself.
 *
 * @param {number} pick - A draw from 0 up to but not 1.
 * @returns {number} Which kind, as its place in `WEATHER`: 0 clear to 4 fog.
 */
export function kindFor(pick) {
  const kind = ODDS.findIndex((below) => pick < below)

  return kind < 0 ? ODDS.length : kind
}

/**
 * Creates the weather: what it is now, what it is turning into, and when it next changes.
 *
 * Weather never switches at once. Every measure of it eases toward the new kind, so cloud
 * builds, the light fails and the rain comes on over several seconds.
 * `native/rules/src/weather/weather.rs` is the same rule in Rust.
 *
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1, which the
 *   changes and their timing are drawn from. `Math.random` when left out.
 * @returns {{ update: (dt: number, dry?: number) => Conditions, next: () => void,
 *   name: () => string }} `update` advances time by a frame of `dt` seconds, as
 *   `frameLength` takes it, and returns the conditions right now;
 *   `dry` is how arid the country here is, 0–1. `next` steps to the following kind of
 *   weather. `name` is the kind it is turning into.
 */
export function createWeather(random = () => Math.random()) {
  const kinds = /** @type {(keyof typeof WEATHER)[]} */ (Object.keys(WEATHER))
  /** @type {Conditions} */
  const now = { ...WEATHER.clear }
  let heading = 0
  let parched = 0
  let timer = SPELL[0]

  return {
    name: () =>
      (parched > PARCHED_FROM && WEATHER[kinds[heading]].fall > 0 ? 'dry wind' : kinds[heading]),
    next: () => {
      heading = (heading + 1) % kinds.length
      timer = SPELL[0] + random() * (SPELL[1] - SPELL[0])
    },
    update: (dt, dry = 0) => {
      const target = WEATHER[kinds[heading]]
      const spared = dry * DRY_SPARES

      parched = dry
      const step = frameLength(dt)
      const ease = turnShare(step)

      timer -= step

      if (timer <= 0) {
        heading = kindFor(random())
        timer = SPELL[0] + random() * (SPELL[1] - SPELL[0])
      }

      for (const key of /** @type {(keyof Conditions)[]} */ (Object.keys(now))) {
        // Rain rarely reaches dry country: there the same weather arrives as wind and
        // a little high cloud.
        const wanted = key === 'wind'
          ? target.wind
          : target[key] + (WEATHER.clear[key] - target[key]) * spared

        now[key] += (wanted - now[key]) * ease
      }

      return now
    },
  }
}
