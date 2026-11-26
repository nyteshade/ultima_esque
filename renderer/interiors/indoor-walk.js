// @ts-check

import { createIndoorStep } from './indoor-step.js'

/**
 * Moves the avatar's model around inside a room. Where it goes is decided by
 * `createIndoorStep`; this poses the model and puts it there.
 *
 * @param {import('../avatar.js').Avatar} avatar - The avatar, for its model and limbs.
 * @returns {{ position: { x: number, z: number }, speed: () => number,
 *   moveTo: (x: number, z: number) => void,
 *   update: (dt: number, intent: { x: number, y: number }, running: boolean,
 *   cameraYaw: number, interior: import('./interior.js').Interior) => void }} The walker.
 */
export function createIndoorWalk(avatar) {
  const { mesh } = avatar
  const step = createIndoorStep()

  return {
    position: step.position,
    speed: step.speed,
    moveTo: (x, z) => {
      step.moveTo(x, z)
      mesh.position.set(x, 0, z)
      mesh.rotation.y = step.heading()
    },
    update: (dt, intent, running, cameraYaw, interior) => {
      step.update(dt, intent, running, cameraYaw, interior.blocked)
      avatar.pose(dt, step.speed(), 'ground')
      mesh.position.set(step.position.x, 0, step.position.z)
      mesh.rotation.y = step.heading()
    },
  }
}
