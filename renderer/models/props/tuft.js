// @ts-check

import * as THREE from 'three'
import { model, part } from '../paint.js'

/**
 * A tuft of blades fanned out from one point. Used for grass and reeds.
 *
 * @param {number} blades - How many blades.
 * @param {number} height - Blade height, in meters.
 * @param {number} lean - How far blades tip outward, in radians.
 * @param {string[]} colors - Blade colors, used in turn.
 * @param {string} [tip] - Color of a seed head on every other blade.
 * @returns {THREE.BufferGeometry} The model.
 */
export function tuft(blades, height, lean, colors, tip) {
  const parts = []

  for (let i = 0; i < blades; i++) {
    const turn = i / blades * Math.PI * 2
    const tall = height * (0.7 + 0.3 * ((i * 7) % 5) / 4)
    const reach = Math.sin(lean) * tall / 2

    const blade = new THREE.ConeGeometry(height * 0.07, tall, 3, 1, true)

    parts.push(part(blade, colors[i % colors.length], {
      x: Math.cos(turn) * (0.06 + reach),
      y: Math.cos(lean) * tall / 2,
      z: Math.sin(turn) * (0.06 + reach),
      rz: -Math.cos(turn) * lean,
      rx: Math.sin(turn) * lean,
    }))

    if (tip && i % 2 === 0) {
      parts.push(part(new THREE.CylinderGeometry(0.05, 0.05, 0.28, 4), tip, {
        x: Math.cos(turn) * (0.06 + reach * 2),
        y: Math.cos(lean) * tall - 0.1,
        z: Math.sin(turn) * (0.06 + reach * 2),
      }))
    }
  }

  return model(parts)
}
