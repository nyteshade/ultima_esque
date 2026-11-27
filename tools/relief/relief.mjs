// @ts-check

import { gaussianBlurWrapped } from '../../shared/grid.mjs'
import { fbm, smoothstep } from '../../shared/noise.mjs'
import { distanceTo } from '../worldgen/distance-to.mjs'

// The relief of the land: how high the hills and mountains rise above the plain. The
// tile map says only where the upland is; its height comes from how far into the upland
// a place lies, so a broad massif rises high and a narrow ridge of hills stays low, the
// foot of every range meets the plain without a step, and the plain itself, where the
// rivers run at sea level and the settlements stand, is left as it is. Worldgen leads
// roads over the passes by it and the precompute step raises the ground by it. Heights
// and lengths are in tiles, as every height of the world is, so the land keeps its shape
// if the size of a tile changes; at Meridian's 10 m a tile the figures below are 300 m,
// 450 m and 40 m.

/**
 * How high the heart of a massif rises above the plain, in tiles: 30, 300 m. Crags add
 * their own height and their ridged rock on top of it (`metadata/terrain-catalog.json`),
 * so the highest peaks stand at about 400 m, below the cloud deck at 520 m
 * (`CLOUD_HEIGHT` in `renderer/weather/cloud-look.js`). A range here is about a
 * kilometre across and three or four long, on continents of 5 to 7 km
 * (`tools/worldgen/ranges.mjs`): the Malvern Hills, a ridge a kilometre or two across and
 * 13 km long, stand about 375 m above the Severn's plain, and the island hills of that
 * width, St Kilda's Hirta (430 m, 3 km across), as high. A range so narrow rising higher
 * would have flanks steeper than can be walked (`RELIEF_RISE_TILES`).
 */
export const RELIEF_PEAK_TILES = 30

/**
 * How far into the upland the ground keeps rising, in tiles: 45, 450 m. The rise follows
 * a smooth step, level at the foot and at the top, steepest half way, where it climbs
 * 1.5 times the peak over this, 1 in 1 (45°): a steep fellside that can still be walked
 * (the avatar climbs to 52°, `MAX_CLIMB` in `renderer/avatar.js`), gentler toward the
 * foot and the top, with the crags above it steeper still. A massif narrower than twice
 * this rises less high.
 */
export const RELIEF_RISE_TILES = 45

/**
 * How the height of the upland rolls: up to this share higher or lower than its relief,
 * over noise about 40 tiles (400 m) from one summit to the next, so a massif's heart is
 * not one flat top but summits with saddles between them, the passes. The noise has a
 * seed of its own, so worldgen, which leads roads and rivers by the relief, and the
 * precompute step, which raises the ground by it, see the same hills.
 */
export const RELIEF_ROLL = Object.freeze({
  share: 0.35, wavelengthTiles: 40, octaves: 3, seed: 7331,
})

/**
 * How far the top of a ridge is rounded, in tiles: a bell of this width (its standard
 * deviation), 40 m. Height by distance from the plain alone would crease the middle of
 * every ridge into a knife edge, where the distance turns from rising to falling, and a
 * pass's narrow neck worst of all: its col would be a blade the road could not climb over.
 * So the distance a tile's height is taken from is the lesser of its own and its
 * neighbours' mean, weighted by this bell: along a ridge's crest and across a col the
 * mean is the less, and the top rounds over some tens of meters into a crown or a saddle;
 * on a flank and at the foot of the hills the distance rises evenly or from nothing, the
 * mean is no less, and the ground is as it was, level with the plain at the foot.
 */
export const RELIEF_ROUNDING_TILES = 4

/**
 * How high the upland's own relief stands at a distance into it.
 *
 * @param {number} inward - Distance from the nearest plain, in tiles; 0 on the plain.
 * @returns {number} Height above the plain, in tiles.
 */
export function reliefAt(inward) {
  return RELIEF_PEAK_TILES * smoothstep(0, RELIEF_RISE_TILES, inward)
}

/**
 * How much the upland's height rolls at a tile: the factor its relief is multiplied by,
 * from `1 - RELIEF_ROLL.share` to `1 + RELIEF_ROLL.share`.
 *
 * @param {number} x - Tile column, from 0.
 * @param {number} y - Tile row, from 0.
 * @param {number} size - Map width and height, in tiles.
 * @returns {number} The factor.
 */
export function reliefRoll(x, y, size) {
  const cycles = Math.max(1, Math.round(size / RELIEF_ROLL.wavelengthTiles))

  return 1 + RELIEF_ROLL.share
    * fbm(x / size, y / size, cycles, RELIEF_ROLL.octaves, RELIEF_ROLL.seed)
}

/**
 * Works out the relief of every tile of a map.
 *
 * @param {(i: number) => boolean} upland - True for a tile of hills or mountains.
 * @param {(i: number) => boolean} follows - True for a tile that takes the ground's
 *   height round it, such as a road: it is not plain, so a road over a pass does not
 *   cut a trench down to the plain, but it does not raise the ground either.
 * @param {number} size - Map width and height, in tiles.
 * @returns {Float32Array} Height of each tile's relief above the plain, in tiles.
 */
export function reliefField(upland, follows, size) {
  const inward = distanceTo(
    (i) => !upland(i) && !follows(i),
    size,
    RELIEF_RISE_TILES,
    (i) => upland(i) || follows(i),
  )

  const within = Float32Array.from(inward, (distance) => Math.min(distance, RELIEF_RISE_TILES))
  const rounded = gaussianBlurWrapped(within, size, RELIEF_ROUNDING_TILES)

  return Float32Array.from(within, (distance, i) => {
    const x = i % size

    return reliefAt(Math.min(distance, rounded[i])) * reliefRoll(x, (i - x) / size, size)
  })
}
