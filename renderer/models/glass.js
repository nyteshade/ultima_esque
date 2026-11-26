// @ts-check

import * as THREE from 'three'
import { abed } from '../interiors/hours.js'
import { FLAME, GLASS_DAY, GLASS_NIGHT, lampGlow, windowGlow } from './lamp-glow.js'

const DAY = new THREE.Color(GLASS_DAY)
const NIGHT = new THREE.Color(GLASS_NIGHT)

/**
 * Shared material for everything that carries a flame behind glass: lanterns on piers,
 * ships and belts, and the lamp of a lighthouse. By day it is dark glass; from dusk till
 * dawn it glows.
 */
export const lampGlass = new THREE.MeshStandardMaterial({
  color: DAY,
  emissive: FLAME,
  emissiveIntensity: 0,
  roughness: 0.25,
})

/**
 * Shared material for window panes on the world map. By day a pane is dark glass; after
 * dark it glows with lamplight from inside, until the household goes to bed.
 */
export const windowGlass = lampGlass.clone()

let asleep = 0

/**
 * @returns {number} How much of every settlement is abed right now, 0–1, as last set by
 *   `lightLamps`.
 */
export function abedNow() {
  return asleep
}

/**
 * Sets the lamps and the window panes for the time of day.
 *
 * @param {number} day - How much daylight there is, 0–1.
 * @param {number} [hour] - The hour of the day, 0–24. Windows go dark in the small hours.
 */
export function lightLamps(day, hour = 12) {
  asleep = abed(hour)
  lampGlass.color.lerpColors(NIGHT, DAY, day)
  lampGlass.emissiveIntensity = lampGlow(day)
  windowGlass.color.copy(lampGlass.color)
  windowGlass.emissiveIntensity = windowGlow(lampGlass.emissiveIntensity, asleep)
}
