// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { mulberry32 } from '../../shared/rng.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { buildClimate } from './climate.mjs'
import { buildElevation } from './continents.mjs'
import { groundCount, groundCycles, layoutCycles } from './map-scale.mjs'
import { TILE } from './tiles.mjs'

/**
 * Shares of the whole map below which the elevation is open sea, coastal water and
 * shallows: what is left, about three tenths, is land.
 */
const DEEP_SHARE = 0.52
const WATER_SHARE = 0.655
const SHALLOW_SHARE = 0.695

/**
 * The share of the land that is low ground by the sea, where no hill rises, and the
 * share of the land's highest elevation that is taken as its top, past which a few
 * outliers are not counted.
 */
const LOWLAND_SHARE = 0.18
const TOP_SHARE = 0.995

/**
 * Where the high country lies: massifs, a feature of the layout, three cycles across the
 * map (so on a 10 km map a massif is a kilometre or two across, wide enough to rise a few
 * hundred meters at slopes that can be walked), and the land's own height above the sea,
 * so the hills stand inland. Each with its weight in how upland a tile is.
 */
const MASSIFS = Object.freeze({ weight: 0.85, cycles: 3, octaves: 4 })
const INLAND_WEIGHT = 0.15

/**
 * The ridges and valleys that break a massif up: ground at its real size, about 500 m
 * from ridge to ridge. Crags stand on the ridges; between them the hills run on through
 * as passes.
 */
const RIDGES = Object.freeze({ cycles: 10, octaves: 4 })

/**
 * The share of the land that is upland, hills and crags together; the share of the
 * upland that is crags, which are blocked and so kept to the spines of the ranges: the
 * highest ridges of every massif, not the whole top of the highest; and how far into the
 * upland a crag may begin, as a share of the way from the upland's edge to its top, so
 * the foothills stay hills.
 */
const UPLAND_SHARE = 0.26
const CRAGS_OF_UPLAND = 0.25
const CRAGS_FROM = 0.1

/**
 * How upland each kind of high ground is, for the climate: 1 for crags, a little under
 * half for hills, and for low ground up to half by how high it stands.
 */
const CRAG_ALTITUDE = 1
const HILL_ALTITUDE = 0.45
const LOWLAND_ALTITUDE = 0.5

/** Marsh lies on low ground at least this wet, where it is not too cold for it. */
const MARSH_WETTER = 0.6
const MARSH_WARMER = 0.19

/**
 * Emberfields: how many patches the reference map holds, ground at its real size, each
 * three tiles across with most of its rim turned too.
 */
const EMBER_PATCHES = 4
const EMBER_RIM_SHARE = 0.6

/**
 * Returns the value below which a share `p` of the chosen cells fall.
 *
 * @param {Float32Array} field - Values to rank.
 * @param {number[]} cells - Indices into `field` to consider.
 * @param {number} p - Share in `[0, 1]`.
 * @returns {number} The quantile value.
 */
function quantile(field, cells, p) {
  const sorted = Float32Array.from(cells, (cell) => field[cell]).sort()

  return sorted[Math.min(sorted.length - 1, Math.floor(p * sorted.length))]
}

/**
 * Picks the biome for a tile of ordinary land from how warm and how wet it is.
 *
 * The bands follow the order seen on Earth. From the pole: ice, tundra, taiga, then the
 * temperate belt of heath, meadow and woodland. In the hot belt, desert sits under the
 * dry subtropics with heath on its poleward edge and savanna on its equator edge, and
 * savanna gives way to jungle where the equator is wet.
 *
 * @param {number} warmth - 0 at the pole, 1 at the equator.
 * @param {number} moisture - 0 dry, 1 wet.
 * @returns {number} A tile number.
 */
function biomeFor(warmth, moisture) {
  if (warmth < 0.09) {
    return TILE.SNOWFIELD
  }

  if (warmth < 0.19) {
    return TILE.TUNDRA
  }

  if (warmth < 0.34) {
    return moisture >= 0.4 ? TILE.TAIGA : TILE.TUNDRA
  }

  if (warmth < 0.58) {
    return moisture >= 0.56 ? TILE.WOODLAND : moisture >= 0.36 ? TILE.MEADOW : TILE.HEATH
  }

  if (moisture < 0.36) {
    return warmth < 0.63 ? TILE.HEATH : TILE.DESERT
  }

  if (moisture < 0.58) {
    return warmth < 0.64 ? TILE.MEADOW : TILE.SAVANNA
  }

  return warmth < 0.7 ? TILE.WOODLAND : TILE.JUNGLE
}

/**
 * Paints the base terrain of a wrapping map: continents and islands from
 * `buildElevation`, ridges and emberfields from tileable noise, and a biome for every
 * other land tile from the climate.
 *
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @returns {Uint8Array} Row-major tile numbers.
 */
export function paintTerrain(size, seed) {
  const count = size * size
  const elevation = buildElevation(size, seed)
  const massif = new Float32Array(count)
  const ridge = new Float32Array(count)
  const massifCycles = layoutCycles(MASSIFS.cycles)
  const ridgeCycles = groundCycles(RIDGES.cycles, size)

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const u = x / size
      const v = y / size

      massif[y * size + x] = 0.5 + 0.5 * fbm(u, v, massifCycles, MASSIFS.octaves, seed + 1000)
      ridge[y * size + x] = 1 - Math.abs(fbm(u, v, ridgeCycles, RIDGES.octaves, seed + 1100))
    }
  }

  const all = Array.from({ length: count }, (_, i) => i)
  const deepLimit = quantile(elevation, all, DEEP_SHARE)
  const waterLimit = quantile(elevation, all, WATER_SHARE)
  const shallowLimit = quantile(elevation, all, SHALLOW_SHARE)
  const land = all.filter((i) => elevation[i] >= shallowLimit)
  const lowLand = quantile(elevation, land, LOWLAND_SHARE)
  const highLand = quantile(elevation, land, TOP_SHARE)
  // How upland each tile of land is: its massif, and how far it stands above the shore.
  const upland = new Float32Array(count)

  for (const i of land) {
    const inland = Math.min(1,
      Math.max(0, (elevation[i] - shallowLimit) / (highLand - shallowLimit)))

    upland[i] = MASSIFS.weight * massif[i] + INLAND_WEIGHT * inland
  }

  const hillLimit = quantile(upland, land, 1 - UPLAND_SHARE)
  const top = quantile(upland, land, TOP_SHARE)
  const isHill = (/** @type {number} */ i) => elevation[i] > lowLand && upland[i] >= hillLimit
  const cragFloor = hillLimit + (top - hillLimit) * CRAGS_FROM
  const uplands = land.filter((i) => isHill(i) && upland[i] >= cragFloor)
  const ridgeLimit = quantile(ridge, uplands,
    1 - Math.min(1, CRAGS_OF_UPLAND * land.filter(isHill).length / Math.max(1, uplands.length)))
  const isCrag = (/** @type {number} */ i) =>
    isHill(i) && upland[i] >= cragFloor && ridge[i] >= ridgeLimit
  const isLand = new Uint8Array(count)
  const altitude = new Float32Array(count)

  for (const i of land) {
    isLand[i] = 1
    altitude[i] = isCrag(i)
      ? CRAG_ALTITUDE
      : isHill(i)
        ? HILL_ALTITUDE
        : Math.min(LOWLAND_ALTITUDE,
          (elevation[i] - shallowLimit) / (highLand - shallowLimit) * LOWLAND_ALTITUDE)
  }

  const { warmth, moisture } = buildClimate(size, seed, isLand, altitude)
  const grid = new Uint8Array(count)

  for (let i = 0; i < count; i++) {
    const e = elevation[i]

    if (e < deepLimit) {
      grid[i] = TILE.OPEN_SEA
    }
    else if (e < waterLimit) {
      grid[i] = TILE.COASTAL_WATER
    }
    else if (e < shallowLimit) {
      grid[i] = TILE.SHALLOWS
    }
    else if (isCrag(i)) {
      grid[i] = TILE.CRAGS
    }
    else if (isHill(i)) {
      grid[i] = TILE.DOWNS
    }
    else if (e <= lowLand && moisture[i] >= MARSH_WETTER && warmth[i] >= MARSH_WARMER) {
      grid[i] = TILE.FEN
    }
    else {
      grid[i] = biomeFor(warmth[i], moisture[i])
    }
  }

  paintEmberfields(grid, size, seed)

  return grid
}

/**
 * Turns a few small patches deep inside crag ranges into emberfields.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 */
function paintEmberfields(grid, size, seed) {
  const rng = mulberry32(seed + 3000)
  const cores = []

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let ringed = grid[y * size + x] === TILE.CRAGS

      for (let dy = -1; dy <= 1 && ringed; dy++) {
        for (let dx = -1; dx <= 1; dx++) {
          const tile = grid[wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)]

          if (tile !== TILE.CRAGS && tile !== TILE.DOWNS) {
            ringed = false
          }
        }
      }

      if (ringed) {
        cores.push([x, y])
      }
    }
  }

  const patches = groundCount(EMBER_PATCHES, size)

  for (let patch = 0; patch < patches && cores.length > 0; patch++) {
    const [cx, cy] = cores[Math.floor(rng() * cores.length)]

    for (let dy = -1; dy <= 1; dy++) {
      for (let dx = -1; dx <= 1; dx++) {
        const i = wrapIndex(cy + dy, size) * size + wrapIndex(cx + dx, size)
        const keep = dx === 0 && dy === 0

        if (grid[i] === TILE.CRAGS && (keep || rng() < EMBER_RIM_SHARE)) {
          grid[i] = TILE.EMBERFIELD
        }
      }
    }
  }
}
