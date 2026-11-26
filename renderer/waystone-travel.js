// @ts-check

import { createGateTravel } from './gate-travel.js'
import { LUNAR_DAYS } from './moon.js'
import { createGateLights } from './waystone-gate-lights.js'
import { gateRings, gateSky } from './waystone-gates.js'

/**
 * Sets the gates at the waystones to work in the world outside: draws them, carries the
 * avatar through the one it steps into, fades the view across and says what the HUD says
 * of the gate at hand. The rules are in `gate-travel.js`, which joins `waystone-gates.js`
 * and `gate-crossing.js`, and in `gate-light.js`.
 *
 * @param {object} parts
 * @param {any} parts.manifest - The world manifest.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} parts.sampler - World lookups.
 * @param {import('./collision.js').Collision} parts.collision - Collision checks, for
 *   somewhere to stand beside the stone arrived at.
 * @param {import('./avatar.js').Avatar} parts.avatar - The avatar.
 * @param {import('three').Scene} parts.scene - Scene of the world outside.
 * @returns {{ update: (dt: number, light: import('./daylight.js').Daylight,
 *   seconds: number) => string,
 *   rings: import('./waystone-gates.js').GateRings }} `update` is called each frame out
 *   in the world with the frame's length, the light of the sky and the frame's time, and
 *   returns what the HUD says of the nearest gate, or an empty string.
 */
export function createWaystoneTravel({ manifest, sampler, collision, avatar, scene }) {
  const rings = gateRings(manifest.landmarks, LUNAR_DAYS)
  const travel = createGateTravel(manifest, sampler, rings)
  const drawGates = createGateLights(scene, manifest, rings)
  const veil = document.createElement('div')

  // The veil the view fades through on the way across: over the picture, under the HUD.
  veil.style.cssText = 'position:fixed;inset:0;background:#05060c;opacity:0;pointer-events:none'
  document.body.append(veil)

  return {
    rings,
    update: (dt, light, seconds) => {
      const { state } = avatar
      const sky = gateSky(light)
      const step = travel.update(
        dt,
        { x: state.x, y: state.y, heading: state.heading ?? 0, flying: state.flying,
          swimming: state.swimming },
        sky,
        light.hour,
        collision.blocked,
      )

      if (step.arrival) {
        avatar.place(step.arrival.x, step.arrival.y, step.arrival.heading)
      }

      veil.style.opacity = String(step.dark)
      drawGates(state.x, state.y, sky, seconds)

      return step.notice
    },
  }
}
