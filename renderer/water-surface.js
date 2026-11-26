// @ts-check

// The plain rules of the water's surface: how large it is, how it rises and falls, and
// what the weather does to it. `water.js` draws by them and `main.js` asks them whether
// the camera is under the sea. Imported by relative paths so that this file loads under
// Node as well and the rules can be tested there. `native/rules/src/water_surface/` is
// the same rules in Rust.
import { repeatFitting, waveNumberFitting } from './map-repeat.js'
import { iceCover } from './sea-ice.js'

/** How far the swell lifts and drops the surface for each unit of `swellAt`, in meters. */
export const SWELL_HEIGHT = 0.13

/**
 * The three waves the swell is the sum of. `east` and `south` are the wave numbers
 * wanted, in radians per meter (`swellWaves` fits them to the map); `rate` is how fast
 * the wave's phase runs, in radians per second; `weight` is its share of the height.
 */
export const SWELL = Object.freeze([
  Object.freeze({ east: 0.031, south: 0, rate: 0.55, weight: 1 }),
  Object.freeze({ east: 0, south: 0.024, rate: -0.41, weight: 0.8 }),
  Object.freeze({ east: 0.047, south: 0.047, rate: 0.9, weight: 0.45 }),
])

/**
 * The most the swell lifts or drops the surface, in meters: every wave at its crest or
 * its trough at once.
 */
export const SWELL_MOST = SWELL_HEIGHT * SWELL.reduce((sum, wave) => sum + wave.weight, 0)

/** Size wanted for one repeat of the small-wave pattern, in meters. */
export const WAVE_TILE = 28

/** How fast the small-wave pattern drifts east and north, in repeats per second. */
export const WAVE_DRIFT = Object.freeze([0.02, 0.012])

/** The surface is drawn this many times as wide as the map, but no wider than the next. */
export const WATER_SPAN_SHARE = 1.2

/** The widest the drawn surface is, in meters. */
export const WATER_SPAN_MOST = 6000

/** How many cells the drawn surface has along each side. */
export const WATER_CELLS = 160

/** Wind, 0–1, above which wave tops break white, and the range over which they fill in. */
export const CHOP_FROM = 0.4
export const CHOP_RANGE = 0.6

/** How strongly the small waves tilt the surface in still air, and how much rain adds. */
export const WAVE_STRENGTH = 0.2
export const WAVE_STRENGTH_IN_RAIN = 0.45

/** How rough the surface is to light in still air, 0–1, and how much rain adds. */
export const SHEEN = 0.16
export const SHEEN_IN_RAIN = 0.3

/** How rough ice is to light, 0–1. */
export const ICE_ROUGHNESS = 0.9

/** Colour of sea ice, in linear red, green and blue. */
export const ICE_COLOR = Object.freeze([0.66, 0.7, 0.75])

/**
 * Seen at a glancing angle the water takes this share of the sky's colour, and how
 * sharply that comes on toward the horizon (the power the glancing angle is raised to).
 */
export const SKY_SHARE = 0.75
export const GLANCE_POWER = 3

/**
 * Looked at straight down, the water is this much clearer than its terrain's opacity
 * says; toward the horizon it is as opaque as the second.
 */
export const CLEARER_STRAIGHT_DOWN = 0.1
export const OPACITY_AT_A_GLANCE = 0.97

/** Colour and opacity of water in a world whose water terrain names none. */
export const DEFAULT_COLOR = '#1f6a94'
export const DEFAULT_OPACITY = 0.8

/**
 * The grid the surface is drawn as: `WATER_CELLS` cells each way, each of a size that
 * fits the map a whole number of times, so that the grid's corners can stay at fixed
 * places on a world that wraps.
 *
 * @param {number} widthOfMap - How far the map runs west to east, in meters.
 * @param {number} depthOfMap - How far the map runs north to south, in meters.
 * @returns {{ cells: number, across: number, along: number }} How many cells there are
 *   each way, and the size of one from west to east and from north to south, in meters.
 */
export function waterGrid(widthOfMap, depthOfMap) {
  const cell = Math.min(widthOfMap * WATER_SPAN_SHARE, WATER_SPAN_MOST) / WATER_CELLS

  return {
    cells: WATER_CELLS,
    across: repeatFitting(cell, widthOfMap),
    along: repeatFitting(cell, depthOfMap),
  }
}

/**
 * Where the middle of the surface's grid goes to follow a point: the nearest corner of
 * a cell, so the grid's corners never slide over the swell.
 *
 * @param {number} position - Where the surface should be centred, in meters.
 * @param {number} cell - Size of one cell that way, in meters.
 * @returns {number} The nearest whole number of cells, in meters.
 */
export function snappedToGrid(position, cell) {
  return Math.round(position / cell) * cell
}

/**
 * The swell's three waves as they run on a map: `SWELL`, with each wave number fitted so
 * that the wave repeats a whole number of times before the map wraps.
 *
 * @param {number} widthOfMap - How far the map runs west to east, in meters.
 * @param {number} depthOfMap - How far the map runs north to south, in meters.
 * @returns {{ east: number, south: number, rate: number, weight: number }[]} The waves.
 */
export function swellWaves(widthOfMap, depthOfMap) {
  return SWELL.map(({ east, south, rate, weight }) => ({
    east: east > 0 ? waveNumberFitting(east, widthOfMap) : 0,
    south: south > 0 ? waveNumberFitting(south, depthOfMap) : 0,
    rate,
    weight,
  }))
}

/**
 * The swell at a point and a moment, as a number to multiply `SWELL_HEIGHT` by.
 *
 * @param {number} x - The point, in meters east.
 * @param {number} z - The point, in meters south.
 * @param {number} seconds - The time, in seconds.
 * @param {number} widthOfMap - How far the map runs west to east, in meters.
 * @param {number} depthOfMap - How far the map runs north to south, in meters.
 * @returns {number} Between minus and plus the sum of the waves' weights.
 */
export function swellAt(x, z, seconds, widthOfMap, depthOfMap) {
  return swellWaves(widthOfMap, depthOfMap).reduce((sum, wave) =>
    sum + wave.weight * Math.sin(wave.east * x + wave.south * z + wave.rate * seconds), 0)
}

/**
 * How far the sea's surface stands above mean sea level at a point and a moment: the
 * tide with the swell riding on it. Ice lies still, so both die away as the sea freezes
 * over.
 *
 * @param {number} x - The point, in meters east.
 * @param {number} z - The point, in meters south.
 * @param {number} seconds - The time, in seconds.
 * @param {number} tide - How far the tide stands above mean sea level, in meters.
 * @param {number} widthOfMap - How far the map runs west to east, in meters.
 * @param {number} depthOfMap - How far the map runs north to south, in meters.
 * @returns {number} The rise, in meters.
 */
export function seaRiseAt(x, z, seconds, tide, widthOfMap, depthOfMap) {
  return (swellAt(x, z, seconds, widthOfMap, depthOfMap) * SWELL_HEIGHT + tide)
    * (1 - iceCover(z, depthOfMap))
}

/**
 * How far the sea's surface stands above mean sea level at a point and a moment as it is
 * drawn: `seaRiseAt` at the corners of the cell of `waterGrid` the point is in, and
 * straight between them across each of the cell's two triangles, which is how a mesh
 * joins its corners. A cell is some tens of meters across and the swell's shortest wave
 * under a hundred long, so the drawn surface stands up to a few centimeters off
 * `seaRiseAt` between corners: on a gentle beach that is the best part of a meter up or
 * down the sand. Whatever must sit in the surface that is seen (the foam at its edge, a
 * swimmer, a ring, a floe underfoot) asks this.
 *
 * The grid's corners are at whole numbers of cells from the map's corner (`snappedToGrid`
 * keeps them there, `WATER_CELLS` being even), and each cell is cut from its south-west
 * corner to its north-east, as three.js cuts a `PlaneGeometry` laid flat and
 * `native/render/src/water/water_mesh.rs` cuts its own.
 *
 * @param {number} x - The point, in meters east.
 * @param {number} z - The point, in meters south.
 * @param {number} seconds - The time, in seconds.
 * @param {number} tide - How far the tide stands above mean sea level, in meters.
 * @param {number} widthOfMap - How far the map runs west to east, in meters.
 * @param {number} depthOfMap - How far the map runs north to south, in meters.
 * @returns {number} The rise, in meters.
 */
export function seaSurfaceAt(x, z, seconds, tide, widthOfMap, depthOfMap) {
  const grid = waterGrid(widthOfMap, depthOfMap)
  const west = Math.floor(x / grid.across)
  const north = Math.floor(z / grid.along)
  // How far into its cell the point is, 0-1 each way.
  const east = x / grid.across - west
  const south = z / grid.along - north
  const corner = (/** @type {number} */ i, /** @type {number} */ j) => seaRiseAt(
    (west + i) * grid.across, (north + j) * grid.along, seconds, tide, widthOfMap, depthOfMap,
  )

  // The north-west triangle of the cell, then the south-east one.
  if (east + south <= 1) {
    const northWest = corner(0, 0)

    return northWest + (corner(1, 0) - northWest) * east + (corner(0, 1) - northWest) * south
  }

  const southEast = corner(1, 1)

  return southEast + (corner(0, 1) - southEast) * (1 - east)
    + (corner(1, 0) - southEast) * (1 - south)
}

/**
 * The size of one repeat of the small-wave pattern along one side of a map.
 *
 * @param {number} mapMeters - How far the map runs that way before it wraps, in meters.
 * @returns {number} The size, in meters: `WAVE_TILE` fitted to the map.
 */
export function waveTile(mapMeters) {
  return repeatFitting(WAVE_TILE, mapMeters)
}

/**
 * How far the small-wave pattern has drifted, for the surface's texture offset.
 *
 * @param {number} x - Where the middle of the drawn surface is, in meters east.
 * @param {number} z - Where it is, in meters south.
 * @param {number} seconds - The time, in seconds.
 * @param {number} tileAcross - Size of one repeat from west to east, in meters.
 * @param {number} tileAlong - Size of one repeat from north to south, in meters.
 * @returns {number[]} The offset across and up the texture, in repeats, each within one
 *   repeat of zero.
 */
export function waveOffset(x, z, seconds, tileAcross, tileAlong) {
  return [
    (x / tileAcross + seconds * WAVE_DRIFT[0]) % 1,
    (-z / tileAlong + seconds * WAVE_DRIFT[1]) % 1,
  ]
}

/**
 * What the weather does to the surface.
 *
 * @param {number} rain - How hard it is raining, 0–1.
 * @param {number} wind - How hard it is blowing, 0–1.
 * @returns {{ chop: number, waveStrength: number, sheen: number }} How much of the sea
 *   is breaking white, 0–1; how strongly the small waves tilt the surface; and how rough
 *   the surface is to light, 0–1. Rain breaks the surface up: the wave pattern stands
 *   out and the sheen dulls.
 */
export function surfaceState(rain, wind) {
  return {
    chop: Math.max(0, wind - CHOP_FROM) / CHOP_RANGE,
    waveStrength: WAVE_STRENGTH + WAVE_STRENGTH_IN_RAIN * rain,
    sheen: SHEEN + SHEEN_IN_RAIN * rain,
  }
}
