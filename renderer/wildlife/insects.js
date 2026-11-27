// @ts-check

import * as THREE from 'three'
import { createInsectSwarm, GLOW_COLOR, SWARM, WING_COLORS } from './insect-swarm.js'

/**
 * Fills the air near the avatar with small life: butterflies over the grass by day and
 * fireflies blinking in the dark. Which are out and where each is comes from the rule in
 * `insect-swarm.js`; this draws them, each turned to face the camera.
 *
 * @param {THREE.Scene} scene - Scene to add the insects to.
 * @param {(x: number, z: number) => number} groundAt - Ground height at a point, all in
 *   meters.
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(dt: number, camera: THREE.Camera, x: number, z: number, terrain: string,
 *   day: number, calm: number) => void} Call each frame with the avatar's position in
 *   meters, the terrain underfoot, how much daylight there is and how calm and dry the
 *   air is, each 0–1.
 */
export function createInsects(scene, groundAt, map) {
  const material = new THREE.MeshBasicMaterial({
    side: THREE.DoubleSide,
    transparent: true,
    depthWrite: false,
  })
  const wings = new THREE.BufferGeometry()

  // Two wings meeting at the body, so an insect is never a square.
  wings.setAttribute('position', new THREE.Float32BufferAttribute([
    0, 0, 0, -0.5, 0.5, 0, -0.5, -0.35, 0,
    0, 0, 0, 0.5, -0.35, 0, 0.5, 0.5, 0,
  ], 3))

  const mesh = new THREE.InstancedMesh(wings, material, SWARM)
  const swarm = createInsectSwarm(map)
  const colors = Array.from({ length: SWARM }, (_, index) =>
    new THREE.Color(WING_COLORS[index % WING_COLORS.length]))
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const size = new THREE.Vector3()
  const glow = new THREE.Color(GLOW_COLOR)

  mesh.frustumCulled = false
  scene.add(mesh)

  return (dt, camera, x, z, terrain, day, calm) => {
    const shown = swarm(dt, x, z, terrain, day, calm, groundAt)

    material.blending = shown.night ? THREE.AdditiveBlending : THREE.NormalBlending
    mesh.visible = shown.visible

    shown.insects.forEach((insect, index) => {
      position.set(insect.x, insect.y, insect.z)
      size.set(insect.width, insect.height, insect.depth)
      mesh.setMatrixAt(index, matrix.compose(position, camera.quaternion, size))
      mesh.setColorAt(index, shown.night ? glow : colors[index])
    })

    mesh.instanceMatrix.needsUpdate = true

    if (mesh.instanceColor) {
      mesh.instanceColor.needsUpdate = true
    }
  }
}
