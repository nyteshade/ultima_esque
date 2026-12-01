// @ts-check

import * as THREE from 'three'
import { frameLength } from './frame-step.js'
import { fieldOfViewDegrees, halfHeightTangent } from './view-field.js'

/** View widths of the three zoom presets, in tiles. */
export const ZOOM_PRESETS = Object.freeze({ near: 4, middle: 11, far: 64 })

/** Closest the camera comes to the avatar, in meters. */
const MIN_DISTANCE = 2.5

/**
 * The lowest the camera may be above the ground, or above the sea, under it, in meters:
 * enough that neither is cut away in front of the lens.
 */
const CLEARANCE = 1.2

/**
 * How much higher the camera is tried each time the ground blocks its line of sight, in
 * radians.
 */
const PITCH_STEP = 0.04

const MIN_PITCH = 0.12

/** How far up or down the first-person view can tilt, in radians. */
const FIRST_PERSON_PITCH = 1.35
const MAX_PITCH = 1.45

/**
 * @typedef {object} CameraEnvironment
 * @property {(x: number, z: number) => number} clearanceAt - Lowest height the camera may
 *   be at over a point, in meters.
 * @property {number} maxDistance - Farthest the camera may be from the avatar, in meters.
 * @property {(position: THREE.Vector3, focus: THREE.Vector3) => void} confine - Moves a
 *   camera position back inside the space, in place. `focus` is what the camera is
 *   looking at, so the camera can be drawn in along its line of sight.
 * @property {number} yaw - Orbit angle to start at, in radians.
 * @property {number} pitch - Pitch to start at, in radians above level.
 */

/**
 * @typedef {object} CameraRig
 * @property {THREE.PerspectiveCamera} camera - The camera.
 * @property {() => number} yaw - Current orbit angle, in radians.
 * @property {() => number} distance - Current distance from the avatar, in meters.
 * @property {() => number} viewWidthTiles - How many tiles the view spans at the avatar.
 * @property {(widthTiles: number) => void} setViewWidth - Zooms to span this many tiles.
 * @property {() => boolean} firstPerson - True while looking through the avatar's eyes.
 * @property {() => void} toggleFirstPerson - Switches between first and third person.
 * @property {(environment: CameraEnvironment | null) => void} setEnvironment - Puts the
 *   camera in an enclosed space such as a room, or back outdoors with `null`. The camera
 *   jumps to its new subject instead of gliding there.
 * @property {(aspect: number) => void} resize - Call when the canvas changes shape.
 * @property {(dt: number, look: { dx: number, dy: number, wheel: number },
 *   target: THREE.Vector3) => void} update - Advances the camera by `dt` seconds.
 */

/**
 * Creates a third-person camera that orbits behind the avatar.
 *
 * Dragging orbits and scrolling zooms. The camera follows smoothly and collides with the
 * terrain: it pulls in or rises instead of going through a hill.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {number} aspect - The picture's width over its height. The rig is given it when
 *   it is made, because a zoom is a width in tiles and the distance that shows that width
 *   depends on the picture's shape: a rig that did not yet know its shape would turn the
 *   first `setViewWidth` into the wrong distance.
 * @returns {CameraRig} The rig.
 */
export function createCameraRig(world, sampler, aspect) {
  const { tileSizeMeters: ts, seaLevel } = world.manifest
  const camera = new THREE.PerspectiveCamera(fieldOfViewDegrees(aspect), aspect, 0.5, 4000)
  const focus = new THREE.Vector3()
  /** Tangent of half the view's height, for the picture's shape now. */
  const tanHalf = () => halfHeightTangent(camera.aspect)
  let yaw = 0.6
  let pitch = 0.55
  let wanted = 30
  let current = 30
  let started = false
  let lift = 0
  let firstPerson = false
  let stride = 0
  let outdoorsView = { yaw, pitch }

  const distanceFor = (/** @type {number} */ widthTiles) =>
    widthTiles * ts / (2 * tanHalf() * camera.aspect)
  /** @type {CameraEnvironment | null} */
  let indoors = null
  /** True while the avatar is under the sea, when the camera may follow it down. */
  const submerged = () => focus.y < seaLevel * ts - 0.3
  /** Lowest height the camera itself may be at over a point, in meters. */
  const clearanceAt = (/** @type {number} */ x, /** @type {number} */ z) =>
    (indoors
      ? indoors.clearanceAt(x, z)
      : Math.max(submerged() ? -Infinity : seaLevel, sampler.heightAt(x / ts, z / ts)) * ts
        + CLEARANCE)
  /**
   * Lowest height the line of sight may pass at over a point, in meters. Out of doors
   * only the ground is in its way. The sea is not: the line starts at the avatar's eyes
   * and rises from there, so it never meets a surface the eyes are above, and the eyes
   * of someone swimming or wading are nearer the surface than the camera may sit. Held
   * to the camera's clearance over the sea, the line was "blocked" from its first step
   * and the camera driven overhead. The sea still sets how low the camera sits.
   */
  const sightClearanceAt = (/** @type {number} */ x, /** @type {number} */ z) =>
    (indoors ? indoors.clearanceAt(x, z) : sampler.heightAt(x / ts, z / ts) * ts + CLEARANCE)

  /**
   * Walks the line from the focus toward the camera and finds where terrain blocks it.
   *
   * @param {number} atPitch - Pitch of the line, in radians above level.
   * @param {number} length - Length of the line, in meters.
   * @returns {number} Distance to the first blocked sample, or `length` if clear.
   */
  const blockedAlong = (atPitch, length) => {
    const dirX = Math.sin(yaw) * Math.cos(atPitch)
    const dirY = Math.sin(atPitch)
    const dirZ = Math.cos(yaw) * Math.cos(atPitch)
    const steps = 24

    for (let s = 1; s <= steps; s++) {
      const along = length * s / steps

      if (focus.y + dirY * along
        < sightClearanceAt(focus.x + dirX * along, focus.z + dirZ * along)) {
        return length * (s - 1) / steps
      }
    }

    return length
  }

  return {
    camera,
    yaw: () => yaw,
    distance: () => current,
    viewWidthTiles: () => current * 2 * tanHalf() * camera.aspect / ts,
    setViewWidth: (widthTiles) => {
      wanted = Math.max(MIN_DISTANCE, distanceFor(widthTiles))
    },
    firstPerson: () => firstPerson,
    toggleFirstPerson: () => {
      firstPerson = !firstPerson
      pitch = firstPerson ? 0 : Math.max(MIN_PITCH, pitch)
      started = false
    },
    setEnvironment: (environment) => {
      const wasIndoors = indoors !== null

      indoors = environment
      started = false
      lift = 0

      if (environment) {
        outdoorsView = wasIndoors ? outdoorsView : { yaw, pitch }
        yaw = environment.yaw
        pitch = firstPerson ? 0 : environment.pitch
      }
      else {
        yaw = outdoorsView.yaw
        pitch = outdoorsView.pitch
      }
    },
    resize: (aspect) => {
      camera.aspect = aspect
      camera.fov = fieldOfViewDegrees(aspect)
      camera.updateProjectionMatrix()
    },
    update: (measured, look, target) => {
      const dt = frameLength(measured)

      yaw -= look.dx * 0.005
      pitch = Math.min(MAX_PITCH, Math.max(
        firstPerson ? -FIRST_PERSON_PITCH : MIN_PITCH,
        pitch + look.dy * 0.004,
      ))
      wanted = Math.min(
        distanceFor(ZOOM_PRESETS.far),
        Math.max(MIN_DISTANCE, wanted * Math.exp(look.wheel * 0.0012)),
      )
      current += (wanted - current) * Math.min(1, dt * 6)

      if (started) {
        focus.lerp(target, Math.min(1, dt * 10))
      }
      else {
        focus.copy(target)
        started = true
      }

      if (firstPerson) {
        const level = Math.cos(pitch)

        stride += Math.min(1, target.distanceTo(focus) * 8) * dt * 9
        camera.position.copy(target)
        camera.position.y += Math.sin(stride) * 0.035 * Math.min(1, target.distanceTo(focus) * 20)
        focus.copy(target)
        camera.lookAt(
          target.x - Math.sin(yaw) * level,
          target.y - Math.sin(pitch),
          target.z - Math.cos(yaw) * level,
        )

        return
      }

      const span = indoors ? Math.min(current, indoors.maxDistance) : current
      let clearPitch = pitch
      let reach = span

      // Counted by whole steps, each pitch worked out from its number, so that the pitch
      // tried does not drift from a multiple of the step above where the drag left it.
      for (let step = 1; clearPitch < MAX_PITCH && blockedAlong(clearPitch, span) < span; step++) {
        clearPitch = pitch + step * PITCH_STEP
      }

      if (clearPitch >= MAX_PITCH) {
        reach = Math.max(2, blockedAlong(MAX_PITCH, span))
      }

      lift += (Math.min(MAX_PITCH, clearPitch) - pitch - lift) * Math.min(1, dt * 8)

      const used = Math.min(MAX_PITCH, pitch + lift)
      const dirX = Math.sin(yaw) * Math.cos(used)
      const dirY = Math.sin(used)
      const dirZ = Math.cos(yaw) * Math.cos(used)

      camera.position.set(focus.x + dirX * reach, focus.y + dirY * reach, focus.z + dirZ * reach)
      camera.position.y = Math.max(
        camera.position.y,
        clearanceAt(camera.position.x, camera.position.z),
      )

      // The camera never sits in the surface of the sea, where the water would be cut
      // away in front of the lens: following a diver, it stays properly under.
      if (!indoors && submerged() && Math.abs(camera.position.y - seaLevel * ts - 0.4) < 1.1) {
        camera.position.y = seaLevel * ts - 0.7
      }

      if (indoors) {
        indoors.confine(camera.position, focus)
      }

      camera.lookAt(focus)
    },
  }
}
