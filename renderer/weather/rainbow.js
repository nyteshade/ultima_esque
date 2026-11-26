// @ts-check

import * as THREE from 'three'
import {
  BOW_INNER, BOW_OUTER, BOW_RINGS, bowColor, bowGlow, bowMiddle,
} from './rainbow-bow.js'

/**
 * Creates the rainbow: a ring of color 42 degrees out from the point directly opposite
 * the sun, which is where sunlight comes back out of falling rain. Whatever part of the
 * ring stands above the land is the bow.
 *
 * @returns {{ mesh: THREE.Mesh, update: (camera: THREE.Camera, sun: THREE.Vector3,
 *   strength: number) => void }} The bow. `sun` is the unit vector toward the sun and
 *   `strength` is how bright the bow is, 0–1.
 */
export function createRainbow() {
  const inner = BOW_INNER
  const outer = BOW_OUTER
  const shape = new THREE.RingGeometry(inner, outer, 96, BOW_RINGS)
  const position = shape.getAttribute('position')
  const colors = new Float32Array(position.count * 3)
  const color = new THREE.Color()

  for (let i = 0; i < position.count; i++) {
    const across = (Math.hypot(position.getX(i), position.getY(i)) - inner) / (outer - inner)

    color.set(bowColor(across))
    colors.set([color.r, color.g, color.b], i * 3)
  }

  shape.setAttribute('color', new THREE.BufferAttribute(colors, 3))

  const material = new THREE.MeshBasicMaterial({
    vertexColors: true,
    transparent: true,
    blending: THREE.AdditiveBlending,
    depthWrite: false,
    fog: false,
    side: THREE.DoubleSide,
  })
  const mesh = new THREE.Mesh(shape, material)

  mesh.renderOrder = -2
  mesh.visible = false

  return {
    mesh,
    update: (camera, sun, strength) => {
      const glow = bowGlow(strength)

      mesh.visible = glow.visible

      if (!mesh.visible) {
        return
      }

      mesh.position.fromArray(bowMiddle(camera.position.toArray(), sun.toArray()))
      mesh.lookAt(camera.position)
      material.opacity = glow.opacity
    },
  }
}
