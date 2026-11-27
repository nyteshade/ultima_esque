// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { reliefField } from '../relief/relief.mjs'
import { distanceTo } from './distance-to.mjs'
import { drainage, gatherRain } from './drainage.mjs'
import { theSea } from './landmasses.mjs'
import { groundCycles } from './map-scale.mjs'
import { TILE, isWater } from './tiles.mjs'

/**
 * How much wet ground a stream must drain before it shows as a river on the map, in
 * square kilometres of ground at the wettest: four hundredths, four hectares, in drier
 * ground proportionately more. Streams begin draining a hectare to a square kilometre in
 * humid country (channel heads in the hills of Britain drain a few hectares); drawn from
 * here, the map's rivers come to about a kilometre of river to each square kilometre of
 * its wetter land, as a temperate lowland is drained, and fewer in dry country, where
 * the same ground gathers less rain.
 */
const RIVER_FROM_KM2 = 0.035

/**
 * How wet ground must be before any of its rain runs off, 0 to 1: the wetness under
 * which the hot belt is desert (`biomeFor` in `terrain.mjs`). Below it the rain that falls
 * is all taken back by the sun and the plants, as in a desert, where streams rise only
 * after a storm and sink into the sand; above it the share that runs off grows with the
 * wetness, to all of it at the wettest. So a desert feeds no river, though a river from
 * wetter country may cross it, as the Nile crosses the Sahara.
 */
const ARID = 0.36

/** Square meters in a square kilometre. */
const M2_PER_KM2 = 1e6

/**
 * How the land falls for the water, in tiles of height. The coast: the land rises this
 * high over this far in from the shore, a gentle shore rise of 10 m over 600 m, so water
 * near the sea runs to it. The tilt: a continent's plain rises this high from its low end
 * to its high end (`continents.mjs`), a few kilometres away. The valley: it rises this
 * high from its backbone to one half-width out, and no higher beyond, so the water of its
 * interior gathers into a trunk river along the backbone and runs down the tilt to the
 * sea, its tributaries coming in from either side. All three are gentle beside the hills,
 * which stand on the plain by their relief (`tools/relief/relief.mjs`), up to thirty
 * tiles within 450 m, so the water runs down out of the hills first, by their valleys,
 * and then along the plain. None of them shapes the ground that is built: they only lead
 * the water, and the rivers are cut to sea level.
 */
const COAST_RISE = Object.freeze({ tiles: 2, overTiles: 60 })
const TILT_TILES = 40
const VALLEY_TILES = 12

/**
 * The small rises and hollows of the plain that a river winds between, ground at its
 * real size: noise whose broadest swells are about 130 m apart (four cycles across the
 * reference map), each finer octave half as far apart and half as high, the finest about
 * 8 m. Its broadest swell is this many tiles high, about a hundredth of its width, so at
 * every scale its slopes are a little under the plain's own fall (about 1 in 10 for the
 * water): enough to bend a river this way and that, as a plain's river winds, not so much
 * that it pits the plain with hollows, across whose filled water a river would run
 * dead straight.
 */
const MEANDER = Object.freeze({ tiles: 6, cycles: 4, octaves: 5 })
const WIGGLE = Object.freeze({ tiles: 1.5, cycles: 32, octaves: 2 })

/** How near the crags a river may rise, in tiles: no nearer than the next tile but one. */
const CRAG_BANK = Math.SQRT2

/** Ground no river crosses: bare rock, off which the water runs. */
const ROCK = new Set([TILE.CRAGS, TILE.EMBERFIELD])

/** Ground no river is cut through: the rock, a bridge's water, and a river already. */
const NOT_RIVER = new Set([TILE.CRAGS, TILE.EMBERFIELD, TILE.BRIDGE, TILE.RIVER])

/** The hills, whose relief the water runs down. */
const HILLS = new Set([TILE.DOWNS, TILE.CRAGS, TILE.EMBERFIELD])

/**
 * @typedef {object} LandFall
 * @property {import('./continents.mjs').Lie} lie - The lie of the continents' land.
 * @property {Float32Array} moisture - How wet each tile is, 0 to 1.
 */

/**
 * Works out how high each tile stands for the water: the hills' relief, on a plain that
 * rises from the shore and tilts along its continent, with its small rises and hollows.
 *
 * @param {Uint8Array} grid - Row-major tile numbers.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @param {import('./continents.mjs').Lie} lie - The lie of the continents' land.
 * @returns {Float32Array} Height for the water, in tiles.
 */
export function landFall(grid, size, seed, lie) {
  const relief = reliefField((i) => HILLS.has(grid[i]), () => false, size)
  const fromShore = distanceTo((i) => isWater(grid[i]), size, COAST_RISE.overTiles)
  const cycles = groundCycles(MEANDER.cycles, size)
  const wiggles = groundCycles(WIGGLE.cycles, size)

  return Float32Array.from(relief, (height, i) => {
    const x = i % size
    const y = (i - x) / size

    return height + COAST_RISE.tiles * Math.min(1, fromShore[i] / COAST_RISE.overTiles)
      + TILT_TILES * lie.along[i] + VALLEY_TILES * Math.min(1, lie.across[i])
      + MEANDER.tiles * fbm(x / size, y / size, cycles, MEANDER.octaves, seed + 8900)
      + WIGGLE.tiles * fbm(x / size, y / size, wiggles, WIGGLE.octaves, seed + 8950)
  })
}

/**
 * Carves rivers into a painted map.
 *
 * The rain on every tile runs down the fall of the land to the sea (`drainage.mjs`):
 * down out of the hills by their valleys, then across the plain, through any lake on its
 * way. Where enough of it has gathered, the stream shows as a river, and runs on down to
 * the water; a smaller stream that meets it joins it as a tributary. A river rises in the hills or
 * on a wet plain, never crosses bare rock, and never climbs: its water runs only down,
 * or level out of a hollow. It is drawn at sea level, and the precompute step lets the
 * hills down to it where it runs through them: their relief rises from its banks.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @param {number} tileMeters - Side of a tile, in meters.
 * @param {LandFall} land - The lie of the land, and how wet each tile is.
 * @returns {number} How many river tiles were carved.
 */
export function carveRivers(grid, size, seed, tileMeters, land) {
  const count = size * size
  const fall = landFall(grid, size, seed, land.lie)
  // Bridges stand over the water of a strait, so a river that reaches one has reached
  // the sea.
  const wet = (/** @type {number} */ i) => isWater(grid[i]) || grid[i] === TILE.BRIDGE
  const sea = theSea(grid, size)
  // The water ends at the sea. A lake fills and spills over its lowest shore, so the
  // river that feeds it runs on out of it, down to the sea.
  const drained = drainage(fall, (i) => sea[i] === 1 || grid[i] === TILE.BRIDGE,
    (i) => !ROCK.has(grid[i]), size, seed + 8950)
  const through = gatherRain(drained,
    (i) => Math.max(0, land.moisture[i] - ARID) / (1 - ARID), count)
  const tileKm2 = tileMeters * tileMeters / M2_PER_KM2
  const toRock = distanceTo((i) => ROCK.has(grid[i]), size, CRAG_BANK)
  // A river begins a tile off the crags: it is drawn at sea level, and a crag's cliff
  // standing straight out of its spring would be no river bank.
  const river = (/** @type {number} */ i) => !wet(i) && !NOT_RIVER.has(grid[i])
    && through[i] * tileKm2 >= RIVER_FROM_KM2
  const flows = new Uint8Array(count)
  const fed = new Uint8Array(count)

  // From the highest tile down. The water through a tile only grows on its way down, so
  // once a river has begun every tile below it is river too, to the water.
  for (let at = drained.reached - 1; at >= 0; at--) {
    const tile = drained.order[at]

    if (river(tile) && (fed[tile] === 1 || toRock[tile] > CRAG_BANK)) {
      flows[tile] = 1
      fed[drained.down[tile]] = 1
    }
  }

  let carved = 0

  for (let tile = 0; tile < count; tile++) {
    if (flows[tile] !== 1 || NOT_RIVER.has(grid[tile])) {
      continue
    }

    const below = drained.down[tile]
    // A step to a diagonal neighbour takes the corner too, so the river is joined edge
    // to edge.
    const corner = Math.floor(tile / size) * size + below % size
    const diagonal = tile % size !== below % size
      && Math.floor(tile / size) !== Math.floor(below / size)

    for (const cut of diagonal ? [tile, corner] : [tile]) {
      if (!wet(cut) && !NOT_RIVER.has(grid[cut])) {
        grid[cut] = TILE.RIVER
        carved++
      }
    }
  }

  return carved
}
