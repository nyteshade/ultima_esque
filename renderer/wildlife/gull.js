// @ts-check

import * as THREE from 'three'

const WHITE = new THREE.MeshStandardMaterial({ color: '#f1f0ea', roughness: 0.9 })
const GREY = new THREE.MeshStandardMaterial({ color: '#9aa0a6', roughness: 0.9 })
const BILL = new THREE.MeshStandardMaterial({ color: '#e0a83a', roughness: 0.7 })

/**
 * Builds a gull at rest: a white body with a grey back, a round head and a yellow bill.
 *
 * @returns {THREE.Group} The gull, with its feet at y = -0.1 and facing +z, so that set
 *   0.1 m above a perch it sits on it.
 */
export function buildGull() {
  const gull = new THREE.Group()
  const body = new THREE.Mesh(new THREE.SphereGeometry(0.13, 8, 6), WHITE)
  const head = new THREE.Mesh(new THREE.SphereGeometry(0.065, 7, 5), WHITE)
  const back = new THREE.Mesh(new THREE.SphereGeometry(0.125, 8, 6), GREY)
  const bill = new THREE.Mesh(new THREE.ConeGeometry(0.02, 0.08, 4), BILL)

  body.scale.set(0.8, 0.8, 1.5)
  back.scale.set(0.82, 0.5, 1.5)
  back.position.set(0, 0.05, -0.03)
  head.position.set(0, 0.14, 0.17)
  bill.position.set(0, 0.13, 0.26)
  bill.rotation.x = Math.PI / 2
  gull.add(body, back, head, bill)
  gull.traverse((piece) => {
    piece.castShadow = true
  })

  return gull
}
