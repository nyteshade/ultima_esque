// @ts-check

import {
  CLOUD_DRIFT, CLOUD_TEXELS, CLOUD_TILE, cloudLookup, cloudPixel, cloudTiles,
} from '../../../renderer/weather/cloud-pattern.js'
import { covering } from '../coverage.mjs'
import { cross, integerBetween, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds of the drawn texels, the drawn lookups and the drawn maps. */
const SEED_TEXELS = 1411
const SEED_LOOKUPS = 1412
const SEED_TILES = 1413

/**
 * Sizes of maps, in meters: smaller than one repeat, a hair either side of a half way
 * between whole numbers of repeats, Meridian's old and new sides, and very large.
 */
const MAPS = [1, 950, 1900, 2849.999, 2850, 2850.001, 5120, 10240, 1e6]

/** Repeats' sizes, in meters: the one wanted, and those Meridian's sides fit. */
const TILES = [[CLOUD_TILE, CLOUD_TILE], [2048, 2048], [5120 / 3, 2048]]

/** Texels at the map's corners, its seams and its middle. */
const EDGE_TEXELS = [0, 1, 255, 256, 511]

/** Places, in meters, and times, in seconds: both sides of zero, the pattern's seam, far off. */
const PLACES = [0, -0, 1, -1, CLOUD_TILE, -CLOUD_TILE, 950.5, 1e7, -1e7]
const TIMES = [0, 1, 60, 1440.25, -5, 1e6]

/** @param {number} texel @returns {number} Where that texel is across the map, 0–1. */
const share = (texel) => texel / CLOUD_TEXELS

/** One texel in this many each way is looked at when searching the map for its extremes. */
const SEARCH_STRIDE = 3

/** Cloud thinner than this, 0–255, is next to none. */
const THINNEST = 16

/** At most this many texels of each extreme are kept. */
const KEPT = 20

/**
 * Searches the map for texels of a kind that drawn texels rarely hit: the thinnest cloud is
 * a few texels in ten thousand. (No texel of the map is quite clear: the thinnest is 2.)
 *
 * @param {(pixel: number[]) => boolean} wanted - Tells a texel of the kind.
 * @returns {number[][]} Up to `KEPT` of them, as `[u, v]`.
 */
function texelsWhere(wanted) {
  const found = []

  for (let y = 0; y < CLOUD_TEXELS && found.length < KEPT; y += SEARCH_STRIDE) {
    for (let x = 0; x < CLOUD_TEXELS && found.length < KEPT; x += SEARCH_STRIDE) {
      if (wanted(cloudPixel(share(x), share(y)))) {
        found.push([share(x), share(y)])
      }
    }
  }

  return found
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/weather/cloud-pattern.js',
  tracked: true,
  build() {
    return {
      constants: { CLOUD_DRIFT, CLOUD_TEXELS, CLOUD_TILE },
      groups: {
        cloudPixel: covering('cloudPixel', table(cloudPixel, [
          ...cross(EDGE_TEXELS.map(share), EDGE_TEXELS.map(share)),
          ...texelsWhere((pixel) => pixel[3] < THINNEST),
          ...texelsWhere((pixel) => pixel[3] === 255),
          ...seeded(SEED_TEXELS, 1500, (random) => [
            share(integerBetween(random, 0, CLOUD_TEXELS - 1)),
            share(integerBetween(random, 0, CLOUD_TEXELS - 1)),
          ]),
        ]), {
          'there is next to no cloud': [5, (pixel) => pixel[3] < THINNEST],
          'the cloud is as thick as it gets': [20, (pixel) => pixel[3] === 255],
          'the cloud is thin': [20, (pixel) => pixel[3] > 0 && pixel[3] < 64],
          'the cloud is at its whitest': [5, (pixel) => pixel[0] === 255 && pixel[2] === 255],
          'the cloud is at its grayest': [1, (pixel) => pixel[0] === 232],
        }),
        cloudTiles: table(cloudTiles, [
          ...cross(MAPS, MAPS),
          ...seeded(SEED_TILES, 100, (random) => [random() * 3e4 + 1, random() * 3e4 + 1]),
        ]),
        cloudLookup: table(cloudLookup, [
          ...cross(PLACES, [0, 950.5, -1e7], TIMES, [TILES[0]]),
          ...cross([0], PLACES, [0, 60], TILES),
          ...cross([NaN, Infinity, 12], [NaN, -Infinity, 12], [NaN, Infinity, 12], [TILES[1]]),
          ...seeded(SEED_LOOKUPS, 200, (random) =>
            [random() * 2e4 - 1e4, random() * 2e4 - 1e4, random() * 1e5,
              cloudTiles(random() * 3e4 + 1, random() * 3e4 + 1)]),
        ]),
      },
    }
  },
}
