// @ts-check

import * as THREE from 'three'
import { model, part } from '../paint.js'
import { roundOff } from '../round-off.js'

/**
 * A menhir: one tall leaning stone, weathered and lichened, inside a ring of small ones.
 *
 * @returns {import('three').BufferGeometry} The model.
 */
export function menhir() {
  const ring = Array.from({ length: 7 }, (_, i) => {
    const turn = i / 7 * Math.PI * 2
    const size = 0.4 + (i * 37 % 5) * 0.06

    return part(new THREE.IcosahedronGeometry(size, 2), '#8f8b84', {
      x: Math.cos(turn) * 2.8,
      y: size * 0.55,
      z: Math.sin(turn) * 2.8,
      sy: 0.8 + (i % 3) * 0.25,
      rough: 0.2,
      shade: 0.3,
      surface: 'stone',
    })
  })
  // The great stone is rough-hewn: a tall block, thicker at the foot, weathered round
  // at every edge, with lichen up its shaded side.
  const stone = part(new THREE.BoxGeometry(1.5, 8, 1.0, 3, 10, 3), '#9a968e', {
    y: 3.9, rz: 0.07, rough: 0.07, shade: 0.25, surface: 'stone', repeat: 3,
  })
  const lichen = part(new THREE.BoxGeometry(0.9, 2.6, 0.06), '#8f9a6a', {
    x: 0.15, y: 2.4, z: -0.53, rz: 0.07, rough: 0.1,
  })

  return roundOff(model([stone, lichen, ...ring]))
}
