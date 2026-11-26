// @ts-check

// The plain rule of a traveller among the gates, frame by frame: the gate at hand, whether
// it takes them, the fade across, where they are set down and what the HUD says. It joins
// `waystone-gates.js` (which gates are open and where they lead) to `gate-crossing.js`
// (stepping through), so whatever draws the world calls one thing a frame.
// `waystone-travel.js` does so in the browser. Imported by relative paths, so this file
// loads under Node and the rule can be tested there.
// `native/rules/src/gate_crossing/gate_travel.rs` is the same rule in Rust.

import { arrivalGround, arrivalSpot, createGateCrossing, GATE_RADIUS } from './gate-crossing.js'
import { gateNotice, gateState, nearestGate } from './waystone-gates.js'

/**
 * @typedef {object} GateTraveller
 * @property {number} x - Where they are across the map, in tiles.
 * @property {number} y - Where they are down the map, in tiles.
 * @property {number} heading - The way they face, in radians about the vertical.
 * @property {boolean} flying - True while they fly.
 * @property {boolean} swimming - True while they swim.
 */

/**
 * @typedef {object} GateTravelStep
 * @property {number} dark - How far the view is faded to black, 0–1.
 * @property {{ x: number, y: number, heading: number } | null} arrival - On the one frame
 *   the traveller crosses: where to set them down, in tiles, and the way they then face.
 *   Otherwise `null`.
 * @property {string} notice - What the HUD says of the gate at hand, or an empty string.
 * @property {number} stone - The nearest stone's place in `rings.stones`, or -1.
 * @property {number} meters - How far off it is, in meters.
 */

/**
 * Follows one traveller among the gates.
 *
 * @param {{ widthTiles: number, heightTiles: number, tileSizeMeters: number,
 *   seaLevel: number }} manifest - The world manifest.
 * @param {{ heightAt: (tx: number, ty: number) => number,
 *   blockedAt: (tx: number, ty: number) => number }} sampler - World lookups.
 * @param {import('./waystone-gates.js').GateRings} rings - From `gateRings`.
 * @returns {{ update: (dt: number, traveller: GateTraveller,
 *   sky: { sunHeight: number, moonHeight: number, moonPhase: number }, hour: number,
 *   blocked: (x: number, y: number) => boolean) => GateTravelStep,
 *   state: ReturnType<typeof createGateCrossing>['state'] }} `update` is called each frame
 *   out in the world with the frame's length in seconds (as `frameLength` takes it), the
 *   traveller, the sky (`gateSky` of the daylight), the hour of the day and what says
 *   whether something solid stands at a place, in tiles. `state` is the crossing's, for
 *   tests.
 */
export function createGateTravel(manifest, sampler, rings) {
  const crossing = createGateCrossing()

  return {
    state: crossing.state,
    update: (dt, traveller, sky, hour, blocked) => {
      const standable = (/** @type {number} */ x, /** @type {number} */ y) =>
        arrivalGround(manifest, sampler, x, y) && !blocked(x, y)
      const beside = (/** @type {number} */ stone) =>
        arrivalSpot(manifest, rings.stones[stone], traveller.heading, standable)
      const near = nearestGate(manifest, rings, traveller.x, traveller.y)
      const gate = near.stone < 0 ? null : gateState(rings, near.stone, sky)
      // Somewhere to stand at the far stone is looked for only once the traveller is at
      // this one: a gate with nowhere to set a traveller down takes nobody.
      const leads = gate && gate.destination >= 0 && near.meters < GATE_RADIUS
        && beside(gate.destination) !== null
      const step = crossing.update(dt, {
        stone: near.stone,
        meters: near.meters,
        open: gate ? gate.open : 0,
        destination: gate && leads ? gate.destination : -1,
        afoot: !traveller.flying && !traveller.swimming,
      })

      return {
        dark: step.dark,
        arrival: step.arrive >= 0 ? beside(step.arrive) : null,
        notice: gateNotice(rings, near, sky, hour),
        stone: near.stone,
        meters: near.meters,
      }
    },
  }
}
