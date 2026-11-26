// @ts-check

import * as THREE from 'three'
import { createCharacter } from './character/character.js'
import { lampGlass } from './models/glass.js'
import {
  ANGLER_AT, ANGLER_LOOK, beamSweep, GULL_PERCH, GULL_POSTS, gullShift, gullTurn, harbourSite,
  KEEPER_LOOK, KEEPER_TURN, PIER_LANTERN_AT, PIER_LANTERN_SIZE, ROD,
} from './harbour-fittings.js'
import { buildHarbour } from './models/harbour.js'
import { buildBeams, buildLighthouse, LAMP_HEIGHT } from './models/lighthouse.js'
import { modelMaterial } from './models/paint.js'
import { GULLS_UNTIL, outOfDoors, POSTS_UNTIL } from './out-of-doors.js'
import { outlook } from './weather/outlook.js'
import { buildGull } from './wildlife/gull.js'

/** Light of a lighthouse beam: added to the picture, so it brightens what is behind it. */
const beamMaterial = new THREE.MeshBasicMaterial({
  color: '#fff1c4',
  transparent: true,
  opacity: 0,
  blending: THREE.AdditiveBlending,
  depthWrite: false,
  side: THREE.DoubleSide,
})

/** The lighthouse models, built the first time one is needed and shared after that. */
let lighthouse = /** @type {THREE.BufferGeometry | null} */ (null)
let beams = /** @type {THREE.BufferGeometry | null} */ (null)

/** The pier model, built the first time one is needed and shared after that. */
let harbour = /** @type {THREE.BufferGeometry | null} */ (null)

/**
 * Builds the harbour of a coastal settlement: a pier running out from the nearest shore
 * with a boat moored to it, someone fishing off the end and a lantern on the last post.
 * A town's harbour also has a lighthouse, whose beams sweep round after dark.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @param {number} cx - Chunk column the landmark is in.
 * @param {number} cy - Chunk row the landmark is in.
 * @returns {THREE.Mesh | null} The pier, positioned relative to the chunk's corner in
 *   meters, or `null` if the landmark is no port or has no water near enough.
 *   `userData.tick` is a function to call each frame with the time.
 */
export function buildChunkHarbour(manifest, sampler, landmark, cx, cy) {
  const site = harbourSite(manifest, sampler, landmark, cx, cy)

  if (!site) {
    return null
  }

  const pier = new THREE.Mesh(harbour ??= buildHarbour(), modelMaterial)

  pier.position.set(site.x, site.y, site.z)
  pier.rotation.y = site.turn
  pier.name = `${landmark.name} pier`
  pier.castShadow = true

  // Someone is usually fishing off the end of it, and a lantern hangs on the last
  // post for boats coming in after dark.
  const angler = createCharacter(ANGLER_LOOK)
  const rod = new THREE.Mesh(
    new THREE.CylinderGeometry(ROD.tip, ROD.butt, ROD.length, 5),
    modelMaterial,
  )
  const lantern = new THREE.Mesh(
    new THREE.BoxGeometry(PIER_LANTERN_SIZE.x, PIER_LANTERN_SIZE.y, PIER_LANTERN_SIZE.z),
    lampGlass,
  )

  angler.group.position.set(ANGLER_AT.x, ANGLER_AT.y, ANGLER_AT.z)
  rod.position.set(ROD.x, ROD.y, ROD.z)
  rod.rotation.x = ROD.tilt
  angler.group.add(rod)
  lantern.position.set(PIER_LANTERN_AT.x, PIER_LANTERN_AT.y, PIER_LANTERN_AT.z)
  pier.add(angler.group, lantern)

  // A gull or two sits on the posts by day, shifting from foot to foot.
  const gulls = GULL_POSTS.map(([gx, gz], n) => {
    const gull = buildGull()

    gull.position.set(gx, GULL_PERCH, gz)
    gull.rotation.y = gullTurn(n)
    pier.add(gull)

    return gull
  })

  /** @type {((seconds: number) => void) | null} */
  let sweepTick = null
  /** @type {THREE.Group | null} */
  let watchman = null

  // A town with a harbour keeps a light for it, a little way along the shore from the
  // pier, where the ground is above the tide.
  if (site.lighthouse) {
    const tower = new THREE.Mesh(lighthouse ??= buildLighthouse(), modelMaterial)
    const lamp = new THREE.Mesh(new THREE.CylinderGeometry(0.8, 0.8, 1.5, 10), lampGlass)
    const sweep = new THREE.Mesh(beams ??= buildBeams(), beamMaterial)

    // The pier is the parent, so the tower is placed in the pier's own frame.
    tower.position.set(site.lighthouse.x, site.lighthouse.y, site.lighthouse.z)
    tower.castShadow = true
    lamp.position.y = LAMP_HEIGHT
    sweep.position.y = LAMP_HEIGHT
    sweep.frustumCulled = false
    tower.add(lamp, sweep)
    pier.add(tower)

    // The keeper takes the air outside the door by day.
    if (site.keeper) {
      const keeper = createCharacter(KEEPER_LOOK)

      keeper.group.position.set(site.keeper.x, site.keeper.y, site.keeper.z)
      keeper.group.rotation.y = KEEPER_TURN
      pier.add(keeper.group)
      watchman = keeper.group
    }

    sweepTick = (/** @type {number} */ seconds) => {
      const beam = beamSweep(lampGlass.emissiveIntensity, seconds)

      beamMaterial.opacity = beam.opacity
      sweep.visible = beam.shown
      sweep.rotation.y = beam.turn
    }
  }

  pier.userData.tick = (/** @type {number} */ seconds) => {
    // The angler goes home when the lamps are well lit or the rain sets in, and is back
    // when it is light and dry.
    angler.group.visible = outOfDoors(lampGlass.emissiveIntensity, outlook.fall, POSTS_UNTIL)

    if (watchman) {
      watchman.visible = angler.group.visible
    }

    gulls.forEach((gull, n) => {
      const shift = gullShift(seconds, n)

      gull.visible = outOfDoors(lampGlass.emissiveIntensity, outlook.fall, GULLS_UNTIL)
      gull.rotation.z = shift.tip
      gull.position.y = shift.y
    })
    sweepTick?.(seconds)
  }

  return pier
}
