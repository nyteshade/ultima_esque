// @ts-check

import * as THREE from 'three'
import { createCharacter } from './character/character.js'
import { frameLength } from './frame-step.js'
import { lampGlass } from './models/glass.js'

/** Speeds in tiles per second. Ground speeds are multiplied by the terrain's speed class. */
const WALK_SPEED = 0.5
const RUN_SPEED = 3
const FLY_SPEED = 5
const FLY_BOOST_SPEED = 100

/** How high the avatar hovers above the ground or sea while flying, in meters. */
const FLY_CLEARANCE = 30

/**
 * How far below the surface a swimmer's feet are, in meters. A swimmer lies forward in
 * the water, so this is much less than its height.
 */
const FLOAT_DEPTH = 0.55

/** Steepest slope the avatar can climb on foot, as rise over run. About 52 degrees. */
export const MAX_CLIMB = 1.3

/**
 * The share of open-ground speed taken where a speed class gives none: the avatar wades
 * and swims where the walk grid says nothing moves.
 */
const SPEED_WHERE_NONE = 0.45

/** How long a notice such as "can't land here" stays up, in seconds. */
const NOTICE_SECONDS = 2

/**
 * @typedef {object} AvatarState
 * @property {number} x - Position across the map, in tiles. Not wrapped.
 * @property {number} y - Position down the map, in tiles. Not wrapped.
 * @property {number} altitude - Height of the avatar's feet, in meters.
 * @property {number} speed - Current speed, in tiles per second.
 * @property {boolean} flying - True while flying.
 * @property {boolean} swimming - True while the avatar is afloat, out of its depth.
 * @property {number} [heading] - Which way the avatar faces, in radians about the
 *   vertical.
 * @property {boolean} submerged - True while the avatar's head is under the sea.
 * @property {string} notice - Short message for the HUD, or an empty string.
 */

/**
 * @typedef {object} Avatar
 * @property {import('three').Group} mesh - The figure.
 * @property {import('./character/character.js').Character['animate']} pose - Moves the
 *   figure's limbs for a frame, for when something else is moving it, as indoors.
 * @property {AvatarState} state - Where the avatar is and what it is doing.
 * @property {() => void} takeOff - Starts flying.
 * @property {() => void} land - Returns to the ground, if the ground below is walkable.
 * @property {(x: number, y: number, facing: number) => void} place - Sets the avatar down
 *   at a place, in tiles, on the ground there, facing a way, in radians: how a waystone's
 *   gate delivers it.
 * @property {(dt: number, intent: { x: number, y: number }, running: boolean,
 *   cameraYaw: number, depth?: number) => void} update - Advances the avatar by `dt`
 *   seconds. `depth` is 1 to dive and -1 to rise while swimming.
 */

/**
 * Creates the avatar: a jointed figure that moves freely over the terrain.
 *
 * On the ground it is stopped by the world's walkability data and slides along
 * boundaries. The sea doesn't stop it: it wades in, and once out of its depth it swims
 * at the surface, rising and falling with the tide and the swell as the surface does. A
 * swimmer can dive as far as the seabed and comes back up on its own.
 * While flying it hovers above the terrain and nothing blocks it.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {import('./collision.js').Collision} collision - Collision checks.
 * @param {{ x: number, y: number }} start - Starting position, in tiles.
 * @param {import('./sea.js').Sea} sea - The sea at this moment: a swimmer floats in its
 *   surface, wherever the tide and the swell have carried that. The same sea `collision`
 *   was made with.
 * @returns {Avatar} The avatar.
 */
export function createAvatar(world, sampler, collision, start, sea) {
  const { tileSizeMeters: ts, speedClasses, seaLevel } = world.manifest
  const character = createCharacter()
  const mesh = character.group

  // A traveller's kit, hung from the belt so it moves with the body: a satchel on the
  // left hip and, on the right, the lantern whose light goes with the avatar at night.
  const leather = new THREE.MeshStandardMaterial({ color: '#6a4a2e', roughness: 0.9 })
  const satchel = new THREE.Mesh(new THREE.BoxGeometry(0.1, 0.22, 0.26), leather)
  const flap = new THREE.Mesh(new THREE.BoxGeometry(0.11, 0.1, 0.28), leather)
  const lantern = new THREE.Mesh(new THREE.BoxGeometry(0.09, 0.14, 0.09), lampGlass)
  const cap = new THREE.Mesh(new THREE.ConeGeometry(0.075, 0.05, 4), leather)

  satchel.position.set(-0.25, 0.9, 0.02)
  flap.position.set(-0.25, 0.98, 0.02)
  lantern.position.set(0.25, 0.86, 0.06)
  cap.position.set(0.25, 0.955, 0.06)
  cap.rotation.y = Math.PI / 4
  mesh.children[0].add(satchel, flap, lantern, cap)
  /** @type {AvatarState} */
  const state = {
    x: start.x,
    y: start.y,
    altitude: collision.groundAt(start.x, start.y) * ts,
    speed: 0,
    flying: false,
    swimming: false,
    submerged: false,
    notice: '',
  }
  let heading = 0
  let dive = 0
  let grade = 1
  let noticeLeft = 0
  // How far the sea's surface stood above mean sea level where the avatar was last
  // frame, in meters, and whether the water bore the avatar then: afloat, or on a floe.
  let riseBefore = sea.riseAt(start.x * ts, start.y * ts)
  let borneBefore = false

  /**
   * @param {number} x - Where the avatar is, in tiles.
   * @param {number} y - Where the avatar is, in tiles.
   * @returns {number} The share of open-ground speed the ground there allows. Where the
   *   walk grid says nothing moves, the avatar still wades and swims, at `SPEED_WHERE_NONE`.
   * @throws {RangeError} When there is no speed class to read: a coordinate is not a
   *   finite number, or the walk grid names a class the manifest does not list.
   */
  const speedMultiplierAt = (x, y) => {
    const index = sampler.speedClassAt(x, y)

    if (index === undefined) {
      throw new RangeError(
        `no speed class at (${x}, ${y}): both coordinates must be finite numbers`,
      )
    }

    if (!speedClasses[index]) {
      throw new RangeError(
        `the grid names speed class ${index}, and the manifest lists only ${
          speedClasses.length} speed classes`,
      )
    }

    return speedClasses[index].multiplier || SPEED_WHERE_NONE
  }

  return {
    mesh,
    state,
    pose: character.animate,
    takeOff: () => {
      state.flying = true
    },
    place: (x, y, facing) => {
      state.x = x
      state.y = y
      state.altitude = collision.groundAt(x, y) * ts
      heading = facing
      borneBefore = false
    },
    land: () => {
      if (!state.flying) {
        return
      }

      if (collision.blocked(state.x, state.y)) {
        state.notice = "can't land here"
        noticeLeft = NOTICE_SECONDS

        return
      }

      state.flying = false
    },
    update: (measured, intent, running, cameraYaw, depth = 0) => {
      const dt = frameLength(measured)
      const length = Math.hypot(intent.x, intent.y)
      const speedBefore = state.speed

      state.speed = 0
      noticeLeft -= dt

      if (noticeLeft <= 0) {
        state.notice = ''
      }

      if (length > 0) {
        const dirX = (-Math.sin(cameraYaw) * intent.y + Math.cos(cameraYaw) * intent.x) / length
        const dirZ = (-Math.cos(cameraYaw) * intent.y - Math.sin(cameraYaw) * intent.x) / length
        const multiplier = speedMultiplierAt(state.x, state.y)
        const speed = state.flying
          ? (running ? FLY_BOOST_SPEED : FLY_SPEED)
          : (running ? RUN_SPEED : WALK_SPEED) * multiplier * grade
        const step = speed * dt
        const moved = state.flying
          ? { x: state.x + dirX * step, y: state.y + dirZ * step }
          : collision.move(state.x, state.y, dirX * step, dirZ * step)
        const run = Math.hypot(moved.x - state.x, moved.y - state.y) * ts
        const from = collision.footingAt(state.x, state.y)
        const to = collision.footingAt(moved.x, moved.y)
        // Only the ground slopes. A floe and a deck are level, and getting onto or off
        // one (from the shallows onto the ice, from the ice onto the side of a bridge) is
        // a step up or down however short the stride that takes it, not a slope.
        const onTheGround = from.surface === 'ground' && to.surface === 'ground'
        const rise = state.flying || state.swimming || run < 1e-4 || !onTheGround
          ? 0
          : (to.height - from.height) * ts / run

        // Climbing is slow and coming down is quick, and a slope too steep to stand on
        // can't be climbed at all.
        grade += (Math.min(1.15, Math.max(0.3, 1 - rise * 0.9)) - grade) * Math.min(1, dt * 6)

        if (rise > MAX_CLIMB) {
          moved.x = state.x
          moved.y = state.y
          state.notice = 'too steep'
          noticeLeft = NOTICE_SECONDS
        }

        const target = Math.atan2(dirX, dirZ)
        const turn = Math.atan2(Math.sin(target - heading), Math.cos(target - heading))

        // The distance covered over the time it took. In a frame of no length no time
        // passed and nothing moved, which measures no speed: it stays what it was.
        state.speed = dt > 0 ? Math.hypot(moved.x - state.x, moved.y - state.y) / dt : speedBefore
        state.x = moved.x
        state.y = moved.y
        heading += turn * Math.min(1, dt * 12)
      }

      const footing = collision.footingAt(state.x, state.y)
      const ground = footing.height
      // Where the sea's surface stands here and now: the tide and the swell carry it
      // above and below mean sea level, and a swimmer floats in it, not at the mean.
      const rise = sea.riseAt(state.x * ts, state.y * ts)
      const surface = seaLevel * ts + rise
      const afloat = surface - FLOAT_DEPTH

      state.swimming = !state.flying && ground * ts < afloat - 0.05

      // A swimmer goes down while diving and drifts back up to the surface otherwise.
      dive = state.swimming
        ? Math.min(
          afloat - ground * ts,
          Math.max(0, dive + (depth > 0 ? 2.4 : -1.2 + depth * 1.6) * dt),
        )
        : 0

      const wanted = state.flying
        ? Math.max(ground, seaLevel) * ts + FLY_CLEARANCE
        : state.swimming ? afloat - dive : ground * ts

      // What the water bears, a swimmer clear of the bed or someone on a floe, it carries
      // up and down as it moves: the avatar's height follows where it should be from where
      // the water has now put it, so it rides the swell instead of trailing after it.
      const borne = !state.flying
        && ((state.swimming && dive < afloat - ground * ts) || footing.surface === 'ice')

      if (borne && borneBefore) {
        state.altitude += rise - riseBefore
      }

      riseBefore = rise
      borneBefore = borne
      state.altitude += (wanted - state.altitude) * Math.min(1, dt * (state.flying ? 3 : 14))
      state.submerged = state.altitude < surface - (state.swimming ? 0.95 : 1.6)
      character.animate(
        dt,
        state.speed * ts,
        state.flying ? 'flying' : state.swimming ? 'swimming' : 'ground',
      )
      mesh.position.set(state.x * ts, state.altitude, state.y * ts)
      mesh.rotation.y = heading
      state.heading = heading
    },
  }
}
