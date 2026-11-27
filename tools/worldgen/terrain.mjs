// @ts-check

import { fbm, smoothstep } from '../../shared/noise.mjs'
import { mulberry32 } from '../../shared/rng.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { buildClimate } from './climate.mjs'
import { buildElevation } from './continents.mjs'
import { layLakes } from './lakes.mjs'
import { groundCount, groundCycles, layoutCycles } from './map-scale.mjs'
import { placePasses } from './passes.mjs'
import { rangeField } from './range-field.mjs'
import { placeRanges } from './ranges.mjs'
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
 * Hill country away from the ranges: rolling downs on the highest of the land, by a
 * noise of the layout three cycles across the map (on Meridian a patch of hills a
 * kilometre or two across), this share of all the land; and, in the heart of it (the
 * upper half of its noise), tors, crags that break out on the tops of the downs as on
 * Dartmoor. How high hill country rises is how wide it is (`tools/relief/relief.mjs`),
 * so it stays low and rolling.
 */
const HILL_COUNTRY = Object.freeze({ share: 0.06, cycles: 3, octaves: 4, torsFrom: 0.5 })

/**
 * How hill country fades out toward a range, in the range's half-widths beyond its foot:
 * from none at the first figure out to its full share at the second, so no hill country
 * runs into the neck of a pass and fills it, nor joins a range's foot as a shapeless
 * swell, and its edge there is the noise's own, not a line drawn round the range.
 */
const HILL_COUNTRY_OFF_RANGES = Object.freeze({ none: 0.5, full: 1.5 })

/**
 * The ridges and valleys that break a range's crest up: ground at its real size, about
 * 500 m from ridge to ridge. Crags stand on the ridges; between them the hills run on.
 */
const RIDGES = Object.freeze({ cycles: 10, octaves: 4 })

/**
 * Crags: the bare rock of a range's high crest, and the tors of the hill country. They
 * stand where a tile lies at least this share of the way from a range's foot to its
 * crest, or in the heart of the hill country (`HILL_COUNTRY`); where no pass's neck
 * holds the hills narrower than this share of the farthest it cuts them back
 * (`range-field.mjs`), so no crag stands on or beside a col; and on the highest ridges
 * there, as many as make this share of all the upland, as the old massifs had.
 */
const CRAGS_FROM = 0.45
const CRAGS_NOT_UNDER_WIDTH = 0.8
const CRAGS_OF_UPLAND = 0.22

/**
 * How much a range raises the land under it, at its crest, against a continent's own
 * lift of 1.25 (`continents.mjs`): mountains are land, so the coast keeps to a range's
 * foot instead of cutting through it, and the low strip along the shore, where no hill
 * rises, does not take a bite out of it.
 */
const RANGE_LIFT = 0.35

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
 * `buildElevation`, the mountain ranges and their passes from `ranges.mjs` with crags on
 * their crests, hill country, emberfields, and a biome for every other land tile from
 * the climate.
 *
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @returns {{ grid: Uint8Array, ranges: import('./ranges.mjs').Range[] }
 *   & import('./rivers.mjs').LandFall} Row-major tile numbers; the ranges and their
 *   passes, which the roads cross; and the lie of the land and how wet each tile is,
 *   which the rivers follow.
 */
export function paintTerrain(size, seed) {
  const count = size * size
  const { elevation, lie, plan } = buildElevation(size, seed)
  const ranges = placeRanges(plan, size, seed)

  layLakes(elevation, plan, size, plan.continents.map((_, continent) =>
    /** @type {import('./ranges.mjs').Range} */ (
      ranges.find((range) => range.continent === continent)).side))

  const all = Array.from({ length: count }, (_, i) => i)
  // A first look at the land, the ranges laid but not yet pinched, to find where the
  // way over each pass is land off the shore.
  const unpinched = rangeField(ranges, size, seed)
  const lifted = Float32Array.from(elevation, (e, i) =>
    e + RANGE_LIFT * Math.max(0, unpinched.height[i]))
  const firstShore = quantile(lifted, all, SHALLOW_SHARE)
  const firstLowLand = quantile(lifted, all.filter((i) => lifted[i] >= firstShore), LOWLAND_SHARE)

  placePasses(ranges, size, seed,
    { land: (i) => lifted[i] >= firstShore, hilly: (i) => lifted[i] > firstLowLand })

  const range = rangeField(ranges, size, seed)

  for (let i = 0; i < count; i++) {
    elevation[i] += RANGE_LIFT * Math.max(0, range.height[i])
  }

  const hillCountry = new Float32Array(count)
  const ridge = new Float32Array(count)
  const hillCycles = layoutCycles(HILL_COUNTRY.cycles)
  const ridgeCycles = groundCycles(RIDGES.cycles, size)

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const u = x / size
      const v = y / size

      hillCountry[y * size + x] = 0.5
        + 0.5 * fbm(u, v, hillCycles, HILL_COUNTRY.octaves, seed + 1000)
      ridge[y * size + x] = 1 - Math.abs(fbm(u, v, ridgeCycles, RIDGES.octaves, seed + 1100))
    }
  }

  const deepLimit = quantile(elevation, all, DEEP_SHARE)
  const waterLimit = quantile(elevation, all, WATER_SHARE)
  const shallowLimit = quantile(elevation, all, SHALLOW_SHARE)
  const land = all.filter((i) => elevation[i] >= shallowLimit)
  const lowLand = quantile(elevation, land, LOWLAND_SHARE)
  const highLand = quantile(elevation, land, TOP_SHARE)
  // The hill noise, faded out toward the ranges.
  const rolling = Float32Array.from(hillCountry, (hill, i) => hill
    * smoothstep(-HILL_COUNTRY_OFF_RANGES.none, -HILL_COUNTRY_OFF_RANGES.full, range.near[i]))
  const downsFrom = quantile(rolling, land, 1 - HILL_COUNTRY.share)
  const downs = (/** @type {number} */ i) => rolling[i] >= downsFrom
  const torsFrom = downsFrom + (1 - downsFrom) * HILL_COUNTRY.torsFrom
  const isHill = (/** @type {number} */ i) => elevation[i] > lowLand
    && (range.height[i] > 0 || downs(i))
  const crest = (/** @type {number} */ i) => isHill(i) && range.width[i] >= CRAGS_NOT_UNDER_WIDTH
    && (range.height[i] >= CRAGS_FROM || (downs(i) && rolling[i] >= torsFrom))
  const crests = land.filter(crest)
  const ridgeLimit = quantile(ridge, crests,
    1 - Math.min(1, CRAGS_OF_UPLAND * land.filter(isHill).length / Math.max(1, crests.length)))
  const isCrag = (/** @type {number} */ i) => crest(i) && ridge[i] >= ridgeLimit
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

  return { grid, lie, moisture, ranges }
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
