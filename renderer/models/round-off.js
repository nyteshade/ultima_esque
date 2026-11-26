// @ts-check

import * as THREE from 'three'

/**
 * Smooths a model's shading by giving every vertex the average normal of all the faces
 * that meet at its position, so a rock looks weathered instead of cut.
 *
 * @param {THREE.BufferGeometry} geometry - The model. Its normals are replaced.
 * @returns {THREE.BufferGeometry} The same geometry.
 */
export function roundOff(geometry) {
  const position = geometry.getAttribute('position')
  const normal = geometry.getAttribute('normal')
  /** @type {Map<string, THREE.Vector3>} */
  const shared = new Map()
  const keyOf = (/** @type {number} */ i) =>
    `${Math.round(position.getX(i) * 500)},${Math.round(position.getY(i) * 500)},`
    + `${Math.round(position.getZ(i) * 500)}`
  const face = new THREE.Vector3()

  for (let i = 0; i < position.count; i++) {
    const key = keyOf(i)
    const sum = shared.get(key) ?? new THREE.Vector3()

    shared.set(key, sum.add(face.fromBufferAttribute(normal, i)))
  }

  for (let i = 0; i < position.count; i++) {
    const smooth = /** @type {THREE.Vector3} */ (shared.get(keyOf(i)))

    face.copy(smooth).normalize()
    normal.setXYZ(i, face.x, face.y, face.z)
  }

  return geometry
}
