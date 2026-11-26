// @ts-check

import * as THREE from 'three'
import { model, part } from '../paint.js'

/**
 * A cactus: a ribbed column with two upturned arms.
 *
 * @param {number} height - Total height, in meters.
 * @returns {THREE.BufferGeometry} The model.
 */
export function cactus(height) {
  const green = '#5d8a4a'
  /**
   * @param {number} side - -1 for the left arm, 1 for the right.
   * @param {number} at - Where the arm leaves the column, as a share of its height.
   * @param {number} length - Length of the arm's upright, in meters.
   * @returns {THREE.BufferGeometry[]} The arm's elbow and upright.
   */
  const arm = (side, at, length) => [
    part(new THREE.CylinderGeometry(0.15, 0.15, 0.7, 8), green, {
      x: side * 0.45,
      y: height * at,
      rz: Math.PI / 2,
      shade: 0.2,
    }),
    part(new THREE.CapsuleGeometry(0.15, length, 2, 6), green, {
      x: side * 0.78,
      y: height * at + length / 2,
      shade: 0.25,
    }),
  ]

  return model([
    part(new THREE.CapsuleGeometry(0.24, height - 0.48, 2, 7), green, {
      y: height / 2,
      shade: 0.3,
    }),
    ...arm(-1, 0.45, height * 0.32),
    ...arm(1, 0.58, height * 0.26),
  ])
}
