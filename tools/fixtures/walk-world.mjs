// @ts-check

import { encodePropRecord, PROP_RECORD_BYTES } from '../../shared/prop-record.mjs'
import { mulberry32 } from '../../shared/rng.mjs'
import { createWorldSampler } from '../../shared/world-sampler.mjs'
import { lighthouseSite } from '../../renderer/harbour-site.js'
import { millSite } from '../../renderer/mill-site.js'
import { createRulesWorld } from './rules-world.mjs'

/** Seed for the made-up props and places. */
const SEED = 871

/** Side of one chunk, in tiles: the 24-tile map is three chunks each way. */
const CHUNK_TILES = 8

/** Props strewn in each chunk. Enough that a walk across one meets a few. */
const PROPS_PER_CHUNK = 14

/**
 * Prop models, by the names prop-colliders.js looks for: every solid kind, and two that
 * can be walked through (`tuft_a`, `shrub_a`).
 */
const MODELS = [
  'boulder_a', 'tuft_a', 'broadleaf_a', 'haystack_a', 'cactus_a', 'ember_rock_a', 'stump_a',
  'shrub_a', 'conifer_a', 'palm_a',
]

/** Meridian's speed classes, in its order, so a value in the walk grid means the same. */
const SPEED_CLASSES = [
  { id: 'open', multiplier: 1 },
  { id: 'slow', multiplier: 0.7 },
  { id: 'verySlow', multiplier: 0.45 },
  { id: 'blocked', multiplier: 0 },
  { id: 'swim', multiplier: 0.6 },
]

/** A blocked byte of this or more is ground nothing can stand on: half of 256. */
const BLOCKED_BYTE = 128

/** How far round a keep the avatar cannot go, in tiles. Same value as Meridian's keeps. */
const KEEP_RADIUS = 0.42

/** Keeps, villages and towns are looked for on a lattice of this step, in tiles. */
const PLACE_STEP = 1.7

/** How many of each kind of place the world gets, at most. */
const PLACES_OF_A_KIND = 3

/** Height of a bridge's deck above the sea, in tiles. */
const DECK_HEIGHT = 0.05

/** Bridges are laid over water between these two depths, in tiles. */
const BRIDGE_DEEPEST = -0.3
const BRIDGE_SHALLOWEST = -0.04

/**
 * A crag: a block of vertices raised straight out of open ground, so the world has one
 * slope too steep to climb (the made-up hills are nowhere steeper than 0.6, and the
 * limit is 1.3). `CRAG` is its first vertex, across and down, on the 72-vertex grid
 * (tile 8, 20); it is `CRAG_VERTICES` across and down, and `CRAG_HEIGHT` tiles high,
 * which over the third of a tile between two vertices is a slope of 4.5.
 */
export const CRAG = Object.freeze({ across: 24, down: 59 })
const CRAG_VERTICES = Object.freeze({ across: 2, down: 3 })
const CRAG_HEIGHT = 1.5

/**
 * Builds the world the collision and walking fixtures are run over: the rules world,
 * with speed classes, trees and boulders, keeps, villages with mills, towns with
 * lighthouses, bridges, and one crag. Everything comes from a seeded generator and from the
 * site rules themselves.
 *
 * @returns {import('../../shared/world-loader.mjs').World} The made-up world.
 */
export function createWalkWorld() {
  const world = createRulesWorld()
  const { manifest } = world

  for (let down = 0; down < CRAG_VERTICES.down; down++) {
    for (let across = 0; across < CRAG_VERTICES.across; across++) {
      world.heights[(CRAG.down + down) * manifest.vertexWidth + CRAG.across + across]
        += CRAG_HEIGHT
    }
  }

  const sampler = createWorldSampler(world)
  const random = mulberry32(SEED)
  const chunksAcross = manifest.widthTiles / CHUNK_TILES
  /** @type {number[]} */
  const bytes = []
  const propChunks = []

  for (let cy = 0; cy < chunksAcross; cy++) {
    for (let cx = 0; cx < chunksAcross; cx++) {
      propChunks.push({ cx, cy, offset: bytes.length, count: PROPS_PER_CHUNK })

      for (let prop = 0; prop < PROPS_PER_CHUNK; prop++) {
        encodePropRecord(bytes, {
          model: Math.floor(random() * MODELS.length),
          localX: random(),
          localZ: random(),
          rotation: random(),
          scale: 0.4 + random() * 2,
          tint: 1,
        })
      }
    }
  }

  for (let vertex = 0; vertex < world.speed.length; vertex++) {
    // As in Meridian: the sea is for swimming, ground that is shut is of the class that
    // does not move, and open ground is one of the three that do.
    world.speed[vertex] = world.heights[vertex] < manifest.seaLevel
      ? SPEED_CLASSES.findIndex((speed) => speed.id === 'swim')
      : world.blocked[vertex] >= BLOCKED_BYTE
        ? SPEED_CLASSES.findIndex((speed) => speed.id === 'blocked')
        : Math.floor(random() * 3)
  }

  const landmarks = []
  const bridges = []
  const found = { castle: 0, village: 0, town: 0 }
  const place = (/** @type {string} */ kind, /** @type {number} */ x, /** @type {number} */ y) =>
    ({ kind, x, y, collisionRadiusTiles: kind === 'castle' ? KEEP_RADIUS : 0 })

  // Counted by whole steps, each place worked out from its number: adding the step to a
  // running position drifts.
  const rows = Math.ceil((manifest.heightTiles - PLACE_STEP / 2) / PLACE_STEP)
  const columns = Math.ceil((manifest.widthTiles - PLACE_STEP / 2) / PLACE_STEP)

  for (let row = 0; row < rows; row++) {
    for (let column = 0; column < columns; column++) {
      const x = PLACE_STEP / 2 + column * PLACE_STEP
      const y = PLACE_STEP / 2 + row * PLACE_STEP
      const ground = sampler.heightAt(x, y)
      const tx = Math.floor(x)
      const ty = Math.floor(y)

      if (found.village < PLACES_OF_A_KIND && millSite(manifest, sampler, place('village', x, y))) {
        landmarks.push(place('village', x, y))
        found.village++
      }
      else if (found.town < PLACES_OF_A_KIND
        && lighthouseSite(manifest, sampler, place('town', x, y))) {
        landmarks.push(place('town', x, y))
        found.town++
      }
      else if (found.castle < PLACES_OF_A_KIND && ground > 0.1 && sampler.blockedAt(x, y) < 0.3) {
        landmarks.push(place('castle', x, y))
        found.castle++
      }
      else if (bridges.length < PLACES_OF_A_KIND * 2
        && ground < BRIDGE_SHALLOWEST && ground > BRIDGE_DEEPEST
        && !bridges.some((bridge) => bridge.x === tx && bridge.y === ty)) {
        const axis = bridges.length % 2 === 0 ? 'ew' : 'ns'

        bridges.push({ x: tx, y: ty, axis, deckHeight: DECK_HEIGHT })
      }
    }
  }

  Object.assign(manifest, {
    chunkTiles: CHUNK_TILES,
    speedClasses: SPEED_CLASSES,
    models: MODELS,
    landmarks,
    bridges,
    propRecordBytes: PROP_RECORD_BYTES,
    propChunks,
  })
  world.props = Uint8Array.from(bytes).buffer

  return world
}
