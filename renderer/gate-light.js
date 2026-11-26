// @ts-check

// The plain rule of the light the gates at the waystones give: which gates are seen from
// a place, where each oval of light stands, how bright it is as it wavers and what colour,
// and the lamp at the nearest one that lights the ground about it. `waystone-gates.js`
// says which gates are open; `waystone-gate-lights.js` draws what this file answers.
// Imported by relative paths, so this file loads under Node and the rule can be tested
// there. `native/rules/src/waystone_gates/gate_lights.rs` is the same rule in Rust.

import { nearestWrappedDelta } from '../shared/wrap.mjs'
import { gateState } from './waystone-gates.js'

/**
 * How wide and how tall a gate's oval of light is, in meters: a doorway a traveller of
 * 1.8 m walks through upright with room over the head, and twice as tall as it is wide.
 */
export const GATE_WIDTH = 1.7
export const GATE_HEIGHT = 3.4

/**
 * How high the middle of the oval stands above the stone's foot, in meters: half the
 * oval's height and 0.4 m, so its lowest point clears the ground the stone stands in.
 */
export const GATE_LIFT = 2.1

/** Gates farther off than this, in meters, are not drawn: 90 tiles of Meridian's 10 m. */
export const GATE_SEEN_FROM = 900

/**
 * How bright the lamp of the nearest gate is fully open, as three.js counts a point
 * light's intensity; how far it reaches, in meters; and how fast it falls off with
 * distance (three.js's `decay`). Carried from the browser's picture, where they were set
 * by eye and have no derivation: a drawing side with another measure of light matches
 * the browser's picture, not these numbers.
 */
export const LAMP_FULL = 26
export const LAMP_REACH = 22
export const LAMP_DECAY = 1.6

/**
 * How fast the light of a gate wavers, in radians a second (a slow breath of about five
 * seconds), and by how much of itself: it never falls below 76% of its full light.
 */
export const WAVER_RATE = 1.3
export const WAVER = 0.12

/**
 * @typedef {object} GateLight
 * @property {number} stone - The stone's place in `rings.stones`.
 * @property {number[]} position - Where the middle of the oval stands, in meters, as
 *   `[x, y, z]` with y up: the copy of the stone nearest the viewer round the map.
 * @property {number} meters - How far the stone is from the viewer over the ground.
 * @property {number} light - How bright the gate is at this moment, 0–1: how far open it
 *   stands, wavering.
 * @property {number[]} color - The colour to draw the oval in: the moon's glow times
 *   `light`, as linear red, green and blue.
 * @property {number[]} glow - The colour of its light at full, from `gateGlow`.
 */

/**
 * @typedef {object} GateLamp
 * @property {number} stone - The stone the lamp is at.
 * @property {number[]} position - Where it stands, in meters: the middle of that gate.
 * @property {number[]} color - Its colour: the gate's glow.
 * @property {number} intensity - How bright it is: `LAMP_FULL` times the gate's light.
 */

/**
 * Says everything there is to draw of the gates this frame.
 *
 * @param {{ widthTiles: number, heightTiles: number, tileSizeMeters: number,
 *   landmarks: { height: number }[] }} manifest - The world manifest.
 * @param {import('./waystone-gates.js').GateRings} rings - From `gateRings`.
 * @param {number} x - Where the viewer is across the map, in tiles. Need not be wrapped.
 * @param {number} y - Where the viewer is down the map, in tiles.
 * @param {{ sunHeight: number, moonHeight: number, moonPhase: number }} sky - As for
 *   `gateState`.
 * @param {number} seconds - The frame's time, in seconds, which the light wavers by.
 * @returns {{ gates: GateLight[], lamp: GateLamp | null }} Every gate that is open and
 *   within `GATE_SEEN_FROM`, in the order of the stones, and the lamp at the nearest of
 *   them (of two as near as each other, the first), or `null` when none is seen.
 */
export function gateLights(manifest, rings, x, y, sky, seconds) {
  const ts = manifest.tileSizeMeters
  /** @type {GateLight[]} */
  const gates = []
  /** @type {GateLamp | null} */
  let lamp = null
  let nearest = Infinity

  rings.stones.forEach((stone, index) => {
    const dx = nearestWrappedDelta(stone.x, x, manifest.widthTiles)
    const dy = nearestWrappedDelta(stone.y, y, manifest.heightTiles)
    const meters = Math.hypot(dx, dy) * ts
    const state = gateState(rings, index, sky)

    if (!(state.open > 0 && meters < GATE_SEEN_FROM)) {
      return
    }

    const light = state.open * (1 - WAVER + WAVER * Math.sin(seconds * WAVER_RATE + index))
    const position = [
      (x + dx) * ts,
      manifest.landmarks[stone.landmark].height * ts + GATE_LIFT,
      (y + dy) * ts,
    ]

    gates.push({
      stone: index,
      position,
      meters,
      light,
      color: state.glow.map((part) => part * light),
      glow: state.glow,
    })

    if (meters < nearest) {
      nearest = meters
      lamp = { stone: index, position, color: state.glow, intensity: LAMP_FULL * light }
    }
  })

  return { gates, lamp }
}
