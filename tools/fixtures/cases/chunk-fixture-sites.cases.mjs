// @ts-check

import {
  bridgeSites, chimneysOf, landmarkSites, MILL_SINK, MILLER_LOOK, MILLER_TURN,
  SAILS_START_SPREAD, sailsTurned, smokeStrength,
} from '../../../renderer/chunk-fixture-sites.js'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { settlements } from '../bystander-meetings.mjs'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { cross } from '../inputs.mjs'
import { asLandmarks } from '../land-world.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'

/**
 * How the map is cut into chunks and which are asked about, as `[chunkTiles, columns]`:
 * every chunk of the map and one more each way, which holds nothing.
 */
const CUTS = [[8, 4], [6, 5], [24, 2]]

/** Sides of a tile, in meters: Meridian's and a smaller one. */
const TILE_SIZES = [10, 4]

/**
 * Bridges, as the manifest lists them: in the map's first tile, in its last, on the edge
 * of a chunk, two in one chunk and one each way.
 */
const BRIDGES = [
  { x: 0, y: 0, axis: 'ew', deckHeight: 0.12 },
  { x: 23, y: 23, axis: 'ns', deckHeight: 0.2 },
  { x: 7, y: 8, axis: 'ns', deckHeight: 0.12 },
  { x: 8, y: 7, axis: 'ew', deckHeight: -0.05 },
  { x: 13, y: 13, axis: 'ns', deckHeight: 0 },
  { x: 14, y: 12, axis: 'ew', deckHeight: 0.3 },
]

/** Kinds of landmark: the two with hearths, ones with none, and names every object has. */
const KINDS = ['town', 'village', 'castle', 'shrine', '', 'toString', 'constructor']

/** How far a settlement is turned, in radians. */
const TURNS = [0, -0, 0.7, Math.PI / 2, Math.PI, -2.5, 6.9, NaN]

/** Where a settlement stands in its chunk, in meters, as `[x, y, z]`. */
const PLACES = [[0, 0, 0], [35.5, 2.9, 61.25], [-3, -0.4, 79.9]]

/** Shares, 0–1, with their ends, beyond them and not a number. */
const SHARES = [0, -0, 0.25, 0.5, 1, 1.5, -0.5, NaN]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/chunk-fixture-sites.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const landmarks = asLandmarks(settlements(world.manifest, sampler), sampler)
    const manifest = { ...world.manifest, landmarks, bridges: BRIDGES }
    const span = (/** @type {number} */ count) => Array.from({ length: count }, (_, index) => index)
    const chunks = CUTS.flatMap(([chunkTiles, columns]) =>
      cross(TILE_SIZES.slice(0, chunkTiles === 8 ? 2 : 1), span(columns), span(columns))
        .map(([size, cx, cy]) => [chunkTiles, size, cx, cy]))
    const some = (/** @type {(site: any) => boolean} */ wanted) => (/** @type {any[]} */ sites) =>
      sites.some(wanted)

    return {
      landmarks: encodeValue(landmarks),
      bridges: encodeValue(BRIDGES),
      groups: {
        // The landmark itself is written as its place in the manifest's list.
        landmarkSites: covering('landmarkSites', table(
          (chunkTiles, tileSizeMeters, cx, cy) =>
            landmarkSites({ ...manifest, chunkTiles, tileSizeMeters }, sampler, cx, cy)
              .map((site) => ({ ...site, landmark: landmarks.indexOf(site.landmark) })),
          chunks,
        ), {
          'a chunk holds no landmark': [20, (sites) => sites.length === 0],
          'a chunk holds two landmarks or more': [3, (sites) => sites.length > 1],
          'a village has a mill and a miller': [3, some((site) => site.mill && site.miller)],
          'a settlement has no mill': [3, some((site) => site.mill === null)],
          'a town smokes from three chimneys': [3, some((site) => site.chimneys.length === 3)],
          'a village smokes from two': [3, some((site) => site.chimneys.length === 2)],
          'a castle does not smoke': [1, some((site) => site.chimneys.length === 0)],
        }),
        bridgeSites: covering('bridgeSites', table(
          (chunkTiles, tileSizeMeters, cx, cy) =>
            bridgeSites({ ...manifest, chunkTiles, tileSizeMeters }, cx, cy),
          chunks,
        ), {
          'a chunk holds no bridge': [20, (sites) => sites.length === 0],
          'a chunk holds two bridges': [1, (sites) => sites.length === 2],
          'a bridge runs north to south': [3, some((site) => site.turn !== 0)],
        }),
        chimneysOf: table(
          (kind, turn, x, y, z) => chimneysOf(kind, turn, { x, y, z }),
          cross(KINDS, TURNS, PLACES).map(([kind, turn, place]) =>
            [kind, turn, .../** @type {number[]} */ (place)]),
        ),
        smokeStrength: table(smokeStrength, SHARES.map((share) => [share])),
        // Frames of the usual lengths, a stall, which is taken as the longest step, and
        // three that are no length, in which the sails do not turn.
        sailsTurned: table(sailsTurned, cross(
          [0, 5.99, 1234.5, -1], [0, 0.016, 0.1, 0.5, NaN, Infinity, -0.016], SHARES,
        )),
        figures: table(() => ({
          millSink: MILL_SINK,
          millerLook: MILLER_LOOK,
          millerTurn: MILLER_TURN,
          sailsStartSpread: SAILS_START_SPREAD,
        }), [[]]),
      },
    }
  },
}
