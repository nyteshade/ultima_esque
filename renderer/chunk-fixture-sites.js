// @ts-check

// The plain rule of what stands in one chunk besides its props: where each landmark is
// and how it is built, where its chimneys smoke, where a village's mill and its miller
// stand, where the bridges lie, and how the smoke and the sails keep time.
// `chunk-fixtures.js` draws them. Imported by relative paths, so this file loads under
// Node and the rule can be tested there. `native/rules/src/chunk_fixture_sites/` is the
// same rule in Rust.

import { own } from '../shared/own.mjs'
import { millerOf } from './bystanders.js'
import { chunkPlace, inChunk, standingPlace } from './chunk-place.js'
import { frameLength } from './frame-step.js'
import { climateAround } from './interiors/climate.js'
import { millSite } from './mill-site.js'

/**
 * Where smoke rises from each kind of settlement, as offsets from its middle in meters:
 * east, up and south before the settlement is turned. Smoke from a hearth is how a
 * settlement is first seen from far off.
 *
 * @type {Record<string, number[][]>}
 */
export const HEARTHS = {
  town: [[-2.1, 5.6, -2.8], [3.6, 5.8, -3.0], [-2.0, 5.5, 2.2]],
  village: [[-1.6, 5.4, -1.8], [3.0, 5.6, -1.2]],
}

/** How far a mill's foot is sunk into the ground, in meters, so none floats on a slope. */
export const MILL_SINK = 0.1

/** What the miller wears, floured to the elbows, and the way the miller faces, in radians. */
export const MILLER_LOOK = {
  tunic: '#e4dfd2', hose: '#8a8378', cloak: '#c9c1ab', hat: 'cap', girth: 1.2,
}
export const MILLER_TURN = 0.3

/** How far a bridge is turned when it runs north to south, in radians: a quarter turn. */
const BRIDGE_ACROSS = Math.PI / 2

/** From a tile's corner to its middle, in tiles: a bridge lies over the middle of its tile. */
const TILE_MIDDLE = 0.5

/**
 * How much smoke a banked fire gives, with the household abed, as a share of a lit one,
 * and how much more a lit one gives.
 */
const SMOKE_BANKED = 0.3
const SMOKE_LIT = 0.7

/** How far round the sails may already be when a mill is first seen, in radians. */
export const SAILS_START_SPREAD = 6

/** How fast sails turn in still air, in radians a second, and how much faster in a gale. */
const SAILS_STILL = 0.1
const SAILS_GALE = 1.1

/**
 * @typedef {import('./chunk-place.js').ChunkPlace} ChunkPlace
 */

/**
 * @typedef {object} LandmarkSite
 * @property {any} landmark - The landmark, from the manifest.
 * @property {string} climate - The country round it, which decides how it is built.
 * @property {ChunkPlace} place - Where it stands, relative to the chunk's corner.
 * @property {number} turn - How far it is turned about the vertical, in radians.
 * @property {ChunkPlace[]} chimneys - Where smoke rises from it, relative to the chunk's
 *   corner. Empty for whatever has no hearth.
 * @property {ChunkPlace | null} mill - Where its windmill's foot is, if it has one.
 * @property {ChunkPlace | null} miller - Where its miller stands, if it has one.
 */

/**
 * Says where smoke rises from a settlement.
 *
 * @param {string} kind - What the landmark is: `town`, `village` and so on.
 * @param {number} turn - How far it is turned about the vertical, in radians.
 * @param {ChunkPlace} place - Where it stands, in meters.
 * @returns {ChunkPlace[]} The top of each chimney, in meters.
 */
export function chimneysOf(kind, turn, place) {
  return (own(HEARTHS, kind) ?? []).map(([dx, dy, dz]) => {
    const cos = Math.cos(turn)
    const sin = Math.sin(turn)

    return {
      x: place.x + dx * cos + dz * sin,
      y: place.y + dy,
      z: place.z - dx * sin + dz * cos,
    }
  })
}

/**
 * Lists the landmarks that stand inside one chunk, in the manifest's order, with what
 * belongs to each.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../shared/world-sampler.mjs').WorldSampler} sampler - World lookups, for
 *   the country round a settlement and the ground its mill stands on.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @returns {LandmarkSite[]} The landmarks.
 */
export function landmarkSites(manifest, sampler, cx, cy) {
  return manifest.landmarks
    .filter((/** @type {any} */ landmark) => inChunk(manifest, cx, cy, landmark.x, landmark.y))
    .map((/** @type {any} */ landmark) => {
      const place = chunkPlace(manifest, cx, cy, landmark.x, landmark.y, landmark.height)
      const mill = millSite(manifest, sampler, landmark)
      const post = mill ? millerOf(manifest, sampler, landmark) : undefined
      const foot = mill ? standingPlace(manifest, sampler, cx, cy, mill.x, mill.y) : null

      return {
        landmark,
        climate: climateAround(manifest, sampler, landmark.x, landmark.y),
        place,
        turn: landmark.rotation,
        chimneys: chimneysOf(landmark.kind, landmark.rotation, place),
        mill: foot && { x: foot.x, y: foot.y - MILL_SINK, z: foot.z },
        miller: post ? standingPlace(manifest, sampler, cx, cy, post.x, post.y) : null,
      }
    })
}

/**
 * Lists the bridges that lie inside one chunk, in the manifest's order.
 *
 * @param {any} manifest - The world manifest.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @returns {(ChunkPlace & { turn: number })[]} The middle of each deck's top, relative to
 *   the chunk's corner in meters, and how far the deck is turned about the vertical, in
 *   radians: none for one running east to west, a quarter turn for north to south.
 */
export function bridgeSites(manifest, cx, cy) {
  return manifest.bridges
    .filter((/** @type {any} */ bridge) => inChunk(manifest, cx, cy, bridge.x, bridge.y))
    .map((/** @type {any} */ bridge) => ({
      ...chunkPlace(
        manifest, cx, cy, bridge.x + TILE_MIDDLE, bridge.y + TILE_MIDDLE, bridge.deckHeight,
      ),
      turn: bridge.axis === 'ns' ? BRIDGE_ACROSS : 0,
    }))
}

/**
 * Says how much smoke the chimneys give. With the household abed the fire is banked, and
 * the chimney gives only a wisp.
 *
 * @param {number} abed - How much of the settlement is abed, 0–1.
 * @returns {number} The smoke, as a share of a lit fire's: 0.3 to 1.
 */
export function smokeStrength(abed) {
  return SMOKE_BANKED + SMOKE_LIT * (1 - abed)
}

/**
 * Turns a mill's sails by one frame. Sails turn as fast as the wind drives them: barely
 * in still air, briskly in a gale.
 *
 * @param {number} spun - How far round the sails were, in radians.
 * @param {number} step - How long the frame lasted, in seconds, taken as `frameLength`
 *   has it.
 * @param {number} wind - How hard the wind is blowing, 0–1.
 * @returns {number} How far round they are now, in radians.
 */
export function sailsTurned(spun, step, wind) {
  return spun + frameLength(step) * (SAILS_STILL + SAILS_GALE * wind)
}
