// @ts-check

import * as THREE from 'three'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { createCameraRig, ZOOM_PRESETS } from '../../../renderer/camera.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { createWalkWorld } from '../walk-world.mjs'

/** Length of a frame at 120 frames a second, and at 30, in seconds. */
const FRAME = 1 / 120
const SLOW_FRAME = 1 / 30

/**
 * Frame lengths no clock should give, and an hour: not a number, without end either way,
 * backwards, and far longer than the longest step.
 */
const NO_CLOCK = [NaN, Infinity, -Infinity, -FRAME, 3600]

/** How far above the avatar's feet the camera looks, in meters. Same value as main.js. */
const EYE_HEIGHT = 1.5

/** How far below the surface a swimmer's feet are, in meters. Same value as avatar.js. */
const FLOAT_DEPTH = 0.55

/** The picture's width over its height on the display this is built on, and on a tall window. */
const WIDE = 3456 / 2234
const TALL = 0.6

/** A view width, in tiles, narrower than the camera can come near enough to show. */
const NEAREST = 0.1

/**
 * The lowest the camera may sit above the sea, in meters, and how far above its feet a
 * swimmer's eyes are less how far under the surface its feet are. Same values as in
 * camera.js and as `EYE_HEIGHT - FLOAT_DEPTH` here.
 */
const SEA_CLEARANCE = 1.2
const SWIMMER_EYES = EYE_HEIGHT - FLOAT_DEPTH

/**
 * The camera counts as low behind its subject when it stands less than this above level,
 * in radians.
 */
const LOW = 0.6

/**
 * One stretch of a scripted session with the camera.
 *
 * @typedef {object} Stretch
 * @property {number} frames - How many frames it lasts.
 * @property {number} dt - Length of each frame, in seconds.
 * @property {[number, number]} from - Where the avatar is when it starts, in tiles.
 * @property {[number, number]} to - Where the avatar is when it ends, in tiles.
 * @property {number} [dive] - How far under the sea the avatar's feet are, in meters;
 *   left out, the avatar stands on the ground or floats at the surface.
 * @property {[number, number, number]} [look] - Pointer drag across and down and scroll,
 *   each frame.
 * @property {['resize' | 'setViewWidth' | 'toggleFirstPerson', number]} [command] -
 *   Something done once, before the stretch's first frame, with the number it is given.
 */

/**
 * Sessions with the camera over the made-up walking world. Between them they follow the
 * avatar over open ground, up among mountains that get in the way of the view, out to
 * sea and under it, orbit and zoom to both limits, and look through the avatar's eyes.
 *
 * Each is `[aspect, stretches]`: the picture's shape the rig is made for, then what is
 * done with it.
 *
 * @type {Record<string, [number, Stretch[]]>}
 */
const SESSIONS = {
  'following a walk at the middle zoom, then orbiting and zooming': [WIDE, [
    { frames: 60, dt: FRAME, from: [1, 12.5], to: [2, 12.5],
      command: ['setViewWidth', ZOOM_PRESETS.middle] },
    { frames: 90, dt: FRAME, from: [2, 12.5], to: [3, 13], look: [7, 0, 0] },
    { frames: 60, dt: FRAME, from: [3, 13], to: [3, 13], look: [-11, 3, 40] },
    { frames: 60, dt: FRAME, from: [3, 13], to: [3.2, 13], look: [0, -9, -120] },
    { frames: 40, dt: FRAME, from: [3.2, 13], to: [3.2, 13], look: [2, 60, 0],
      command: ['setViewWidth', ZOOM_PRESETS.near] },
  ]],
  'up among the mountains at the far zoom, the view kept clear of the ground': [WIDE, [
    { frames: 120, dt: FRAME, from: [16.4, 19.6], to: [16.4, 21.5], look: [0, -8, 0],
      command: ['setViewWidth', ZOOM_PRESETS.far] },
    { frames: 120, dt: FRAME, from: [16.4, 21.5], to: [18, 23], look: [9, 0, 0] },
    { frames: 60, dt: SLOW_FRAME, from: [18, 23], to: [18, 23.8], look: [-25, -2, -300] },
    { frames: 60, dt: FRAME, from: [18, 23.8], to: [18, 23.8], look: [0, 0, 500],
      command: ['setViewWidth', ZOOM_PRESETS.middle] },
  ]],
  'out to sea, a dive with the camera following under, and back up': [TALL, [
    { frames: 90, dt: FRAME, from: [7.5, 6.5], to: [5, 6.5] },
    { frames: 60, dt: FRAME, from: [5, 6.5], to: [4.6, 6.6], dive: 0.3, look: [3, -6, 0] },
    { frames: 90, dt: FRAME, from: [4.6, 6.6], to: [4.4, 6.8], dive: 1.6, look: [3, 1, 0] },
    { frames: 60, dt: FRAME, from: [4.4, 6.8], to: [4.4, 6.8], dive: 2.4, look: [0, 5, -60] },
    { frames: 90, dt: FRAME, from: [4.4, 6.8], to: [4.5, 6.8], dive: 2.4, look: [2, -3, -200] },
    { frames: 90, dt: FRAME, from: [4.5, 6.8], to: [4.6, 6.6], dive: FLOAT_DEPTH,
      look: [0, -4, 0] },
    { frames: 60, dt: FRAME, from: [4.6, 6.6], to: [4.6, 6.6], dive: FLOAT_DEPTH,
      look: [5, 6, 90] },
  ]],
  "through the avatar's eyes, looking all the way up and down": [WIDE, [
    { frames: 30, dt: FRAME, from: [1, 12.5], to: [1.2, 12.5] },
    { frames: 60, dt: FRAME, from: [1.2, 12.5], to: [2.4, 12.6], look: [4, 0, 0],
      command: ['toggleFirstPerson', 0] },
    { frames: 40, dt: FRAME, from: [2.4, 12.6], to: [2.4, 12.6], look: [0, 14, 30] },
    { frames: 80, dt: FRAME, from: [2.4, 12.6], to: [2.9, 12.2], look: [-6, -14, 0] },
    { frames: 60, dt: FRAME, from: [2.9, 12.2], to: [3.1, 12.2], look: [1, 2, 0],
      command: ['toggleFirstPerson', 0] },
  ]],
  // A swimmer's eyes are 0.95 m above the sea, nearer it than the camera may sit (1.2 m).
  // The camera still stands behind the swimmer, as low as it is dragged, and never in
  // the water.
  'behind a swimmer at the nearest zoom, dragged low, then a window made tall': [WIDE, [
    { frames: 120, dt: FRAME, from: [4.6, 6.6], to: [4.5, 6.7], dive: FLOAT_DEPTH,
      command: ['setViewWidth', NEAREST] },
    { frames: 90, dt: FRAME, from: [4.5, 6.7], to: [4.5, 6.7], dive: FLOAT_DEPTH, look: [6, 0, 0] },
    { frames: 90, dt: FRAME, from: [4.5, 6.7], to: [4.4, 6.8], dive: FLOAT_DEPTH,
      look: [0, -10, 0] },
    { frames: 60, dt: FRAME, from: [4.4, 6.8], to: [4.4, 6.8], dive: FLOAT_DEPTH,
      command: ['resize', TALL] },
    { frames: 90, dt: FRAME, from: [4.4, 6.8], to: [4.4, 6.8], dive: FLOAT_DEPTH,
      command: ['setViewWidth', ZOOM_PRESETS.middle] },
  ]],
  // Each is taken through `frameLength`: the first four as frames of no length, the last
  // as the longest step. Behind the avatar, then through its eyes.
  'frames of lengths no clock should give, and of an hour': [WIDE, [
    { frames: 20, dt: FRAME, from: [1, 12.5], to: [1.3, 12.5], look: [3, 1, 20] },
    ...NO_CLOCK.map((dt) => /** @type {Stretch} */ (
      { frames: 3, dt, from: [1.3, 12.5], to: [1.6, 12.6], look: [2, -1, 30] })),
    { frames: 10, dt: FRAME, from: [1.6, 12.6], to: [1.8, 12.6],
      command: ['toggleFirstPerson', 0] },
    ...NO_CLOCK.map((dt) => /** @type {Stretch} */ (
      { frames: 3, dt, from: [1.8, 12.6], to: [2.1, 12.5], look: [-2, 1, 0] })),
    { frames: 10, dt: FRAME, from: [2.1, 12.5], to: [2.2, 12.5] },
  ]],
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/camera.js',
  tracked: true,
  build() {
    const world = createWalkWorld()
    const sampler = createWorldSampler(world)
    const { tileSizeMeters: ts, seaLevel } = world.manifest
    /** @type {Record<string, import('../table.mjs').FixtureCase[]>} */
    const groups = {}
    /** Every frame's camera as it was, for counting what the sessions reached. */
    const seen = /** @type {import('../table.mjs').FixtureCase[]} */ ([])
    const clearance = (/** @type {number} */ x, /** @type {number} */ z) =>
      Math.max(seaLevel, sampler.heightAt(x / ts, z / ts)) * ts + 1.2

    for (const [name, [aspect, stretches]] of Object.entries(SESSIONS)) {
      const rig = createCameraRig(world, sampler, aspect)
      const target = new THREE.Vector3()
      // The rig aims its camera with `lookAt`; what it aims at is recorded on the way.
      const aim = rig.camera.lookAt.bind(rig.camera)
      /** @type {number[]} */
      let lookAt = []

      rig.camera.lookAt = (/** @type {any} */ x, /** @type {any} */ y, /** @type {any} */ z) => {
        lookAt = typeof x === 'number' ? [x, y, z] : x.toArray()
        aim(x, y, z)
      }

      const cases = []

      for (const { frames, dt, from, to, dive, look = [0, 0, 0], command } of stretches) {
        for (let frame = 0; frame < frames; frame++) {
          const along = frames > 1 ? frame / (frames - 1) : 0
          const tx = from[0] + (to[0] - from[0]) * along
          const ty = from[1] + (to[1] - from[1]) * along
          const feet = dive === undefined
            ? Math.max(sampler.heightAt(tx, ty), seaLevel) * ts
            : seaLevel * ts - dive
          const [verb, value] = frame === 0 && command ? command : ['', 0]

          if (verb === 'resize') {
            rig.resize(value)
          }
          else if (verb === 'setViewWidth') {
            rig.setViewWidth(value)
          }
          else if (verb === 'toggleFirstPerson') {
            rig.toggleFirstPerson()
          }

          target.set(tx * ts, feet + EYE_HEIGHT, ty * ts)
          rig.update(dt, { dx: look[0], dy: look[1], wheel: look[2] }, target)
          const position = rig.camera.position.toArray()

          seen.push({ args: [], result: { position, lookAt, firstPerson: rig.firstPerson(),
            distance: rig.distance(), width: rig.viewWidthTiles() } })
          cases.push({
            args: /** @type {unknown[]} */ (encodeValue(
              [dt, ...look, target.x, target.y, target.z, verb, value],
            )),
            // The camera's place is recorded as what it looks at and the arm from there to
            // the camera. The first has no sine or cosine in it. The second has, and the
            // place it is taken from was rounded at its own size, which may be far larger
            // than the arm (a camera 2 m behind an avatar 600 m from the map's corner) or
            // far smaller (a camera 500 m from an avatar at the corner). So each part of
            // the arm is recorded as a share of the larger of 1 and how far along that
            // axis the camera looks: a last-place difference in either is then judged
            // against the size of the number it arose in.
            result: encodeValue({
              lookAt,
              armShare: position.map((part, axis) =>
                (part - lookAt[axis]) / Math.max(1, Math.abs(lookAt[axis]))),
              yaw: rig.yaw(),
              distance: rig.distance(),
              viewWidthTiles: rig.viewWidthTiles(),
              firstPerson: rig.firstPerson(),
            }),
          })
        }
      }

      groups[name] = cases
    }

    const height = (/** @type {any} */ view) => view.position[1]

    const reach = (/** @type {any} */ view) => Math.hypot(
      view.position[0] - view.lookAt[0],
      view.position[1] - view.lookAt[1],
      view.position[2] - view.lookAt[2],
    )

    covering('camera', seen, {
      // Only the mountains do this now: the sea no longer blocks a line of sight.
      'the camera is drawn in closer than its zoom': [40, (view) =>
        !view.firstPerson && reach(view) < view.distance - 0.01],
      'the camera is raised to clear what is under it': [3, (view) =>
        !view.firstPerson && height(view) === clearance(view.position[0], view.position[2])],
      'the camera is held under the surface': [40, (view) =>
        height(view) === seaLevel * ts - 0.7],
      'the camera is in the eyes': [150, (view) => view.firstPerson],
      'the camera is as near as it comes': [100, (view) => view.distance < 2.6],
      'the camera is close and low behind a swimmer, clear of the sea': [150, (view) =>
        !view.firstPerson && view.distance < 2.6 && reach(view) > view.distance - 0.01
        && Math.abs(view.lookAt[1] - (seaLevel * ts + SWIMMER_EYES)) < 0.01
        && height(view) >= seaLevel * ts + SEA_CLEARANCE
        && Math.asin((height(view) - view.lookAt[1]) / reach(view)) < LOW],
      'the view has settled at the middle zoom and is that many tiles wide': [20, (view) =>
        Math.abs(view.width - ZOOM_PRESETS.middle) < 0.01],
    })

    return {
      presets: encodeValue(ZOOM_PRESETS),
      aspects: encodeValue(Object.fromEntries(
        Object.entries(SESSIONS).map(([name, [aspect]]) => [name, aspect]),
      )),
      groups,
    }
  },
}
