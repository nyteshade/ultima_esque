// @ts-check

// The figures by which grass fades in round the avatar, sways in the wind and is trodden
// down, and each step of that as a plain function. `grass-material.js` does the same
// steps on the GPU, with these figures, for every corner of every blade; the functions
// here say in plain numbers what the shader works out, so that the figures can be tested
// and the native shader written from the same ones. It imports by relative paths only, so
// it loads under Node. `native/rules/src/grass/grass_sway.rs` is the same in Rust.

import { smoothstep } from '../../shared/noise.mjs'
import { BLADE_HEIGHT } from './blade-clump-shape.js'

/**
 * Grass stands whole out to this share of the radius it is drawn to, and has shrunk to
 * nothing at the radius, so it fades in instead of popping.
 */
export const FADE_FROM = 0.55

/**
 * The wind's gusts are two waves that travel over the ground and are added: a quick one
 * and a slow one. Each has how fast its phase runs, in radians a second, and how fast it
 * changes with meters east (and, for the quick one, meters south), in radians a meter:
 * the slow one's crests run north to south. The slow one counts for `SLOW_GUST_SHARE` of
 * the quick one.
 */
export const QUICK_GUST = Object.freeze({ rate: 1.7, east: 0.31, south: 0.23 })
export const SLOW_GUST = Object.freeze({ rate: 0.6, east: 0.07 })
export const SLOW_GUST_SHARE = 0.6

/**
 * How far a gust of 1 moves the tip of a blade of full height, in meters east and south,
 * before the wind's strength is counted.
 */
export const GUST_REACH = Object.freeze({ east: 0.09, south: 0.05 })

/** The gusts are multiplied by the wind's strength, 0–1, times this, plus the next. */
export const GUST_PER_WIND = 2.6
export const GUST_IN_STILL_AIR = 0.35

/**
 * How far a steady wind of full strength leans the tip of a blade of full height
 * downwind, in meters east and south.
 */
export const WIND_LEAN = Object.freeze({ east: 0.22, south: 0.08 })

/**
 * Grass is trodden flat within the first of these distances of where the avatar stands,
 * and stands untouched from the second, in meters.
 */
export const TREAD_EDGE = Object.freeze([0.2, 0.7])

/**
 * How far the tip of a trodden blade of full height is pushed away from the avatar's
 * legs, and how far it is pressed down, in meters.
 */
export const TREAD_PUSH = 0.22
export const TREAD_PRESS = 0.1

/**
 * How much of itself a clump shows at a distance from the focus.
 *
 * @param {number} radius - How far from the focus grass is drawn, in meters.
 * @param {number} distance - How far the clump's root is from the focus, in meters.
 * @returns {number} 1 for a whole clump, down to 0 at the radius and beyond.
 */
export function grassFade(radius, distance) {
  return 1 - smoothstep(radius * FADE_FROM, radius, distance)
}

/**
 * How much a corner of a blade moves with the wind and the tread, against the tip of a
 * blade of full height: roots stay put and tips move most.
 *
 * @param {number} height - How high the corner is in the clump before scaling, in meters.
 * @param {number} scale - How large the clump is drawn, 1 for its own size.
 * @param {number} fade - How much of itself the clump shows, 0–1.
 * @returns {number} The share, 0 at the root.
 */
export function bladeBend(height, scale, fade) {
  const share = height / BLADE_HEIGHT

  return share * share * scale * fade
}

/**
 * The wind's gust at a place and a moment.
 *
 * @param {number} seconds - Time, in seconds.
 * @param {number} x - The clump's root, in meters east.
 * @param {number} z - The clump's root, in meters south.
 * @returns {number} Between -1.6 and 1.6.
 */
export function grassGust(seconds, x, z) {
  return Math.sin(seconds * QUICK_GUST.rate + x * QUICK_GUST.east + z * QUICK_GUST.south)
    + Math.sin(seconds * SLOW_GUST.rate + x * SLOW_GUST.east) * SLOW_GUST_SHARE
}

/**
 * How far the wind moves a corner of a blade.
 *
 * @param {number} gust - The gust there, from `grassGust`.
 * @param {number} bend - How much the corner moves, from `bladeBend`.
 * @param {number} wind - How hard the wind is blowing, 0–1.
 * @returns {[number, number]} Meters east and meters south.
 */
export function grassSway(gust, bend, wind) {
  const gusting = wind * GUST_PER_WIND + GUST_IN_STILL_AIR

  return [
    gust * GUST_REACH.east * bend * gusting + wind * WIND_LEAN.east * bend,
    gust * GUST_REACH.south * bend * gusting + wind * WIND_LEAN.south * bend,
  ]
}

/**
 * How trodden a corner of a blade is.
 *
 * @param {number} distance - How far the clump's root is from where the avatar stands,
 *   in meters.
 * @param {number} bend - How much the corner moves, from `bladeBend`.
 * @param {number} trodden - 1 when the avatar is standing there, 0 when it is not.
 * @returns {number} 0 for untouched grass.
 */
export function grassTread(distance, bend, trodden) {
  return (1 - smoothstep(TREAD_EDGE[0], TREAD_EDGE[1], distance)) * bend * trodden
}

/**
 * How far the tread moves a corner of a blade: away from the avatar's legs, and down.
 *
 * @param {number} offX - The clump's root from where the avatar stands, in meters east.
 * @param {number} offZ - The same, in meters south.
 * @param {number} tread - How trodden the corner is, from `grassTread`.
 * @returns {[number, number, number]} Meters east, up and south. A clump rooted exactly
 *   where the avatar stands has no side to be pushed to and is only pressed down; what
 *   the shader makes of a direction of no length is the GPU's own affair.
 */
export function grassPush(offX, offZ, tread) {
  const far = Math.hypot(offX, offZ)
  const press = tread * -TREAD_PRESS

  if (far === 0) {
    return [0, press, 0]
  }

  return [offX / far * tread * TREAD_PUSH, press, offZ / far * tread * TREAD_PUSH]
}
