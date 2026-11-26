// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rules can be tested there.
import { frameLength } from '../frame-step.js'

/** Walk and run speeds indoors, in meters per second. */
export const WALK_SPEED = 4
export const RUN_SPEED = 11

/** How fast the avatar turns to face the way it walks: the share of the way per second. */
const TURN_RATE = 12

/**
 * Decides where the avatar walks to inside a place.
 *
 * Inside a place the avatar walks on a flat floor in meters, stopped by whatever the
 * place says is solid. Each axis is tried on its own, so the avatar slides along whatever
 * it meets.
 *
 * @returns {{ position: { x: number, z: number }, heading: () => number,
 *   speed: () => number, moveTo: (x: number, z: number) => void,
 *   update: (lasted: number, intent: { x: number, y: number }, running: boolean,
 *   cameraYaw: number, blocked: (x: number, z: number) => boolean) => void }} The walker:
 *   where it is, in meters, which way it faces, in radians, and how fast it moved in the
 *   last frame, in meters per second. `update` is told how long the frame lasted, in
 *   seconds, and takes it as `frameLength` does.
 */
export function createIndoorStep() {
  const position = { x: 0, z: 0 }
  let heading = Math.PI
  let speed = 0

  return {
    position,
    heading: () => heading,
    speed: () => speed,
    moveTo: (x, z) => {
      position.x = x
      position.z = z
      heading = Math.PI
    },
    update: (lasted, intent, running, cameraYaw, blocked) => {
      const dt = frameLength(lasted)
      const length = Math.hypot(intent.x, intent.y)
      const speedBefore = speed

      speed = 0

      if (length > 0) {
        const dirX = (-Math.sin(cameraYaw) * intent.y + Math.cos(cameraYaw) * intent.x) / length
        const dirZ = (-Math.cos(cameraYaw) * intent.y - Math.sin(cameraYaw) * intent.x) / length
        const step = (running ? RUN_SPEED : WALK_SPEED) * dt
        let movedX = 0
        let movedZ = 0
        const target = Math.atan2(dirX, dirZ)
        const turn = Math.atan2(Math.sin(target - heading), Math.cos(target - heading))

        if (!blocked(position.x + dirX * step, position.z)) {
          movedX = dirX * step
          position.x += movedX
        }

        if (!blocked(position.x, position.z + dirZ * step)) {
          movedZ = dirZ * step
          position.z += movedZ
        }

        // The distance covered over the time it took: the steps taken, not the place now
        // less the place before, which is a small difference of two rounded places and
        // loses most of its digits far from the middle of a large place. In a frame of
        // no length no time passed and nothing moved, which measures no speed: it stays
        // what it was.
        speed = dt > 0 ? Math.hypot(movedX, movedZ) / dt : speedBefore
        heading += turn * Math.min(1, dt * TURN_RATE)
      }
    },
  }
}
