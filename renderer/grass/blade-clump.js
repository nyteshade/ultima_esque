// @ts-check

import * as THREE from 'three'
import { bladeClumpShape, NUMBERS_PER_CORNER } from './blade-clump-shape.js'

/**
 * Builds one clump of grass blades. Every grass instance is a copy of this clump. Where
 * its blades stand and how each is shaped is the rule in `blade-clump-shape.js`.
 *
 * Each blade is a narrow, curved strip with both faces drawn. Its color runs from dark at
 * the root to light at the tip, and its normals point straight up so a blade is lit like
 * the ground it grows from instead of flashing dark when seen from behind.
 *
 * @returns {THREE.BufferGeometry} The clump, with its roots at y = 0.
 */
export function buildBladeClump() {
  const { positions, colors } = bladeClumpShape()
  const geometry = new THREE.BufferGeometry()
  const normals = new Float32Array(positions.length)

  for (let i = 1; i < normals.length; i += NUMBERS_PER_CORNER) {
    normals[i] = 1
  }

  geometry.setAttribute('position', new THREE.Float32BufferAttribute(positions, 3))
  geometry.setAttribute('normal', new THREE.BufferAttribute(normals, 3))
  geometry.setAttribute('color', new THREE.Float32BufferAttribute(colors, 3))

  return geometry
}
