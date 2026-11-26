// @ts-check

import * as THREE from 'three'
import { smoothstep } from '/shared/noise.mjs'
import { frameLength } from './frame-step.js'
import { LUNAR_DAYS } from './moon.js'

/** How long a full day lasts, in real seconds. One game hour passes each minute. */
const DAY_SECONDS = 24 * 60

/**
 * @typedef {object} Daylight
 * @property {number} hour - Time of day, 0–24.
 * @property {number} days - Whole days that have passed.
 * @property {number} moonPhase - Phase of the moon: 0 new, 0.5 full, back to new at 1.
 * @property {number} day - How much daylight there is: 0 at night, 1 by mid-morning.
 * @property {number} dusk - How strong the sunrise or sunset glow is, 0–1.
 * @property {THREE.Vector3} sun - Unit vector toward the sun. It points below the horizon
 *   at night.
 * @property {THREE.Vector3} moon - Unit vector toward the moon, opposite the sun.
 * @property {THREE.Color} lightColor - Color of the sunlight or moonlight.
 * @property {number} lightLevel - Strength of that light, as a share of noon sun.
 * @property {number} ambient - Sky light, as a share of midday.
 * @property {THREE.Color} horizon - Color of the horizon and of distant haze.
 */

/**
 * Creates the cycle of day and night.
 *
 * The sun rises in the east at 06:00, climbs to the south at noon and sets in the west at
 * 18:00. Its light warms toward orange near the horizon. After dark the moon, opposite
 * the sun, takes over as a dim blue light, so the night still has shape and shadows.
 *
 * @param {THREE.Vector3} lightDirection - Kept pointing toward whichever of the sun and
 *   moon is lighting the world. The shadow light reads it.
 * @returns {{ update: (dt: number) => Daylight, skip: (hours: number) => void }} `update`
 *   advances the clock by a frame of `dt` seconds, as `frameLength` takes it, and returns
 *   the light right now. `skip` jumps the clock forward.
 */
export function createDaylight(lightDirection) {
  const noon = new THREE.Color('#fff0d2')
  const low = new THREE.Color('#ff9a5a')
  const moonlight = new THREE.Color('#9db4ff')
  const dayHorizon = new THREE.Color('#c4d8ec')
  const nightHorizon = new THREE.Color('#0a101c')
  const glow = new THREE.Color('#f0a56a')
  /** @type {Daylight} */
  const state = {
    hour: 10,
    day: 1,
    days: 3,
    moonPhase: 0.4,
    dusk: 0,
    sun: new THREE.Vector3(),
    moon: new THREE.Vector3(),
    lightColor: new THREE.Color(),
    lightLevel: 1,
    ambient: 1,
    horizon: new THREE.Color(),
  }

  return {
    skip: (hours) => {
      state.hour += hours

      while (state.hour >= 24) {
        state.hour -= 24
        state.days++
      }
    },
    update: (dt) => {
      state.hour += frameLength(dt) / DAY_SECONDS * 24

      if (state.hour >= 24) {
        state.hour -= 24
        state.days++
      }

      state.moonPhase = ((state.days + state.hour / 24) / LUNAR_DAYS) % 1

      // A full moon lights the night; a new moon leaves it to the stars.
      const moonlit = 0.2 + 0.8 * (0.5 - 0.5 * Math.cos(state.moonPhase * Math.PI * 2))

      const turn = (state.hour - 6) / 24 * Math.PI * 2
      const height = Math.sin(turn)

      state.sun.set(Math.cos(turn), height * 0.92, 0.38).normalize()
      state.moon.copy(state.sun).multiplyScalar(-1).setZ(0.38).normalize()
      state.day = smoothstep(-0.24, 0.2, height)
      state.dusk = Math.max(0, 1 - Math.abs(height + 0.02) / 0.3)

      if (height > -0.04) {
        lightDirection.copy(state.sun).setY(Math.max(0.06, state.sun.y)).normalize()
        state.lightColor.lerpColors(low, noon, smoothstep(0, 0.45, height))
        state.lightLevel = smoothstep(-0.04, 0.3, height)
      }
      else {
        lightDirection.copy(state.moon).setY(Math.max(0.2, state.moon.y)).normalize()
        state.lightColor.copy(moonlight)
        state.lightLevel = 0.36 * moonlit * (1 - smoothstep(-0.26, -0.04, height))
      }

      state.ambient = 0.2 + 0.08 * moonlit + 0.8 * state.day
      // The afterglow dies with the light: an orange horizon under a black sky would make
      // distant hills glow.
      state.horizon.lerpColors(nightHorizon, dayHorizon, state.day)
        .lerp(glow, state.dusk * 0.6 * Math.sqrt(state.day))

      return state
    },
  }
}
