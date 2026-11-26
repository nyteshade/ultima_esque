// @ts-check

import * as THREE from 'three'
import { model, part } from '../paint.js'

/**
 * A dead tree: a bare tapering trunk with three stub branches.
 *
 * @param {number} height - Total height, in meters.
 * @returns {THREE.BufferGeometry} The model.
 */
export function deadTree(height) {
  const bark = '#6e6457'
  /**
   * @param {number} at - Where the branch leaves the trunk, as a share of its height.
   * @param {number} turn - Direction around the trunk, in radians.
   * @param {number} length - Branch length, in meters.
   * @returns {THREE.BufferGeometry} One painted branch.
   */
  const branch = (at, turn, length) =>
    part(new THREE.CylinderGeometry(0.04, 0.09, length, 5), bark, {
      x: Math.cos(turn) * length * 0.35,
      y: height * at + length * 0.3,
      z: Math.sin(turn) * length * 0.35,
      rz: -Math.cos(turn) * 0.9,
      rx: Math.sin(turn) * 0.9,
      surface: 'bark',
    })

  return model([
    part(new THREE.CylinderGeometry(0.06, 0.24, height, 6), bark, {
      y: height / 2,
      rz: 0.06,
      surface: 'bark',
      repeat: height / 2,
    }),
    branch(0.5, 0.4, height * 0.35),
    branch(0.65, 2.6, height * 0.3),
    branch(0.78, 4.4, height * 0.22),
  ])
}
