// @ts-check

import * as THREE from 'three'
import { createRainfall, DROP_COUNT, FALL_KINDS, SHOWN_STRIDE, streakLean } from './rainfall.js'

/**
 * Paints one drop or flake: a soft round spot, so a snowflake is never a square and a
 * streak of rain tapers at its ends.
 *
 * @returns {THREE.CanvasTexture} White, fading to nothing at the edge.
 */
function createDropTexture() {
  const canvas = document.createElement('canvas')

  canvas.width = 32
  canvas.height = 32

  const context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext('2d'))
  const spot = context.createRadialGradient(16, 16, 0, 16, 16, 16)

  spot.addColorStop(0, 'rgba(255, 255, 255, 1)')
  spot.addColorStop(0.55, 'rgba(255, 255, 255, 0.9)')
  spot.addColorStop(1, 'rgba(255, 255, 255, 0)')
  context.fillStyle = spot
  context.fillRect(0, 0, 32, 32)

  return new THREE.CanvasTexture(canvas)
}

/**
 * Creates falling rain or snow in a box that follows the camera.
 *
 * Each drop is a small card turned to face the camera, shrunk as it nears the lens so
 * none looms large. A drop that falls out of the box,
 * or is left behind when the camera moves, wraps round to the other side, so the box
 * always looks evenly full.
 *
 * @returns {{ mesh: THREE.InstancedMesh, update: (dt: number, camera: THREE.Camera,
 *   yaw: number, kind: keyof typeof FALL_KINDS, amount: number, wind: number) => void }} The
 *   precipitation. `amount` is how hard it is coming down and `wind` how hard it is
 *   being blown sideways, both 0–1.
 */
export function createPrecipitation() {
  const rain = createRainfall()
  const material = new THREE.MeshBasicMaterial({
    map: createDropTexture(),
    transparent: true,
    depthWrite: false,
    side: THREE.DoubleSide,
  })
  const mesh = new THREE.InstancedMesh(new THREE.PlaneGeometry(1, 1), material, DROP_COUNT)
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const facing = new THREE.Quaternion()
  const near = new THREE.Vector3()
  const up = new THREE.Vector3(0, 1, 0)
  const forward = new THREE.Vector3(0, 0, 1)
  const lean = new THREE.Quaternion()

  mesh.frustumCulled = false
  mesh.count = 0

  return {
    mesh,
    update: (dt, camera, yaw, kind, amount, wind) => {
      const look = FALL_KINDS[kind]
      const eye = camera.position

      // Where each drop is, and how large, is the rule in `rainfall.js`.
      mesh.count = rain.update(dt, eye.x, eye.y, eye.z, kind, amount, wind)
      mesh.visible = mesh.count > 0

      if (!mesh.visible) {
        return
      }

      material.color.set(look.color)
      material.opacity = look.opacity
      facing.setFromAxisAngle(up, yaw)
        .multiply(lean.setFromAxisAngle(forward, streakLean(yaw, wind)))

      for (let i = 0; i < mesh.count; i++) {
        const o = i * SHOWN_STRIDE

        position.set(rain.shown[o], rain.shown[o + 1], rain.shown[o + 2])
        near.set(look.width, look.length, 1).multiplyScalar(rain.shown[o + 3])
        mesh.setMatrixAt(i, matrix.compose(position, facing, near))
      }

      mesh.instanceMatrix.needsUpdate = true
    },
  }
}
