// @ts-check

// The plain rule of what grows in one cell of ground cover: where each clump of grass,
// stand of flowers and tuft of crop is rooted, how it is turned, how large it is and what
// color. `grass.js` draws the cells. It imports by relative paths only, and is handed
// the one thing it needs of three.js (a color read into linear light), so it loads under
// Node. `native/rules/src/grass/grass_cover.rs` is the same rule in Rust.

import { own } from '../../shared/own.mjs'
import { hashInts, mulberry32 } from '../../shared/rng.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { repeatFitting } from '../map-repeat.js'

/**
 * Side wanted for one cell of ground cover, in meters: small enough that a cell is built
 * within a frame and thrown away soon after it is out of range, large enough that the
 * ground round the avatar is a few hundred cells and not thousands. The side used on a
 * map is `grassCell`'s, the nearest to this that fits the map a whole number of times.
 */
export const CELL = 8

/**
 * @typedef {object} GrassCell
 * @property {number} width - How far one cell of ground cover runs east, in meters.
 * @property {number} depth - How far it runs south, in meters.
 */

/**
 * The size of one cell of ground cover on a map: the nearest to `CELL` that fits the map
 * a whole number of times each way, as `repeatFitting` of `map-repeat.js` fits the sea's
 * patterns, so that the cells repeat with the map and the ground cover a whole map on is
 * the same ground cover. On a map whose size `CELL` divides, as Meridian's 5120 m, it is
 * `CELL` exactly.
 *
 * @param {{ widthTiles: number, heightTiles: number, tileSizeMeters: number }} manifest -
 *   The world manifest.
 * @returns {GrassCell} The cell's size, in meters.
 */
export function grassCell(manifest) {
  return {
    width: repeatFitting(CELL, manifest.widthTiles * manifest.tileSizeMeters),
    depth: repeatFitting(CELL, manifest.heightTiles * manifest.tileSizeMeters),
  }
}

/** How thickly grass grows on each terrain, 0–1. Terrains not listed grow none. */
export const GRASS_COVER = Object.freeze({
  grass: 1,
  scrub: 0.6,
  forest: 0.5,
  hills: 0.55,
  swamp: 0.65,
  savanna: 0.7,
  jungle: 0.7,
  taiga: 0.35,
  tundra: 0.3,
})

/** How thickly wildflowers grow on each terrain, 0–1. */
export const FLOWER_COVER = Object.freeze({
  grass: 1,
  scrub: 0.5,
  hills: 0.4,
  forest: 0.25,
  savanna: 0.2,
  tundra: 0.25,
  taiga: 0.15,
})

/** Where crops stand: on farmland and nowhere else. */
export const CROP_COVER = Object.freeze({ farmland: 1 })

/** Colors wildflowers come in. */
export const PETALS = Object.freeze(
  ['#f4f1e4', '#f2d24a', '#b98ae0', '#e2596a', '#f09a3e', '#7fa8e8'],
)

/** The green of new growth, which every clump of grass is tinted toward, and by how much. */
export const FRESH = '#86b548'
export const FRESH_SHARE = 0.3

/** Ripe grain, and the green crop some plots are under instead. */
export const RIPE_CROP = '#d6b95a'
export const GREEN_CROP = '#5f9a3c'

/** The terrain worn bare by feet and wheels. */
export const ROAD = 'road'

/**
 * The kinds of ground cover, in the order they are scattered. `density` is how many are
 * tried for each square meter, `cover` how thickly the kind grows on each terrain, `salt`
 * what sets its scatter apart from the other kinds', `scale` how large one is drawn (from
 * the first number, by up to the second), `flowers` whether it comes in drifts of one
 * color, and `crop` whether it is sown in plots.
 */
export const COVER_KINDS = Object.freeze([
  Object.freeze({
    name: 'grass', density: 4.5, cover: GRASS_COVER, salt: 5150, scale: [0.7, 0.75],
    flowers: false, crop: false,
  }),
  Object.freeze({
    name: 'flowers', density: 0.3, cover: FLOWER_COVER, salt: 6260, scale: [0.55, 0.4],
    flowers: true, crop: false,
  }),
  Object.freeze({
    name: 'crop', density: 7, cover: CROP_COVER, salt: 7370, scale: [1.7, 0.35],
    flowers: false, crop: true,
  }),
])

/** How bright a clump is against its tint: from this, by up to the next. */
export const DIMMEST = 0.85
export const BRIGHT_RANGE = 0.35

/** A clump of grass is this much brighter again than the ground it grows from. */
export const GRASS_LIFT = 1.02

/** A crop's brightness runs from this, by up to the next, as the clump's own does. */
export const CROP_DIMMEST = 0.9
export const CROP_BRIGHT_RANGE = 0.2

/** Nothing grows on ground lower than this above mean sea level, in meters: the beach. */
export const SHORE_BARE_BELOW = 0.35

/**
 * Nothing grows where the ground rises or falls by more than `STEEP_RISE` meters over
 * `STEEP_RUN` tiles east or south.
 */
export const STEEP_RUN = 0.1
export const STEEP_RISE = 0.7

/** Nothing grows where more than this share of the ground is road. */
export const TRODDEN_BARE_ABOVE = 0.55

/** Flowers come in drifts this many cells across, all of one color. */
export const DRIFT_CELLS = 3

/**
 * How thick a drift of flowers is: from `DRIFT_THINNEST` of the terrain's own cover, by
 * up to `DRIFT_RANGE` more, in one of `DRIFT_STEPS` steps.
 */
export const DRIFT_THINNEST = 0.25
export const DRIFT_RANGE = 0.75
export const DRIFT_STEPS = 100

/** A flower is of its drift's color unless its own draw is this or more: then it strays. */
export const TRUE_TO_DRIFT_BELOW = 0.8

/**
 * Farmland is a patchwork of plots `PLOT_TILES` tiles across. Each is one of `PLOT_KINDS`
 * kinds, told apart by `PLOT_SALT`: most under ripe grain, kind `PLOT_GREEN` under a
 * green crop `GREEN_CROP_SCALE` as tall, and kind `PLOT_FALLOW` lying fallow.
 */
export const PLOT_TILES = 2
export const PLOT_KINDS = 6
export const PLOT_SALT = 7717
export const PLOT_GREEN = 4
export const PLOT_FALLOW = 5
export const GREEN_CROP_SCALE = 0.5

/** How far above its root the tallest clump can reach, in meters, for the cell's bounds. */
export const TALLEST = 1.5

/** The cell's bounding sphere is this share of the corner-to-corner reach of its box. */
export const BOUNDS_SHARE = 0.75

/** Each vertex stores its four strongest terrains. Mirrors `shared/world-loader.mjs`. */
const MATERIALS_PER_VERTEX = 4

/** The largest stored weight; a vertex's four weights sum to it. */
const WEIGHT_MAX = 255

/**
 * @typedef {{ r: number, g: number, b: number }} LinearColor Red, green and blue in
 *   linear light, 0–1 each. A `THREE.Color` is one.
 */

/**
 * @typedef {object} CellCover
 * @property {number[]} offsets - Three numbers a clump: its root in meters east of the
 *   cell's corner, above the sea, and south of the cell's corner.
 * @property {number[]} shapes - Two numbers a clump: how far it is turned, in radians,
 *   and how large it is drawn, 1 for the clump's own size.
 * @property {number[]} tints - Three numbers a clump: red, green and blue in linear
 *   light, which the clump's own lightness is multiplied by.
 * @property {number} low - Height of the lowest root, in meters.
 * @property {number} high - Height the tallest clump can reach, in meters.
 */

/**
 * The sphere that holds everything a cell grows.
 *
 * @param {number} low - Height of the lowest root, in meters.
 * @param {number} high - Height the tallest clump can reach, in meters.
 * @param {GrassCell} cell - The cell's size, from `grassCell`.
 * @returns {{ x: number, y: number, z: number, radius: number }} Its middle from the
 *   cell's corner, in meters east, above the sea and south, and its radius in meters:
 *   `BOUNDS_SHARE` of the reach of the cell's longer side and its height, which is never
 *   less than half the box's corner-to-corner reach.
 */
export function coverBounds(low, high, cell) {
  return {
    x: cell.width / 2,
    y: (low + high) / 2,
    z: cell.depth / 2,
    radius: Math.hypot(Math.max(cell.width, cell.depth), high - low) * BOUNDS_SHARE,
  }
}

/**
 * Creates the rule of what grows in each cell of ground cover.
 *
 * A cell's contents depend only on its wrapped map position, so the ground looks the same
 * on every visit and matches across the wrap seam. Flowers grow in drifts of one color
 * instead of an even mix, as they do in a real meadow.
 *
 * @param {import('../../shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('../../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {(hex: string) => LinearColor} colorOf - Reads a color written as `#rrggbb` into
 *   linear light, as `new THREE.Color(hex)` does.
 * @returns {(kind: number, ix: number, iz: number) => CellCover | null} Fills one cell
 *   with one of `COVER_KINDS`, given as its position in that list, and the cell's column
 *   and row, which need not be wrapped. `null` if none of it grows there. It throws a
 *   `RangeError` when the world holds no materials where a clump would root (the cell is
 *   not a finite place, or the grids are shorter than the manifest says), or when a
 *   material there is a terrain the manifest does not list, in the words `groundColor`
 *   of `terrain/ground-color.js` refuses the same with.
 */
export function createGrassCover(world, sampler, colorOf) {
  const { manifest } = world
  const { tileSizeMeters: ts, widthTiles, heightTiles, verticesPerTile: vpt } = manifest
  const across = manifest.vertexWidth
  const down = manifest.vertexHeight
  const cell = grassCell(manifest)
  const sea = manifest.seaLevel * ts
  // Whole numbers, but for rounding: the cell was fitted to the map.
  const cellsAcross = Math.round(widthTiles * ts / cell.width)
  const cellsDown = Math.round(heightTiles * ts / cell.depth)
  const fresh = colorOf(FRESH)
  const ripe = colorOf(RIPE_CROP)
  const greenCrop = colorOf(GREEN_CROP)
  const ground = manifest.terrains.map((/** @type {any} */ t) => colorOf(t.color))
  const road = manifest.terrains.findIndex((/** @type {any} */ t) => t.id === ROAD)
  const covers = COVER_KINDS.map((kind) =>
    manifest.terrains.map((/** @type {any} */ t) => own(kind.cover, t.id) ?? 0))
  const petals = PETALS.map(colorOf)
  // The grid holds as many vertices as both of its halves hold in full.
  const held = Math.floor(
    Math.min(world.materialIds.length, world.materialWeights.length) / MATERIALS_PER_VERTEX,
  )

  return (kindIndex, ix, iz) => {
    const kind = COVER_KINDS[kindIndex]
    const cover = covers[kindIndex]
    const wx = wrapIndex(ix, cellsAcross)
    const wz = wrapIndex(iz, cellsDown)
    const rng = mulberry32(hashInts(wx, wz, kind.salt))
    const drift = hashInts(Math.floor(wx / DRIFT_CELLS), Math.floor(wz / DRIFT_CELLS), kind.salt)
    const count = Math.round(cell.width * cell.depth * kind.density)
    const offsets = []
    const shapes = []
    const tints = []
    let low = Infinity
    let high = -Infinity

    for (let i = 0; i < count; i++) {
      const lx = rng() * cell.width
      const lz = rng() * cell.depth
      const turn = rng() * Math.PI * 2
      let scale = kind.scale[0] + kind.scale[1] * rng()
      const bright = DIMMEST + BRIGHT_RANGE * rng()
      const chance = rng()
      const stray = rng()
      const tx = (wx * cell.width + lx) / ts
      const ty = (wz * cell.depth + lz) / ts
      const height = sampler.heightAt(tx, ty) * ts
      const vertex = wrapIndex(Math.round(ty * vpt), down) * across
        + wrapIndex(Math.round(tx * vpt), across)
      let grows = 0
      let trodden = 0
      let r = 0
      let g = 0
      let b = 0

      if (!Number.isInteger(vertex) || vertex < 0 || vertex >= held) {
        throw new RangeError(
          `no materials at vertex ${vertex}, expected a whole number below ${held}`,
        )
      }

      for (let slot = 0; slot < MATERIALS_PER_VERTEX; slot++) {
        const weight = world.materialWeights[vertex * MATERIALS_PER_VERTEX + slot] / WEIGHT_MAX
        const terrain = world.materialIds[vertex * MATERIALS_PER_VERTEX + slot]

        if (ground[terrain] === undefined) {
          throw new RangeError(
            `the grid names terrain ${terrain}, and the manifest lists only ${
              ground.length} terrains`,
          )
        }

        grows += weight * cover[terrain]
        trodden += terrain === road ? weight : 0
        r += ground[terrain].r * weight
        g += ground[terrain].g * weight
        b += ground[terrain].b * weight
      }

      const steep = Math.abs(sampler.heightAt(tx + STEEP_RUN, ty) * ts - height) > STEEP_RISE
        || Math.abs(sampler.heightAt(tx, ty + STEEP_RUN) * ts - height) > STEEP_RISE
      const thin = kind.flowers
        ? DRIFT_THINNEST + DRIFT_RANGE * ((drift >>> 8) % DRIFT_STEPS) / DRIFT_STEPS
        : 1
      const plot = kind.crop
        ? hashInts(Math.floor(tx / PLOT_TILES), Math.floor(ty / PLOT_TILES), PLOT_SALT) % PLOT_KINDS
        : 0

      if (chance >= grows * thin || height - sea < SHORE_BARE_BELOW || steep
        || trodden > TRODDEN_BARE_ABOVE || plot === PLOT_FALLOW) {
        continue
      }

      if (kind.flowers) {
        const petal = petals[(stray < TRUE_TO_DRIFT_BELOW ? drift : drift + i) % petals.length]

        r = petal.r * bright
        g = petal.g * bright
        b = petal.b * bright
      }
      else if (kind.crop) {
        const sown = plot === PLOT_GREEN ? greenCrop : ripe
        const shine = CROP_DIMMEST + CROP_BRIGHT_RANGE * (bright - DIMMEST) / BRIGHT_RANGE

        r = sown.r * shine
        g = sown.g * shine
        b = sown.b * shine
        scale *= plot === PLOT_GREEN ? GREEN_CROP_SCALE : 1
      }
      else {
        // As `Color.lerp` toward the fresh green, then `multiplyScalar`.
        r = (r + (fresh.r - r) * FRESH_SHARE) * (bright * GRASS_LIFT)
        g = (g + (fresh.g - g) * FRESH_SHARE) * (bright * GRASS_LIFT)
        b = (b + (fresh.b - b) * FRESH_SHARE) * (bright * GRASS_LIFT)
      }

      offsets.push(lx, height, lz)
      shapes.push(turn, scale)
      tints.push(r, g, b)
      low = Math.min(low, height)
      high = Math.max(high, height + TALLEST)
    }

    return offsets.length === 0 ? null : { offsets, shapes, tints, low, high }
  }
}
