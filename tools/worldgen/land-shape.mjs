// @ts-check

import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'

// The shape of a round or long landmass, or of a lake: how its lift falls away from its
// middle, and how it is laid over the shape of the land. The continents (`continents.mjs`)
// fall away from their backbones by the same rule.

/**
 * @typedef {object} LandSeed
 * @property {number} x - Center x, in tiles.
 * @property {number} y - Center y, in tiles.
 * @property {number} radius - Size along its long axis, in tiles.
 * @property {number} squash - Short axis as a share of the long axis.
 * @property {number} turn - Direction of the long axis, in radians.
 * @property {number} lift - How strongly it raises (or, if negative, sinks) the land.
 */

/**
 * How fast land falls away from its backbone or middle: its lift times e to the minus
 * this times the square of the distance, in half-widths. At one half-width it stands at
 * a ninth.
 */
export const FALL_AWAY = 2.2

/**
 * Past this many half-widths a landmass's lift is under a millionth of itself and is left
 * out, so each landmass is drawn over its own neighbourhood and not over the whole map.
 */
export const REACH_IN_RADII = 2.5

/**
 * Lays one round or long landmass, or a lake, over the shape of the land, over the
 * square that holds its reach.
 *
 * @param {Float32Array} shape - The shape so far, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {LandSeed} mass - The landmass or lake.
 */
export function layBlob(shape, size, mass) {
  const reach = Math.min(Math.floor(size / 2), Math.ceil(mass.radius * REACH_IN_RADII))
  const cos = Math.cos(mass.turn)
  const sin = Math.sin(mass.turn)
  const cx = Math.round(mass.x)
  const cy = Math.round(mass.y)

  for (let oy = -reach; oy < reach; oy++) {
    for (let ox = -reach; ox < reach; ox++) {
      const x = wrapIndex(cx + ox, size)
      const y = wrapIndex(cy + oy, size)
      const dx = nearestWrappedDelta(x, mass.x, size)
      const dy = nearestWrappedDelta(y, mass.y, size)
      const along = (dx * cos + dy * sin) / mass.radius
      const across = (dy * cos - dx * sin) / (mass.radius * mass.squash)
      const falloff = Math.exp(-FALL_AWAY * (along * along + across * across))
      const i = y * size + x

      shape[i] = mass.lift > 0
        ? Math.max(shape[i], mass.lift * falloff)
        : shape[i] + mass.lift * falloff
    }
  }
}
