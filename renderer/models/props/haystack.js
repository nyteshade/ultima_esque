// @ts-check

import * as THREE from 'three'
import { model, part } from '../paint.js'

/**
 * A haystack: a round stack with upright sides, thatched to a point so the rain runs off,
 * and a pole through the middle that the hay was built up round.
 *
 * @param {number} radius - Radius at the foot, in meters.
 * @returns {THREE.BufferGeometry} The model, standing on y = 0.
 */
export function haystack(radius) {
  const hay = '#cdb45e'
  const thatch = '#b89f4e'

  return model([
    part(new THREE.CylinderGeometry(radius * 1.06, radius * 0.92, radius * 0.95, 11), hay, {
      y: radius * 0.475, rough: 0.12, shade: 0.25,
    }),
    part(new THREE.ConeGeometry(radius * 1.16, radius * 1.05, 11), thatch, {
      y: radius * 1.45, rough: 0.1, shade: 0.25,
    }),
    part(new THREE.CylinderGeometry(0.03, 0.03, radius * 0.5, 5), '#5a4630', {
      y: radius * 2.15,
    }),
  ])
}
