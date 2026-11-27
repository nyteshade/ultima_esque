// @ts-check

import * as THREE from 'three'
import { nearestWrappedDelta } from '/shared/wrap.mjs'
import { buildChunkFarProps } from './chunk-far-props.js'
import { buildChunkFixtures } from './chunk-fixtures.js'
import { buildChunkProps } from './chunk-props.js'
import { frameStep } from './frame-step.js'
import { createLandmarkModels } from './models/landmarks/index.js'
import { buildPropModels } from './models/props/index.js'
import { buildChunkGeometry, buildChunkIndex } from './terrain/chunk-geometry.js'
import { createGroundPalette } from './terrain/ground-color.js'
import { createGroundMaterial } from './terrain/ground-material.js'
import { wetnessAfter } from './terrain/wet-ground.js'

/** How far from the focus props are drawn, in tiles. */
const PROP_RADIUS_TILES = 44

/** Most terrain chunks built in one frame once the first view is up. */
const GROUND_BUILDS_PER_FRAME = 2

/** Most chunks whose props are built in one frame. */
const PROP_BUILDS_PER_FRAME = 1

/**
 * Creates the terrain chunks and keeps each one drawn at its nearest wrapped copy.
 *
 * A chunk's group holds its terrain, landmarks, bridges and props, so one position
 * update wraps all of them together. Nothing is built up front: a chunk's terrain is
 * built when it first comes into view and its props when it first comes within prop
 * range, a few per frame, so the map can be far larger than what is on screen. Beyond
 * prop range a chunk shows simple stand-ins for its trees, so forests reach the horizon.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {THREE.Scene} scene - Scene to add the chunks to.
 * @returns {{ update: (focusX: number, focusY: number, viewTiles: number, wet?: number,
 *   seconds?: number) => void, count: number, stats: () => { ground: number,
 *   props: number } }} `update` takes the focus in tiles, how far the view reaches in
 *   tiles, how hard it is raining, 0–1, and the frame's time in seconds, which whatever
 *   moves in a chunk (sails, smoke, the people at their work) is moved by. Rain darkens
 *   the ground and gives it a sheen, and it dries again, as `wet-ground.js` has it. The
 *   focus may be any real number; it doesn't need to be wrapped.
 */
export function createChunks(world, sampler, scene) {
  const { manifest } = world
  const { chunkTiles, tileSizeMeters: ts, widthTiles, heightTiles, verticesPerTile } = manifest
  const palette = createGroundPalette(manifest)
  const index = buildChunkIndex(chunkTiles * verticesPerTile)
  const propModels = buildPropModels(manifest.models)
  const landmarkModel = createLandmarkModels()
  const { material, wetness } = createGroundMaterial(manifest)
  const half = chunkTiles / 2
  const chunks = []
  let firstView = true
  // The frame's time when the ground's wetness was last brought up to date, in seconds.
  let wetAt = 0

  for (let cy = 0; cy < heightTiles / chunkTiles; cy++) {
    for (let cx = 0; cx < widthTiles / chunkTiles; cx++) {
      const group = new THREE.Group()

      group.visible = false
      scene.add(group)
      chunks.push({
        cx,
        cy,
        group,
        ground: /** @type {THREE.Mesh | null} */ (null),
        props: /** @type {THREE.Group | null} */ (null),
        far: /** @type {THREE.Group | null} */ (null),
        fixtures: /** @type {THREE.Group | null} */ (null),
      })
    }
  }

  return {
    count: chunks.length,
    stats: () => ({
      ground: chunks.filter((chunk) => chunk.ground).length,
      props: chunks.filter((chunk) => chunk.props).length,
    }),
    update: (focusX, focusY, viewTiles, wet = 0, seconds = 0) => {
      wetness.value = wetnessAfter(wetness.value, wet, frameStep(seconds, wetAt))
      wetAt = seconds

      let groundBudget = firstView ? Infinity : GROUND_BUILDS_PER_FRAME
      let propBudget = firstView ? Infinity : PROP_BUILDS_PER_FRAME
      let farBudget = firstView ? Infinity : 1

      firstView = false

      for (const chunk of chunks) {
        const dx = nearestWrappedDelta(chunk.cx * chunkTiles + half, focusX, widthTiles)
        const dy = nearestWrappedDelta(chunk.cy * chunkTiles + half, focusY, heightTiles)
        const reach = Math.max(Math.abs(dx), Math.abs(dy)) - half

        if (reach < viewTiles && !chunk.ground && groundBudget > 0) {
          chunk.ground = new THREE.Mesh(
            buildChunkGeometry(world, palette, chunk.cx, chunk.cy, index),
            material,
          )
          chunk.ground.castShadow = true
          chunk.ground.receiveShadow = true
          chunk.group.add(chunk.ground)
          chunk.fixtures = buildChunkFixtures(manifest, landmarkModel, chunk.cx, chunk.cy, sampler)
          chunk.group.add(chunk.fixtures)
          groundBudget--

          // Building terrain is the heavy job, so a frame that does it does nothing else.
          if (Number.isFinite(groundBudget)) {
            propBudget = 0
            farBudget = 0
          }
        }

        chunk.group.visible = reach < viewTiles && chunk.ground !== null

        if (chunk.group.visible && reach < PROP_RADIUS_TILES) {
          chunk.fixtures?.userData.tick?.(seconds)
        }
        chunk.group.position.set((focusX + dx - half) * ts, 0, (focusY + dy - half) * ts)

        if (reach < PROP_RADIUS_TILES && !chunk.props && chunk.ground && propBudget > 0) {
          chunk.props = buildChunkProps(world, sampler, propModels, chunk.cx, chunk.cy)
          chunk.group.add(chunk.props)
          propBudget--
        }

        if (chunk.props) {
          chunk.props.visible = reach < PROP_RADIUS_TILES
        }

        if (reach >= PROP_RADIUS_TILES && !chunk.far && chunk.ground && farBudget > 0) {
          chunk.far = buildChunkFarProps(world, sampler, chunk.cx, chunk.cy)
          chunk.group.add(chunk.far)
          farBudget--
        }

        if (chunk.far) {
          chunk.far.visible = reach >= PROP_RADIUS_TILES
        }
      }
    },
  }
}
