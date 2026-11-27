// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rules can be tested there.
import { smoothstep } from '../shared/noise.mjs'
import { ICE_FROM, seaIceAt } from './sea-ice.js'
import { terrainIdAt } from './terrain-id-at.js'

/** Terrain cold enough that rain falls as snow. */
const FREEZING = new Set(['snow', 'tundra', 'taiga'])

/**
 * Where the snow line stands. At the equator it is this many meters above the sea, and it
 * holds there through the warm and temperate belts to the latitude where the boreal
 * forest begins (0 at the equator, 1 at a pole); poleward of that it falls, ever more
 * steeply and then easing, down to the sea at the latitude where the polar snowfields
 * begin. Ground colouring (`terrain/ground-color.js`) and the weather read it through
 * `snowLineAboveSea`, so the snow on the ground and the snow that falls agree.
 *
 * The world's mountains are set by its relief (`tools/relief/relief.mjs`): massifs about
 * 300 m above the plain and crags to about 380 m. At the equator only the highest crags
 * carry snow. On Earth the snow line stands at about 5000 m from the equator to some 30°
 * (higher still in the dry subtropics), comes down to about 2800 m in the Alps at 46°,
 * 1500 m in southern Norway at 60° and some 500 m on Svalbard at 78°, and to the sea by
 * about 80°: level through the low latitudes and falling ever faster toward the poles.
 * This world's hills are a thirteenth of Earth's mountains, and Earth's line drawn to
 * their scale would whiten every 150 m hill of the temperate belt; so the line is held at
 * the height of the crags through that belt, where snow means real mountains, and falls
 * across the boreal and tundra belts, where it means the far north and south. The two
 * latitudes are the world's own bands (`biomeFor` in `tools/worldgen/terrain.mjs`): the
 * taiga begins where warmth falls under 0.34, at latitude 0.66 at sea level, and the
 * snowfields where it falls under 0.09, at 0.91.
 */
export const SNOW_LINE_AT_EQUATOR = 300
export const SNOW_LINE_FALLS_FROM = 0.66
export const SNOW_LINE_AT_SEA_FROM = 0.91

/**
 * Says how high the snow line stands above the sea.
 *
 * @param {number} latitude - 0 at the equator, 1 at a pole.
 * @returns {number} The height above the sea above which snow lies, in meters.
 */
export function snowLineAboveSea(latitude) {
  return SNOW_LINE_AT_EQUATOR
    * (1 - smoothstep(SNOW_LINE_FALLS_FROM, SNOW_LINE_AT_SEA_FROM, latitude))
}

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
  return seaLevelMeters + snowLineAboveSea(latitude)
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
