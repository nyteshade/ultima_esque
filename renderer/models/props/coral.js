// @ts-check

import * as THREE from 'three'
import { model, part } from '../paint.js'

/**
 * Branching coral: a short stem that forks into upturned fingers.
 *
 * @param {string} color - Coral color.
 * @param {number} fingers - How many fingers.
 * @returns {THREE.BufferGeometry} The model.
 */
export function branchCoral(color, fingers) {
  const parts = [part(new THREE.CylinderGeometry(0.16, 0.22, 0.5, 6), color, { y: 0.25 })]

  for (let finger = 0; finger < fingers; finger++) {
    const turn = finger / fingers * Math.PI * 2
    const length = 0.7 + 0.35 * ((finger * 3) % 4) / 3

    parts.push(part(new THREE.CylinderGeometry(0.05, 0.1, length, 5), color, {
      x: Math.cos(turn) * 0.32,
      y: 0.55 + length / 2,
      z: Math.sin(turn) * 0.32,
      rz: -Math.cos(turn) * 0.45,
      rx: Math.sin(turn) * 0.45,
      shade: 0.35,
    }))
  }

  return model(parts)
}

/**
 * Brain coral: a low, lumpy dome.
 *
 * @param {string} color - Coral color.
 * @returns {THREE.BufferGeometry} The model.
 */
export function domeCoral(color) {
  return model([
    part(new THREE.IcosahedronGeometry(0.7, 1), color, {
      y: 0.3,
      sy: 0.65,
      rough: 0.1,
      shade: 0.4,
      surface: 'leaf',
    }),
  ])
}
