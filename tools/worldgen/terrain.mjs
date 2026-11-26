// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { mulberry32 } from '../../shared/rng.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { buildClimate } from './climate.mjs'
import { buildElevation } from './continents.mjs'
import { TILE } from './tiles.mjs'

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
  const ridge = new Float32Array(count)
  const scale = size / 256

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      ridge[y * size + x] = 1 - Math.abs(fbm(x / size, y / size, 5 * scale, 4, seed + 1000))
    }
  }

  const all = Array.from({ length: count }, (_, i) => i)
  const deepLimit = quantile(elevation, all, 0.52)
  const waterLimit = quantile(elevation, all, 0.655)
  const shallowLimit = quantile(elevation, all, 0.695)
  const land = all.filter((i) => elevation[i] >= shallowLimit)
  const lowLand = quantile(elevation, land, 0.18)
  const highLand = quantile(elevation, land, 0.995)
  const cragLimit = quantile(ridge, land, 0.92)
  const downsLimit = quantile(ridge, land, 0.82)
  const isLand = new Uint8Array(count)
  const altitude = new Float32Array(count)

  for (const i of land) {
    const upland = ridge[i] >= cragLimit ? 1 : ridge[i] >= downsLimit ? 0.45 : 0

    isLand[i] = 1
    altitude[i] = Math.min(1, Math.max(
      upland,
      (elevation[i] - shallowLimit) / (highLand - shallowLimit) * 0.5,
    ))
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
    else if (e > lowLand && ridge[i] >= cragLimit) {
      grid[i] = TILE.CRAGS
    }
    else if (e > lowLand && ridge[i] >= downsLimit) {
      grid[i] = TILE.DOWNS
    }
    else if (e <= lowLand && moisture[i] >= 0.6 && warmth[i] >= 0.19) {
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

  const patches = Math.round(2 * (size / 256) ** 2)

  for (let patch = 0; patch < patches && cores.length > 0; patch++) {
    const [cx, cy] = cores[Math.floor(rng() * cores.length)]

    for (let dy = -1; dy <= 1; dy++) {
      for (let dx = -1; dx <= 1; dx++) {
        const i = wrapIndex(cy + dy, size) * size + wrapIndex(cx + dx, size)
        const keep = dx === 0 && dy === 0

        if (grid[i] === TILE.CRAGS && (keep || rng() < 0.6)) {
          grid[i] = TILE.EMBERFIELD
        }
      }
    }
  }
}
