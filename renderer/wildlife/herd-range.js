// @ts-check

// The plain rule of the herds that graze the open country: which squares of the map have
// a herd, of what animal and how many, and how each animal wanders, grazes, bolts and
// beds down (`herd-animal.js`). `herds.js` draws them. Imported by relative paths, so
// that this file loads under Node and the rule can be tested there.
// `native/rules/src/wildlife/herds/` is the same rule in Rust.
import { own } from '../../shared/own.mjs'
import { hashInts, mulberry32 } from '../../shared/rng.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { repeatFitting } from '../map-repeat.js'
import { terrainIdAt } from '../terrain-id-at.js'
import { BLOCKED_FROM, carryAnimal, ROAM, stepAnimal } from './herd-animal.js'

/**
 * Side wanted for the squares the map is divided into for placing herds, in tiles: room
 * for one herd's roaming (`ROAM`, 22 m, a little over four tiles across on Meridian) with
 * several times that of empty country between one herd and the next. `herdSquares` fits
 * it to the map, so the squares need not be exactly this.
 */
export const HERD_RANGE = 32

/** What grazes on each kind of ground. Ground not listed has no herds. */
export const GRAZERS = Object.freeze({
  grass: { coat: '#8a6a4a', belly: '#c9b79a', size: 1, horns: true },
  scrub: { coat: '#d9d4c6', belly: '#efeadf', size: 0.72, horns: false },
  savanna: { coat: '#b08a55', belly: '#e0cfa8', size: 1.05, horns: true },
  tundra: { coat: '#6f6558', belly: '#b8b0a2', size: 1.15, horns: true },
  hills: { coat: '#cfc9bb', belly: '#e8e3d8', size: 0.7, horns: false },
  forest: { coat: '#8a5a3a', belly: '#d9c9a8', size: 0.92, horns: false, antlers: true },
  taiga: { coat: '#5a4a3c', belly: '#8a7a66', size: 1.25, horns: false, antlers: true },
  desert: { coat: '#c9a56a', belly: '#dcc08a', size: 1.45, horns: false, hump: true },
})

/** Mixed into the seed of every square's herd, so herds differ from other seeded things. */
const SEED_SALT = 4242

/** A herd's home is this far into its square, as a share of its side, plus up to `HOME_RANGE`. */
const HOME_INSET = 0.25
const HOME_RANGE = 0.5

/** The chance that a square of the right ground has no herd all the same. */
const EMPTY = 0.35

/** The fewest animals in a herd, and how many more there may be. */
const FEWEST = 4
const MORE = 6

/** An animal's size, as a share of its kind's: this, plus up to `SIZE_RANGE`. */
const SMALLEST = 0.8
const SIZE_RANGE = 0.35

/** A herd starts scattered within this share of its roaming. */
const SCATTER = 0.6

/** An animal starts with up to this long to rest, in seconds, and this far into its stride. */
const FIRST_REST = 12
const FIRST_STRIDE = 6

/**
 * The largest number up to which every whole number is a number of its own: 2 to the
 * power 53. Squares numbered further out than this are not counted one by one.
 */
const COUNTED_BY_ONES = 2 ** 53

/** Herds two squares off or less are kept; those one square off or less are alive. */
const KEPT = 2
const ALIVE = 1

/**
 * @typedef {object} Herd
 * @property {string} ground - ID of the terrain the herd lives on: its key in `GRAZERS`.
 * @property {import('./herd-animal.js').Animal[]} animals - Its animals.
 */

/**
 * How the map is divided into squares for placing herds.
 *
 * @typedef {object} HerdSquares
 * @property {number} across - How many squares there are from west to east: at least 1.
 * @property {number} down - How many there are from north to south: at least 1.
 * @property {number} width - How far a square runs west to east, in tiles.
 * @property {number} height - How far it runs north to south, in tiles.
 */

/**
 * Divides a map into squares for placing herds: each as near `HERD_RANGE` on a side as
 * fits the map a whole number of times each way, by the one rule of `map-repeat.js`. So
 * the squares, and the herds in them, are the same a whole map east or south on a map of
 * any size. On a map that is not square the "squares" are a little oblong.
 *
 * @param {any} manifest - The world manifest.
 * @returns {HerdSquares} The squares.
 */
export function herdSquares(manifest) {
  const width = repeatFitting(HERD_RANGE, manifest.widthTiles)
  const height = repeatFitting(HERD_RANGE, manifest.heightTiles)

  return {
    // Whole numbers but for the last place of the division: rounded, they are whole.
    across: Math.round(manifest.widthTiles / width),
    down: Math.round(manifest.heightTiles / height),
    width,
    height,
  }
}

/**
 * Says what herd lives in a square of the map, if any. A herd is always found in the
 * same place: it is drawn from the square's own number, the same a whole map away.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {number} sx - Square column. Not wrapped.
 * @param {number} sy - Square row. Not wrapped.
 * @returns {Herd | null} The herd as it first stands, if one lives there.
 * @throws {RangeError} When the square is not a finite number, so it has no ground.
 */
export function settleHerd(manifest, sampler, sx, sy) {
  const ts = manifest.tileSizeMeters
  const squares = herdSquares(manifest)
  const rng = mulberry32(hashInts(
    wrapIndex(sx, squares.across), wrapIndex(sy, squares.down), SEED_SALT,
  ))
  const homeX = (sx + HOME_INSET + rng() * HOME_RANGE) * squares.width
  const homeY = (sy + HOME_INSET + rng() * HOME_RANGE) * squares.height
  const ground = terrainIdAt(manifest, sampler, homeX, homeY)
  const kind = own(/** @type {Record<string, { size: number }>} */ (GRAZERS), ground)

  if (!kind || rng() < EMPTY || sampler.blockedAt(homeX, homeY) >= BLOCKED_FROM) {
    return null
  }

  const animals = Array.from({ length: FEWEST + Math.floor(rng() * MORE) }, () => {
    const size = kind.size * (SMALLEST + rng() * SIZE_RANGE)
    const turn = rng() * Math.PI * 2
    const reach = rng() * ROAM * SCATTER

    return {
      size,
      x: homeX * ts + Math.cos(turn) * reach,
      z: homeY * ts + Math.sin(turn) * reach,
      goalX: homeX * ts,
      goalZ: homeY * ts,
      rest: rng() * FIRST_REST,
      stride: rng() * FIRST_STRIDE,
      homeX: homeX * ts,
      homeZ: homeY * ts,
      alarm: 0,
      down: 0,
      heading: 0,
      neck: 0,
      walking: false,
      y: 0,
    }
  })

  return { ground, animals }
}

/**
 * Creates the herds that graze the open country.
 *
 * The map is divided into squares, and a square whose middle is the right kind of ground
 * has a herd living there: deer on meadow, sheep on heath and downs, antelope on savanna,
 * reindeer on tundra. Only the herds in the squares around the avatar exist at any time.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1.
 * @returns {(dt: number, x: number, y: number, day?: number) => Map<string, Herd | null>}
 *   Call each frame with the frame's length, in seconds, taken as `frameLength` has it,
 *   the avatar's position in tiles, wrapped or not, and how much daylight there is, 0–1.
 *   Gives the squares kept, each under `column,row`, with its herd or `null` where none
 *   lives: those that stayed near, oldest first, then those brought along when the
 *   position is given a whole map from where it last was, each animal as it was, then
 *   those newly settled.
 *   Throws a `RangeError` for a position that is not a finite number.
 */
export function createHerdRange(manifest, sampler, random = Math.random) {
  const ts = manifest.tileSizeMeters
  const squares = herdSquares(manifest)
  /** @type {Map<string, Herd | null>} */
  const herds = new Map()

  return (length, x, y, day = 1) => {
    const here = { sx: Math.floor(x / squares.width), sy: Math.floor(y / squares.height) }

    // A place that is not a finite number has no square. Settling it refuses, in the one
    // set of words, before any herd that is kept is touched.
    if (!Number.isFinite(here.sx) || !Number.isFinite(here.sy)) {
      settleHerd(manifest, sampler, here.sx, here.sy)
    }

    const kept = [...herds].map(([key, herd]) => ({ at: key.split(',').map(Number), herd }))
    const far = (/** @type {number} */ sx, /** @type {number} */ sy) =>
      Math.abs(sx - here.sx) > KEPT || Math.abs(sy - here.sy) > KEPT

    herds.clear()

    for (const { at: [sx, sy], herd } of kept) {
      if (!far(sx, sy)) {
        herds.set(`${sx},${sy}`, herd)
      }
    }

    // The avatar may be given a whole map from where it last was: the same place. A
    // square left far behind is then looked for that many maps on, and if it is near
    // there its herd comes along, each animal as it was, rather than being forgotten
    // and settled afresh. On a map of few squares the place may be taken already.
    for (const { at: [sx, sy], herd } of kept) {
      const east = Math.round((here.sx - sx) / squares.across) * squares.across
      const south = Math.round((here.sy - sy) / squares.down) * squares.down
      // Squares numbered past what a number counts by ones cannot be told a map apart.
      const counted = Math.max(Math.abs(sx), Math.abs(sy), Math.abs(east), Math.abs(south))
        <= COUNTED_BY_ONES
      const key = `${sx + east},${sy + south}`

      if (!far(sx, sy) || !counted || far(sx + east, sy + south) || herds.has(key)) {
        continue
      }

      for (const animal of herd?.animals ?? []) {
        carryAnimal(animal, east * squares.width * ts, south * squares.height * ts)
      }

      herds.set(key, herd)
    }

    // Counted by how far off each square is, not by its own number: a square so far out
    // that adding one to its number leaves it unchanged would never be passed.
    for (let down = -ALIVE; down <= ALIVE; down++) {
      for (let across = -ALIVE; across <= ALIVE; across++) {
        const sx = here.sx + across
        const sy = here.sy + down
        const key = `${sx},${sy}`

        if (!herds.has(key)) {
          herds.set(key, settleHerd(manifest, sampler, sx, sy))
        }

        for (const animal of herds.get(key)?.animals ?? []) {
          stepAnimal(animal, length, x * ts, y * ts, day, sampler, manifest, random)
        }
      }
    }

    return herds
  }
}
