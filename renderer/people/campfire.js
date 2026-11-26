// @ts-check

import * as THREE from 'three'
import {
  FIRE_LIGHT, FIRE_LIGHT_COLOR, FIRE_LIGHT_DECAY, FIRE_LIGHT_REACH, FLAME_COLOR,
} from './campfire-burn.js'

/**
 * Builds a camp for the night: a fire of a few crossed logs with its flame and light, a
 * low tent behind it and a bedroll. How the fire burns is the rule in `campfire-burn.js`.
 *
 * @param {THREE.Scene} scene - Scene to add the fire to.
 * @returns {{ group: THREE.Group, flame: THREE.Mesh, light: THREE.PointLight }} The fire.
 */
export function lightCampfire(scene) {
  const group = new THREE.Group()
  const wood = new THREE.MeshStandardMaterial({ color: '#3a2a1c', roughness: 1 })
  const flame = new THREE.Mesh(
    new THREE.ConeGeometry(0.2, 0.6, 7),
    new THREE.MeshBasicMaterial({ color: FLAME_COLOR }),
  )
  const light = new THREE.PointLight(
    FIRE_LIGHT_COLOR, FIRE_LIGHT, FIRE_LIGHT_REACH, FIRE_LIGHT_DECAY,
  )

  for (const turn of [0, 1.05, 2.1]) {
    const log = new THREE.Mesh(new THREE.CylinderGeometry(0.06, 0.07, 0.8, 6), wood)

    log.rotation.set(Math.PI / 2, 0, turn)
    log.position.y = 0.07
    group.add(log)
  }

  // Behind the fire, a low tent of oiled cloth to sleep under, and a bedroll beside it.
  const cloth = new THREE.MeshStandardMaterial({ color: '#9a8a66', roughness: 1, flatShading: true })
  const tent = new THREE.Mesh(new THREE.ConeGeometry(1.05, 1.25, 4), cloth)
  const roll = new THREE.Mesh(
    new THREE.CylinderGeometry(0.13, 0.13, 0.75, 8),
    new THREE.MeshStandardMaterial({ color: '#6a4a3a', roughness: 1 }),
  )

  tent.position.set(1.9, 0.62, -1.3)
  tent.rotation.y = Math.PI / 4
  tent.scale.set(1, 1, 1.5)
  tent.castShadow = true
  roll.position.set(-1.3, 0.13, -0.9)
  roll.rotation.set(Math.PI / 2, 0, 0.5)
  group.add(tent, roll)

  flame.position.y = 0.36
  light.position.y = 0.7
  group.add(flame, light)
  scene.add(group)

  return { group, flame, light }
}
