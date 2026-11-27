// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rules can be tested there.
import { ICE_FROM, seaIceAt } from './sea-ice.js'
import { terrainIdAt } from './terrain-id-at.js'

/** Terrain cold enough that rain falls as snow. */
const FREEZING = new Set(['snow', 'tundra', 'taiga'])

/**
 * Height of the snow line above the sea at the equator, in meters, and how far it has
 * come down by the pole. The ground's coloring (`terrain/ground-color.js`) takes the same
 * two figures from here to decide where snow lies.
 *
 * Set by the world's vertical scale (`tools/relief/relief.mjs`), where massifs rise
 * 300 m and their crags to about 350: at the equator only the highest crags carry snow
 * (300 m); half way to the pole it lies above 180 m, on the tops of the ranges; by the
 * pole it comes down to 60 m, where the polar snowfields begin at the sea. On Earth the
 * line falls from about 5000 m at the equator to the sea near the poles; the world's
 * hills are lower, and its line is drawn to the same shape against them.
 */
export const SNOW_LINE_AT_EQUATOR = 300
export const SNOW_LINE_DROP = 240

/**
 * Says how high the snow line is.
 *
 * @param {number} latitude - 0 at the equator, 1 at a pole.
 * @param {number} seaLevelMeters - Height of the sea, in meters: the world's `seaLevel`,
 *   which is in tiles, times the size of a tile. A snow line is measured from the sea.
 * @returns {number} The height above which snow lies, in meters, on the scale heights
 *   are measured on (not above the sea).
 */
export function snowLine(latitude, seaLevelMeters) {
  return seaLevelMeters + SNOW_LINE_AT_EQUATOR - SNOW_LINE_DROP * latitude
}

/**
 * @typedef {object} Whereabouts
 * @property {string} terrain - ID of what is underfoot. Out on the sea ice that is snow,
 *   whatever lies beneath it.
 * @property {boolean} onIce - True out on the sea ice.
 * @property {number} latitude - 0 at the equator, 1 at a pole.
 * @property {boolean} freezing - True where what falls is snow: in cold country, far
 *   enough toward a pole for the sea to freeze (`ICE_FROM` in `sea-ice.js`), or above the
 *   snow line, which comes down toward the poles.
 */

/**
 * Works out what kind of place a point on the map is, for the weather, the sound and
 * everything else that depends on it.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {number} x - The point, in tiles.
 * @param {number} y - The point, in tiles.
 * @param {number} altitude - How high the one asking is, in meters, on the scale heights
 *   are measured on: the sea is at `seaLevel` tiles, not at 0.
 * @returns {Whereabouts} What the place is like.
 * @throws {RangeError} When there is no terrain to read at the point: a coordinate is
 *   not a finite number, or the grid names a terrain the manifest does not list.
 */
export function whereabouts(manifest, sampler, x, y, altitude) {
  const { tileSizeMeters: ts, widthTiles, heightTiles, seaLevel } = manifest
  const under = terrainIdAt(manifest, sampler, x, y)
  const onIce = sampler.heightAt(x, y) < seaLevel
    && seaIceAt(x * ts, y * ts, widthTiles * ts, heightTiles * ts) > 0.5
  const terrain = onIce ? 'snow' : under
  const latitude = Math.abs((((y / heightTiles) % 1) + 1) % 1 - 0.5) * 2

  return {
    terrain,
    onIce,
    latitude,
    // Beyond the latitude where the sea begins to freeze it is always cold enough to snow.
    freezing: FREEZING.has(terrain) || latitude > ICE_FROM
      || altitude > snowLine(latitude, seaLevel * ts),
  }
}
