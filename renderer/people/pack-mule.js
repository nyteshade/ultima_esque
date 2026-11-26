// @ts-check

import * as THREE from 'three'
import { buildGrazer } from '../wildlife/grazer.js'

/**
 * Makes a pack mule with a load on its back.
 *
 * @param {THREE.Scene} scene - Scene to add the mule to.
 * @param {number} mx - Where it starts, in tiles.
 * @param {number} my - Where it starts, in tiles.
 * @returns {any} The mule and where it is.
 */
export function loadPackMule(scene, mx, my) {
  const mule = buildGrazer({ coat: '#6b5a48', belly: '#8a7a66', size: 1.05, horns: false })
  const pack = new THREE.Mesh(
    new THREE.BoxGeometry(0.75, 0.42, 0.9),
    new THREE.MeshStandardMaterial({ color: '#a8935e', roughness: 0.95 }),
  )

  pack.position.y = 1.32
  pack.castShadow = true
  mule.group.add(pack)
  scene.add(mule.group)

  return { ...mule, x: mx, y: my, stride: 0 }
}
