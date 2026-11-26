// @ts-check

import * as THREE from 'three'
import { NUMBERS_PER_CORNER } from './blade-clump-shape.js'
import { flowerClumpShape } from './flower-clump-shape.js'

/**
 * Builds one small stand of wildflowers: a few thin stems, each topped by a flower head
 * made of two crossed petals so it shows from every side. Where the stems stand and how
 * each is shaped is the rule in `flower-clump-shape.js`. The heads are white, so the
 * clump's tint alone decides their color, and the stems are dark, so the same tint leaves
 * them looking like stems.
 *
 * @returns {THREE.BufferGeometry} The stand, with its roots at y = 0.
 */
export function buildFlowerClump() {
  const { positions, colors } = flowerClumpShape()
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
