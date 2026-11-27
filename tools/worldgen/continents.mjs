// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { mulberry32 } from '../../shared/rng.mjs'
import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import {
  groundCount, groundCycles, layoutCycles, layoutLength,
} from './map-scale.mjs'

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
 * What the map is made of: how many of each landmass the reference map holds
 * (`map-scale.mjs`), how big they are and how far apart they sit, in tiles of the
 * reference map. Continents, large islands and islands are the map's layout: a larger
 * map holds as many, grown with it. Islets are ground at its real size, 40 to 90 m
 * across: a larger map holds more of them, each as small.
 */
const LANDMASSES = Object.freeze([
  { count: 2, radius: [58, 72], lift: 1.25, gap: 14, layout: true },
  { count: 7, radius: [34, 42], lift: 1.1, gap: 16, layout: true },
  { count: 12, radius: [17, 24], lift: 1.0, gap: 12, layout: true },
  { count: 56, radius: [4, 9], lift: 0.95, gap: 5, layout: false },
])

/** Landmasses tried for at most this many times each before the map makes do with fewer. */
const TRIES_EACH = 300

/**
 * How round a landmass is: its short axis is this share of its long one, from the first
 * figure to the sum of both.
 */
const SQUASH = Object.freeze({ least: 0.55, spread: 0.4 })

/**
 * A landmass wider than this, in tiles of the reference map, holds an inland sea or a
 * lake; one wider than the second holds three.
 */
const HOLDS_A_SEA = 30
const HOLDS_THREE_SEAS = 55

/**
 * Where an inland sea lies in its landmass and how big it is: out from the middle by a
 * share of the landmass's radius, and of a share of its radius, each from the first
 * figure to the sum of both; how round it is, likewise; and how deep it sinks the land.
 */
const INLAND_SEA = Object.freeze({
  reach: { least: 0.15, spread: 0.4 },
  radius: { least: 0.14, spread: 0.1 },
  squash: { least: 0.5, spread: 0.4 },
  lift: -1.3,
})

/**
 * How fast a landmass falls away from its middle: its lift times e to the minus this
 * times the square of the distance, in radii. At one radius it stands at a ninth.
 */
const FALL_AWAY = 2.2

/**
 * Past this many radii a landmass's lift is under a millionth of itself and is left out,
 * so each landmass is drawn over its own neighbourhood and not over the whole map.
 */
const REACH_IN_RADII = 2.5

/**
 * The noise that breaks up the coasts: the long bends that make peninsulas and bays, a
 * feature of the layout with ten cycles across the map, and the roughness of a shore at
 * its real size, about 11 tiles from bump to bump. Each with its weight against the
 * landmasses' own shape, which reaches 1.25.
 */
const COAST_BENDS = Object.freeze({ weight: 0.42, cycles: 10, octaves: 5 })
const COAST_ROUGHNESS = Object.freeze({ weight: 0.12, cycles: 48, octaves: 3 })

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
  const share = (/** @type {{ least: number, spread: number }} */ range) =>
    range.least + range.spread * rng()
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
    const count = kind.layout ? kind.count : groundCount(kind.count, size)
    const grown = (/** @type {number} */ tiles) => (kind.layout ? layoutLength(tiles, size) : tiles)

    for (let made = 0, tries = 0; made < count && tries < count * TRIES_EACH; tries++) {
      const candidate = {
        x: rng() * size,
        y: rng() * size,
        radius: grown(between(kind.radius)),
        squash: share(SQUASH),
        turn: rng() * Math.PI,
        lift: kind.lift,
      }

      const clear = land.every((other) =>
        apart(candidate, other) > candidate.radius + other.radius + grown(kind.gap))

      if (clear) {
        land.push(candidate)
        made++
      }
    }
  }

  const seas = land.filter((mass) => mass.radius > layoutLength(HOLDS_A_SEA, size))
    .flatMap((continent) => Array.from({
      length: continent.radius > layoutLength(HOLDS_THREE_SEAS, size) ? 3 : 1,
    }, () => {
      const turn = rng() * Math.PI * 2
      const reach = continent.radius * share(INLAND_SEA.reach)

      return {
        x: continent.x + Math.cos(turn) * reach,
        y: continent.y + Math.sin(turn) * reach,
        radius: continent.radius * share(INLAND_SEA.radius),
        squash: share(INLAND_SEA.squash),
        turn: rng() * Math.PI,
        lift: INLAND_SEA.lift,
      }
    }))

  return [...land, ...seas]
}

/**
 * Builds the elevation field: continents and islands, broken up by tileable noise so
 * coasts wander, peninsulas form and small islets appear offshore.
 *
 * Each landmass is drawn over the square that holds its reach, not over the whole map,
 * so the work grows with the map and not with the map times its landmasses. Landmasses
 * raise the land to the highest of their lifts; inland seas, which come after them, sink
 * it.
 *
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @returns {Float32Array} Elevation per tile. Only the ranking of values matters.
 */
export function buildElevation(size, seed) {
  const seeds = placeLandSeeds(size, seed)
  const shape = new Float32Array(size * size)
  const elevation = new Float32Array(size * size)
  const bends = layoutCycles(COAST_BENDS.cycles)
  const roughness = groundCycles(COAST_ROUGHNESS.cycles, size)

  for (const mass of seeds) {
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

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const u = x / size
      const v = y / size

      elevation[y * size + x] = shape[y * size + x]
        + COAST_BENDS.weight * fbm(u, v, bends, COAST_BENDS.octaves, seed)
        + COAST_ROUGHNESS.weight * fbm(u, v, roughness, COAST_ROUGHNESS.octaves, seed + 77)
    }
  }

  return elevation
}
