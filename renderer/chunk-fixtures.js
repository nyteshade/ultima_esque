// @ts-check

import * as THREE from 'three'
import { createCharacter } from './character/character.js'
import { buildChunkFarmhands } from './chunk-farmhands.js'
import {
  bridgeSites, landmarkSites, MILLER_LOOK, MILLER_TURN, SAILS_START_SPREAD, sailsTurned,
  smokeStrength,
} from './chunk-fixture-sites.js'
import { buildChunkHarbour } from './chunk-harbour.js'
import { buildChunkHedges } from './chunk-hedges.js'
import { buildChunkSignposts } from './chunk-signposts.js'
import { createSmoke } from './interiors/smoke.js'
import { frameStep } from './frame-step.js'
import { foliageWind } from './models/foliage.js'
import { abedNow, lampGlass, windowGlass } from './models/glass.js'
import {
  buildMillSails, buildMillTower, SHAFT_HEIGHT, SHAFT_REACH,
} from './models/windmill.js'
import { model, modelMaterial, part } from './models/paint.js'
import { outOfDoors, POSTS_UNTIL } from './out-of-doors.js'
import { outlook } from './weather/outlook.js'
import { AS_BUILT, fitToGround, stretchedAbout } from './models/landmarks/true-scale.js'

/**
 * Builds the bridge deck every bridge shares: planks, two rails and four posts.
 *
 * @param {number} tileSize - Tile size, in meters.
 * @returns {THREE.BufferGeometry} A deck running along x, with its top at y = 0.
 */
function buildBridgeDeck(tileSize) {
  const length = tileSize * 2.4
  const posts = [-1, 1].flatMap((end) => [-1, 1].map((side) =>
    part(new THREE.BoxGeometry(0.4, 4, 0.4), '#5d4630', {
      x: end * tileSize * 0.45,
      y: -1.6,
      z: side * 1.7,
    })))

  return model([
    part(new THREE.BoxGeometry(length, 0.35, 3.8), '#8a6a45', {
      y: -0.175, surface: 'wood', swap: true, repeat: length / 3,
    }),
    part(new THREE.BoxGeometry(length, 0.15, 0.2), '#6f5436', { y: 1.0, z: 1.8 }),
    part(new THREE.BoxGeometry(length, 0.15, 0.2), '#6f5436', { y: 1.0, z: -1.8 }),
    ...posts,
  ])
}

/**
 * Builds the landmarks and bridges that stand inside one chunk.
 *
 * @param {any} manifest - The world manifest.
 * @param {(id: string, climate?: string) =>
 *   import('./models/landmarks/index.js').LandmarkModel} landmarkModel - Landmark model
 *   lookup.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups, for
 *   the shore near a settlement, to give it a pier, and the country around it, which
 *   decides how it is built.
 * @param {() => number} [random] - Source of floats in `[0, 1)`, for how far round the
 *   sails are when the chunk is first seen.
 * @returns {THREE.Group} Meshes positioned relative to the chunk's corner, in meters. If
 *   anything in the chunk moves, `userData.tick` is a function to call each frame with
 *   the time in seconds.
 */
export function buildChunkFixtures(manifest, landmarkModel, cx, cy, sampler, random = Math.random) {
  const group = new THREE.Group()
  /** @type {{ x: number, y: number, z: number }[]} */
  const chimneys = []
  /** @type {THREE.Mesh[]} */
  const sails = []
  /** @type {((seconds: number) => void)[]} */
  const ticks = []
  let spun = random() * SAILS_START_SPREAD
  let last = 0
  let deck = null
  let millTower = null
  let millSails = null

  for (const site of landmarkSites(manifest, sampler, cx, cy)) {
    const { landmark } = site
    const { geometry, glass } = landmarkModel(landmark.model, site.climate)
    const mesh = new THREE.Mesh(geometry, modelMaterial)

    if (glass) {
      mesh.add(new THREE.Mesh(glass, windowGlass))
    }

    // A settlement's one-tile model is stretched over the ground the world now gives it.
    geometry.boundingBox ?? geometry.computeBoundingBox()

    const fit = geometry.boundingBox
      ? fitToGround(geometry.boundingBox, landmark, manifest.tileSizeMeters)
      : AS_BUILT

    mesh.position.set(site.place.x, site.place.y, site.place.z)
    mesh.rotation.y = site.turn
    mesh.scale.set(fit.across, fit.up, fit.deep)
    mesh.name = landmark.name
    mesh.castShadow = true
    mesh.receiveShadow = true
    group.add(mesh)
    chimneys.push(...site.chimneys.map((/** @type {{ x: number, y: number, z: number }} */ top) =>
      stretchedAbout(site.place, top, site.turn, fit)))

    // A village grinds its own grain: a tower mill stands a little way off, where the
    // ground is open, with its sails turning.
    if (site.mill) {
      const tower = new THREE.Mesh(millTower ??= buildMillTower(), modelMaterial)
      const turning = new THREE.Mesh(millSails ??= buildMillSails(), modelMaterial)

      tower.position.set(site.mill.x, site.mill.y, site.mill.z)
      tower.castShadow = true
      turning.position.set(0, SHAFT_HEIGHT, SHAFT_REACH)
      turning.castShadow = true
      tower.add(turning)
      group.add(tower)
      sails.push(turning)
    }

    // The miller stands before the door by day, floured to the elbows.
    if (site.miller) {
      const miller = createCharacter(MILLER_LOOK)

      miller.group.position.set(site.miller.x, site.miller.y, site.miller.z)
      miller.group.rotation.y = MILLER_TURN
      group.add(miller.group)
      ticks.push(() => {
        miller.group.visible = outOfDoors(lampGlass.emissiveIntensity, outlook.fall, POSTS_UNTIL)
      })
    }

    const farmhands = buildChunkFarmhands(manifest, sampler, landmark, cx, cy)

    if (farmhands) {
      group.add(farmhands)
      ticks.push(farmhands.userData.tick)
    }

    const pier = buildChunkHarbour(manifest, sampler, landmark, cx, cy)

    if (pier) {
      group.add(pier)

      if (pier.userData.tick) {
        ticks.push(pier.userData.tick)
      }
    }
  }

  for (const bridge of bridgeSites(manifest, cx, cy)) {
    deck ??= buildBridgeDeck(manifest.tileSizeMeters)

    const mesh = new THREE.Mesh(deck, modelMaterial)

    mesh.position.set(bridge.x, bridge.y, bridge.z)
    mesh.rotation.y = bridge.turn
    mesh.castShadow = true
    mesh.receiveShadow = true
    group.add(mesh)
  }

  for (const post of buildChunkSignposts(manifest, sampler, cx, cy)) {
    group.add(post)
  }

  const hedges = buildChunkHedges(manifest, sampler, cx, cy)

  if (hedges) {
    group.add(hedges)
  }

  const smoke = chimneys.length > 0 ? createSmoke(chimneys) : null

  if (smoke) {
    group.add(smoke.mesh)
  }

  if (smoke || sails.length > 0 || ticks.length > 0) {
    group.userData.tick = (/** @type {number} */ seconds) => {
      smoke?.update(seconds, smokeStrength(abedNow()))

      for (const tick of ticks) {
        tick(seconds)
      }

      spun = sailsTurned(spun, frameStep(seconds, last), foliageWind.value)
      last = seconds

      for (const turning of sails) {
        turning.rotation.z = spun
      }
    }
  }

  return group
}
