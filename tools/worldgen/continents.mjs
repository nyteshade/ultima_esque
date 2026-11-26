// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { mulberry32 } from '../../shared/rng.mjs'
import { nearestWrappedDelta } from '../../shared/wrap.mjs'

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
 * What the map is made of: how many of each landmass there are for every 256×256 tiles of
 * map, how big they are and how far apart they sit.
 */
const LANDMASSES = Object.freeze([
  { per256: 0.5, radius: [58, 72], lift: 1.25, gap: 14 },
  { per256: 1.75, radius: [34, 42], lift: 1.1, gap: 16 },
  { per256: 3, radius: [17, 24], lift: 1.0, gap: 12 },
  { per256: 14, radius: [4, 9], lift: 0.95, gap: 5 },
])

/**
 * Chooses where the continents, islands and inland seas go.
 *
 * Landmasses are placed largest first. Each one must sit clear of the ones already
 * placed, so continents are separated by sea and islands stand off the coasts.
 *
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @returns {LandSeed[]} Landmasses, followed by inland seas with negative lift.
 */
export function placeLandSeeds(size, seed) {
  const rng = mulberry32(seed + 9000)
  const between = (/** @type {number[]} */ [low, high]) => low + (high - low) * rng()
  /**
   * @param {{ x: number, y: number }} a - One point, in tiles.
   * @param {{ x: number, y: number }} b - Another point, in tiles.
   * @returns {number} Wrapped distance between them, in tiles.
   */
  const apart = (a, b) =>
    Math.hypot(nearestWrappedDelta(a.x, b.x, size), nearestWrappedDelta(a.y, b.y, size))
  /** @type {LandSeed[]} */
  const land = []

  for (const kind of LANDMASSES) {
    const count = Math.max(1, Math.round(kind.per256 * (size / 256) ** 2))

    for (let made = 0, tries = 0; made < count && tries < 6000; tries++) {
      const candidate = {
        x: rng() * size,
        y: rng() * size,
        radius: between(kind.radius),
        squash: 0.55 + 0.4 * rng(),
        turn: rng() * Math.PI,
        lift: kind.lift,
      }

      const clear = land.every((other) =>
        apart(candidate, other) > candidate.radius + other.radius + kind.gap)

      if (clear) {
        land.push(candidate)
        made++
      }
    }
  }

  const seas = land.filter((mass) => mass.radius > 30).flatMap((continent) =>
    Array.from({ length: continent.radius > 55 ? 3 : 1 }, () => {
      const turn = rng() * Math.PI * 2
      const reach = continent.radius * (0.15 + 0.4 * rng())

      return {
        x: continent.x + Math.cos(turn) * reach,
        y: continent.y + Math.sin(turn) * reach,
        radius: continent.radius * (0.14 + 0.1 * rng()),
        squash: 0.5 + 0.4 * rng(),
        turn: rng() * Math.PI,
        lift: -1.3,
      }
    }))

  return [...land, ...seas]
}

/**
 * Builds the elevation field: continents and islands, broken up by tileable noise so
 * coasts wander, peninsulas form and small islets appear offshore.
 *
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @returns {Float32Array} Elevation per tile. Only the ranking of values matters.
 */
export function buildElevation(size, seed) {
  const seeds = placeLandSeeds(size, seed)
  const elevation = new Float32Array(size * size)

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const u = x / size
      const v = y / size
      let shape = 0

      for (const mass of seeds) {
        const dx = nearestWrappedDelta(x, mass.x, size)
        const dy = nearestWrappedDelta(y, mass.y, size)
        const along = (dx * Math.cos(mass.turn) + dy * Math.sin(mass.turn)) / mass.radius
        const across = (dy * Math.cos(mass.turn) - dx * Math.sin(mass.turn))
          / (mass.radius * mass.squash)
        const falloff = Math.exp(-2.2 * (along * along + across * across))

        shape = mass.lift > 0
          ? Math.max(shape, mass.lift * falloff)
          : shape + mass.lift * falloff
      }

      elevation[y * size + x] = shape
        + 0.42 * fbm(u, v, 5 * size / 256, 5, seed)
        + 0.12 * fbm(u, v, 24 * size / 256, 3, seed + 77)
    }
  }

  return elevation
}
