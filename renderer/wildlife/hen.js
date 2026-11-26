// @ts-check

import * as THREE from 'three'

/**
 * Builds a hen: a round body, a small head with a comb and a tail.
 *
 * @param {string} color - Feather color.
 * @returns {THREE.Group} The hen, standing on y = 0 and facing +z.
 */
export function buildHen(color) {
  const hen = new THREE.Group()
  const feathers = new THREE.MeshStandardMaterial({ color, roughness: 0.95 })
  const red = new THREE.MeshStandardMaterial({ color: '#b5352a', roughness: 0.8 })
  const body = new THREE.Mesh(new THREE.SphereGeometry(0.13, 8, 6), feathers)
  const head = new THREE.Mesh(new THREE.SphereGeometry(0.06, 7, 5), feathers)
  const comb = new THREE.Mesh(new THREE.BoxGeometry(0.02, 0.05, 0.06), red)
  const tail = new THREE.Mesh(new THREE.ConeGeometry(0.07, 0.16, 5), feathers)

  body.position.y = 0.17
  body.scale.set(0.9, 0.85, 1.2)
  head.position.set(0, 0.3, 0.13)
  comb.position.set(0, 0.37, 0.13)
  tail.position.set(0, 0.26, -0.16)
  tail.rotation.x = -0.9
  hen.add(body, head, comb, tail)
  hen.traverse((child) => {
    child.castShadow = true
  })

  return hen
}
