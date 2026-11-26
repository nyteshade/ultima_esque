// @ts-check

import * as THREE from 'three'
import {
  createShootingStars, starPlace, STREAK_LENGTH, STREAK_WIDTH,
} from './shooting-star.js'

/**
 * Creates shooting stars: now and then on a clear night, a short bright streak crosses
 * part of the sky and is gone.
 *
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1, which the
 *   streaks are drawn from. `Math.random` when left out.
 * @returns {{ mesh: THREE.Mesh, update: (camera: THREE.Camera, dt: number,
 *   night: number) => void }} The streak. `night` is how dark and clear the sky is, 0–1;
 *   below about a half no shooting stars are seen.
 */
export function createMeteors(random = () => Math.random()) {
  const shape = new THREE.PlaneGeometry(1, 1)
  const position = shape.getAttribute('position')
  const colors = new Float32Array(position.count * 3)

  // The head, at +x, is bright and the tail fades to nothing behind it. The streak is
  // added to the picture, so black is the same as clear.
  for (let i = 0; i < position.count; i++) {
    const bright = position.getX(i) > 0 ? 1 : 0

    colors.set([bright, bright, bright], i * 3)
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
  const path = new THREE.Vector3()
  const along = new THREE.Vector3()
  // When one comes, where it starts and how it runs is the rule in `shooting-star.js`.
  const stars = createShootingStars(random)

  mesh.visible = false
  mesh.renderOrder = -6

  return {
    mesh,
    update: (camera, dt, night) => {
      const star = stars(dt, night)

      mesh.visible = star.visible

      if (!mesh.visible) {
        return
      }

      path.fromArray(star.path)
      mesh.position.fromArray(starPlace(star, camera.position.toArray()))
      mesh.lookAt(camera.position)

      // Turn the streak, which now faces the camera, to lie along its path on the sky.
      mesh.rotateZ(Math.atan2(
        along.copy(path).applyQuaternion(mesh.quaternion.clone().invert()).y,
        along.x,
      ))
      mesh.scale.set(STREAK_LENGTH, STREAK_WIDTH, 1)
      material.opacity = star.opacity
    },
  }
}
