// @ts-check

// The plain rule of shooting stars: when one crosses the sky, where it starts, which way
// it runs, and how bright it is on the way. `meteors.js` draws it. It imports only another
// plain rule, so this file loads under Node. `native/rules/src/weather/shooting_star.rs` is
// the same rule in Rust.

import { frameLength } from '../frame-step.js'

/** How far away a shooting star is drawn, in meters. */
export const STAR_REACH = 2900

/** How long one takes to cross its piece of sky, in seconds. */
export const STAR_LIFE = 0.75

/** The sky must be darker and clearer than this, 0–1, for shooting stars to be seen. */
export const NIGHT_FROM = 0.5

/** How long the first is in coming, in seconds of night. */
export const FIRST_STAR_WAIT = 8

/** The shortest wait from one to the next, in seconds of night, and how much longer it can be. */
export const STAR_WAIT = 14
export const STAR_WAIT_RANGE = 50

/**
 * How high up the sky one starts, in radians above the horizon: the lowest, and how much
 * higher it can be.
 */
const LIFT = 0.45
const LIFT_RANGE = 0.6

/**
 * Which way one runs over the ground, as an angle off the bearing it starts on, to
 * either side, in radians: the least, and how much more it can be.
 */
const SWERVE = 0.9
const SWERVE_RANGE = 0.8

/**
 * How steeply it runs downward: the upward part of its heading, before the heading is
 * made a unit vector.
 */
const DIP = -0.55

/** How far it runs in its life, in meters. */
export const STAR_RUN = 520

/** How long and how thick the streak is drawn, in meters. */
export const STREAK_LENGTH = 210
export const STREAK_WIDTH = 3.6

/** How much of its light the streak adds to the picture when it is brightest, half way. */
export const STREAK_OPACITY = 0.9

/**
 * @typedef {object} ShootingStar
 * @property {boolean} visible - Whether a streak is in the sky.
 * @property {number[]} start - Where it started, in meters from the eye: east, up, south.
 * @property {number[]} path - Its whole run, from start to end, in meters, the same way.
 * @property {number} done - How much of its run it has made, 0–1.
 * @property {number} opacity - How much of its light it adds to the picture now.
 */

/**
 * How dark and clear the sky is, for shooting stars.
 *
 * @param {number} day - How much it is day, 0–1.
 * @param {number} cover - How much of the sky cloud hides, 0–1.
 * @param {boolean} hidden - True under a roof or under ground.
 * @returns {number} 0–1.
 */
export function starryNight(day, cover, hidden) {
  return hidden ? 0 : (1 - day) * (1 - cover)
}

/**
 * Creates shooting stars: now and then on a clear night, a short bright streak crosses
 * part of the sky and is gone.
 *
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1.
 *   `Math.random` when left out.
 * @returns {(dt: number, night: number) => ShootingStar} Call each frame with its length
 *   in seconds, as `frameLength` takes it, and how dark and clear the sky is, 0–1. Gives
 *   the streak as it is now; the
 *   same object each time.
 */
export function createShootingStars(random = () => Math.random()) {
  /** @type {ShootingStar} */
  const star = { visible: false, start: [0, 0, 0], path: [0, 0, 0], done: 0, opacity: 0 }
  let age = STAR_LIFE
  let wait = FIRST_STAR_WAIT

  return (dt, night) => {
    const step = frameLength(dt)

    age += step
    wait -= step * (night > NIGHT_FROM ? 1 : 0)

    if (wait <= 0 && age >= STAR_LIFE) {
      const turn = random() * Math.PI * 2
      const lift = LIFT + random() * LIFT_RANGE
      const fall = turn + (random() < 0.5 ? 1 : -1) * (SWERVE + random() * SWERVE_RANGE)
      // It starts somewhere well up the sky and runs downward and across.
      const heading = [Math.cos(fall), DIP, Math.sin(fall)]
      const scale = 1 / (Math.sqrt(
        heading[0] * heading[0] + heading[1] * heading[1] + heading[2] * heading[2],
      ) || 1)

      star.start = [
        Math.cos(turn) * Math.cos(lift), Math.sin(lift), Math.sin(turn) * Math.cos(lift),
      ].map((part) => part * STAR_REACH)
      star.path = heading.map((part) => part * scale * STAR_RUN)
      age = 0
      wait = STAR_WAIT + random() * STAR_WAIT_RANGE
    }

    star.visible = age < STAR_LIFE && night > NIGHT_FROM
    star.done = age / STAR_LIFE
    star.opacity = Math.sin(star.done * Math.PI) * STREAK_OPACITY

    return star
  }
}

/**
 * Where the streak is now.
 *
 * @param {ShootingStar} star - The streak.
 * @param {number[]} eye - The eye, in meters: east, up, south.
 * @returns {number[]} The middle of the streak, in meters.
 */
export function starPlace(star, eye) {
  return eye.map((at, axis) => at + star.start[axis] + star.path[axis] * star.done)
}
