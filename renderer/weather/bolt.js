// @ts-check

import * as THREE from 'three'
import { boltFoot, boltGlow, KINKS, layBolt } from './bolt-path.js'

/**
 * Creates the bolt seen when lightning strikes: a jagged line from the cloud to the
 * ground somewhere off in the distance, with one fork, shown for as long as the flash.
 *
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1, which a
 *   bolt's bearing and kinks are drawn from. `Math.random` when left out.
 * @returns {{ mesh: THREE.Mesh, strike: (camera: THREE.Camera, seconds: number) => void,
 *   update: (flash: number) => void }} The bolt. Call `strike` when lightning strikes,
 *   with the delay before its thunder in seconds, which sets how far off it is drawn.
 *   Call `update` each frame with how bright the flash is, 0–1.
 */
export function createBolt(random = () => Math.random()) {
  // Two ribbons, the trunk and a fork, each a strip of quads facing the camera.
  const strips = 2
  const points = (KINKS + 1) * 2 * strips
  const position = new Float32Array(points * 3)
  const index = []

  for (let strip = 0; strip < strips; strip++) {
    const base = strip * (KINKS + 1) * 2

    for (let i = 0; i < KINKS; i++) {
      const a = base + i * 2

      index.push(a, a + 1, a + 2, a + 1, a + 3, a + 2)
    }
  }

  const geometry = new THREE.BufferGeometry()
  const attribute = new THREE.BufferAttribute(position, 3)

  geometry.setAttribute('position', attribute)
  geometry.setIndex(index)

  const material = new THREE.MeshBasicMaterial({
    color: '#e8ecff',
    transparent: true,
    opacity: 0,
    blending: THREE.AdditiveBlending,
    depthWrite: false,
    fog: false,
    side: THREE.DoubleSide,
  })
  const mesh = new THREE.Mesh(geometry, material)

  mesh.visible = false
  mesh.frustumCulled = false
  // After the overcast veil and the haze band, which would otherwise be painted over it.
  mesh.renderOrder = -3

  /**
   * Writes one ribbon's corners: a pair either side of each point of its path.
   *
   * @param {number} strip - Which ribbon.
   * @param {number[][]} path - Its points, as `[across, height, half]` from `layBolt`.
   */
  const ribbon = (strip, path) => {
    const base = strip * (KINKS + 1) * 6

    path.forEach(([at, height, thin], i) => {
      position.set([at - thin, height, 0, at + thin, height, 0], base + i * 6)
    })
  }

  return {
    mesh,
    strike: (camera, seconds) => {
      // How far off, which way and by what path is the rule in `bolt-path.js`.
      const bolt = layBolt(seconds, random)

      ribbon(0, bolt.trunk)
      ribbon(1, bolt.fork)
      attribute.needsUpdate = true
      mesh.position.set(...boltFoot(bolt, camera.position.x, camera.position.y, camera.position.z))
      mesh.rotation.y = bolt.bearing
    },
    update: (flash) => {
      const glow = boltGlow(flash)

      material.opacity = glow.opacity
      mesh.visible = glow.visible
    },
  }
}
