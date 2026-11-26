// @ts-check

import { abed } from './hours.js'

/** The color of lamplight in a window after dark. */
export const LAMP_GLOW = '#ffc46a'

/** What a window pane looks like by day and by night, seen from the street. */
export const STREET_PANE = Object.freeze({ day: '#27384a', night: '#3a2c1c' })

/** What a window pane looks like by day and by night, seen from inside a room. */
export const ROOM_PANE = Object.freeze({ day: '#dfeaf5', night: '#0d1422' })

/** How brightly a street lamp burns in full dark. */
const LAMP_POWER = 22

/** How much of a street lamp's light wavers. */
const LAMP_WAVER = 0.07

/** How brightly lit windows glow in full dark with everyone up. */
const WINDOW_GLOW = 1.6

/** How much of the windows' glow goes with everyone abed. */
const WINDOWS_DIMMED_ABED = 0.8

/** How much of a fire's light goes when it is banked for the night. */
const FIRE_BANKED = 0.6

/** How much of the townsfolk's daylight hard rain takes away. */
const RAIN_EMPTIES = 0.95

/** How much smoke a banked fire still gives, and how much more a fire well made up. */
const SMOKE_BANKED = 0.3
const SMOKE_MADE_UP = 0.7

/** How bright the daylight through a room's door is at noon under a clear sky. */
const DOOR_DAYLIGHT = 9

/** How strong a patch of sun on the floor is at its brightest, 0–1. */
const POOL_GLOW = 0.42

/** How much sun the sky must let through, 0–1, before it lays a patch on the floor. */
const POOL_FROM = 0.3

/**
 * @param {boolean} sleepers - True where someone in the place has a bed.
 * @param {number} hour - The hour of the day, 0–24.
 * @returns {number} How much of the fires' light is left, 0–1: where people sleep, the
 *   fire is banked for the night and the room goes dim.
 */
export function firesFed(sleepers, hour) {
  return sleepers ? 1 - FIRE_BANKED * abed(hour) : 1
}

/**
 * @param {number} day - How much daylight there is, 0–1.
 * @param {number} fall - How hard rain or snow is falling, 0–1.
 * @param {boolean} cold - True for a place where it falls as snow, which keeps nobody in.
 * @returns {number} The daylight the townsfolk go by: rain empties the streets as surely
 *   as nightfall does.
 */
export function folkDaylight(day, fall, cold) {
  return day * (1 - RAIN_EMPTIES * (cold ? 0 : fall))
}

/**
 * @param {number} hour - The hour of the day, 0–24.
 * @returns {number} How well the fires under the chimneys are burning, 0–1.
 */
export function smokeFires(hour) {
  return SMOKE_BANKED + SMOKE_MADE_UP * (1 - abed(hour))
}

/**
 * @param {string} color - A light's color, as `#rrggbb`.
 * @returns {boolean} True for a light that is a flame, which is drawn with a tongue of
 *   fire: one whose color is at full red.
 */
export function isFlame(color) {
  return color.startsWith('#ff')
}

/**
 * @param {number} power - How bright the flame's light is.
 * @returns {number} How big its tongue of fire is drawn, 0–1.
 */
export function tongueSize(power) {
  return Math.min(1, 0.18 + power / 9)
}

/**
 * Says how a tongue of fire is stretched and leaned at a moment.
 *
 * @param {number} seconds - The time, in seconds.
 * @param {number} index - Which of the place's flames it is, from 0.
 * @param {number} size - How big it is, from `tongueSize`.
 * @param {number} fed - How much of the fires' light is left, from `firesFed`.
 * @returns {{ wide: number, tall: number, lean: number }} Its scale across and up, and
 *   how far it leans, in radians.
 */
export function tongueShape(seconds, index, size, fed) {
  const lick = Math.sin(seconds * 17 + index * 3) * Math.sin(seconds * 9.1 + index)
  const scale = size * (0.35 + 0.65 * fed)

  return {
    wide: (1 + lick * 0.2) * scale,
    tall: (1 + lick * 0.45) * scale,
    lean: Math.sin(seconds * 6 + index) * 0.15,
  }
}

/**
 * @param {boolean} outdoor - True for an open-air place, whose windows are seen from the
 *   street.
 * @param {number} night - How dark it is, 0–1.
 * @param {number} hour - The hour of the day, 0–24.
 * @returns {number} How strongly lit windows glow. Most households are abed by one in
 *   the morning: the windows dim then, and brighten again as people rise before dawn.
 */
export function windowGlow(outdoor, night, hour) {
  return outdoor ? night * WINDOW_GLOW * (1 - WINDOWS_DIMMED_ABED * abed(hour)) : 0
}

/**
 * @param {number} seconds - The time, in seconds.
 * @param {number} index - Which of the place's lamps it is, from 0.
 * @param {number} night - How dark it is, 0–1.
 * @returns {number} How brightly a street lamp burns. Each burns oil and wavers a little,
 *   out of step with the next.
 */
export function streetLamp(seconds, index, night) {
  return LAMP_POWER * night
    * (1 + LAMP_WAVER * Math.sin(seconds * 8.3 + index * 2.1) * Math.sin(seconds * 5.1 + index))
}

/**
 * @param {number} day - How much daylight there is, 0–1.
 * @param {number} sun - How much of the sun the sky lets through, 0–1.
 * @returns {number} How bright the daylight that comes in at a room's door is.
 */
export function doorDaylight(day, sun) {
  return DOOR_DAYLIGHT * day * sun
}

/**
 * Says how strong the patches of sun under one wall's windows are. Sun through a window
 * lays a bright patch on the floor: from the east windows in the morning and the west
 * ones in the afternoon.
 *
 * @param {number} side - Which wall: -1 for the one at negative x, 1 for the other.
 * @param {number} sunX - The x of the direction toward the sun, -1 to 1.
 * @param {number} day - How much daylight there is, 0–1.
 * @param {number} sun - How much of the sun the sky lets through, 0–1.
 * @returns {number} The patches' strength, 0–1.
 */
export function sunPool(side, sunX, day, sun) {
  const facing = Math.max(0, sunX * side)

  return POOL_GLOW * facing * day * Math.max(0, sun - POOL_FROM) / 0.7
}
