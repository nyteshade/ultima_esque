// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { mulberry32 } from '../../shared/rng.mjs'
import { nearestWrappedDelta } from '../../shared/wrap.mjs'
import { planLakes } from './lakes.mjs'
import { FALL_AWAY, REACH_IN_RADII, layBlob } from './land-shape.mjs'
import {
  groundCount, groundCycles, layoutCycles, layoutLength,
} from './map-scale.mjs'
import {
  bendSpine, halfWidthAlong, measureSpine, pointAlong, spineLength,
} from './spines.mjs'

/**
 * @typedef {object} Continent
 * @property {import('./spines.mjs').Spine} spine - Its backbone, with its half-width
 *   along it: how far from the backbone the land runs, in tiles, before it falls to a
 *   ninth of its lift.
 * @property {number} lift - How strongly it raises the land.
 * @property {boolean} fallsToStart - True where its plain falls toward the first point of
 *   its backbone, false where toward the last.
 */

/**
 * @typedef {object} Lie
 * @property {Float32Array} along - How far up its continent's tilt each tile lies, from 0
 *   at the low end to 1 at the high end; 0 off the continents.
 * @property {Float32Array} across - How far each tile lies from its continent's
 *   backbone, in its half-widths there; 0 off the continents.
 */

/**
 * @typedef {object} LandPlan
 * @property {Continent[]} continents - The continents, largest first.
 * @property {import('./land-shape.mjs').LandSeed[]} islands - The islands and islets,
 *   round or long.
 * @property {import('./lakes.mjs').Lake[]} lakes - The lakes of the continents, which
 *   sink the land.
 */

/**
 * The continents, a feature of the layout that grows with the map: two large and one
 * smaller on any map. Each is drawn along a bent backbone, its length and the land's
 * half-width either side of it given in tiles of the reference map (`map-scale.mjs`),
 * each from the first figure to the second. On Meridian's 10.24 km a large continent's
 * backbone runs 3 to 4 km and its land about two kilometres either side, so it is 6 to
 * 8 km across and 3 to 4 km wide: the proportions of Corsica or Wales, with room for a
 * range, its passes, and rivers of several kilometres across the plain beyond it. The
 * smaller is 5 to 6 km across. A continent's half-width swells and narrows from point
 * to point, by a share from the first figure to the second, which gives it its bulges and
 * necks; and its backbone turns at each point by up to `bend` radians either way, so no
 * continent is an oval. Continents stand at least `gap` apart (reference tiles), sea
 * between them.
 */
const CONTINENTS = Object.freeze([
  { length: [200, 235], halfWidth: [70, 78] },
  { length: [200, 235], halfWidth: [70, 78] },
  { length: [205, 230], halfWidth: [50, 56] },
].map((size) => Object.freeze({
  ...size, swell: [0.55, 1.3], bend: 0.85, points: 8, lift: 1.25, gap: 24,
})))

/**
 * The islands, round or long, as many as the reference map holds (`map-scale.mjs`), how
 * big they are and how far apart they sit, in tiles of the reference map. Large and
 * small islands are the map's layout: a larger map holds as many, grown with it. Islets
 * are ground at its real size, 40 to 90 m across: a larger map holds more of them, each
 * as small, and they stand within `near` tiles (on any map) of a coast, on the shelf
 * where skerries and stacks stand, not alone in the open sea. The polar islands stand
 * on the pole, within `poleward` of a share of the map from its top and bottom rows
 * (which meet at the seam), so the ice caps keep land under them.
 */
const ISLANDS = Object.freeze([
  { count: 3, radius: [20, 30], lift: 1.05, gap: 14, layout: true, poleward: 0.03, near: 0 },
  { count: 4, radius: [26, 34], lift: 1.05, gap: 14, layout: true, poleward: 0, near: 0 },
  { count: 8, radius: [9, 15], lift: 1.0, gap: 10, layout: true, poleward: 0, near: 0 },
  { count: 40, radius: [4, 9], lift: 0.95, gap: 5, layout: false, poleward: 0, near: 60 },
])

/** Landmasses tried for at most this many times each before the map makes do with fewer. */
const TRIES_EACH = 600

/**
 * Tries at each continent in a layout before the layout makes do without it, and how
 * many layouts are tried before the map makes do with the one that held the most.
 */
const CONTINENT_TRIES = 2000
const LAYOUTS = 12

/**
 * Where continents may lie: their backbones keep this share of the map's height from the
 * pole (the top and bottom rows), so the polar caps are islands of their own and the
 * continents stand in the lands between the ice.
 */
const CONTINENTS_FROM_POLE = 0.12

/**
 * How round an island is: its short axis is this share of its long one, from the first
 * figure to the sum of both.
 */
const SQUASH = Object.freeze({ least: 0.55, spread: 0.4 })

/**
 * Where a tile counts as part of a continent for the lie of its land: where the
 * continent's own lift is at least this share of the most it reaches, about where its
 * shallows begin. The sea beyond has no lie.
 */
const LIE_FROM = 0.05

/**
 * The noise that breaks up the coasts: the long bends that make peninsulas, gulfs and
 * bays, a feature of the layout with five cycles across the map (on Meridian about 2 km
 * from one headland to the next, the finest of its six octaves about 60 m), and the
 * roughness of a shore at its real size, about 11 tiles from bump to bump. Each with its
 * weight against the landmasses' own shape, which reaches 1.25.
 */
const COAST_BENDS = Object.freeze({ weight: 0.42, cycles: 5, octaves: 6 })
const COAST_ROUGHNESS = Object.freeze({ weight: 0.12, cycles: 48, octaves: 3 })

/**
 * Chooses where the continents, islands and lakes go.
 *
 * Continents are laid first, each clear of the others by the sea between them, then the
 * islands, largest first, each clear of everything laid before it, so islands stand off
 * the coasts.
 *
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @returns {LandPlan} Where the land and its lakes lie.
 */
export function planLand(size, seed) {
  const rng = mulberry32(seed + 9000)
  const between = (/** @type {number[]} */ [low, high]) => low + (high - low) * rng()
  const share = (/** @type {{ least: number, spread: number }} */ range) =>
    range.least + range.spread * rng()
  const apart = (/** @type {{ x: number, y: number }} */ a,
    /** @type {{ x: number, y: number }} */ b) =>
    Math.hypot(nearestWrappedDelta(a.x, b.x, size), nearestWrappedDelta(a.y, b.y, size))
  /** Where a continent's backbone may run: between the polar caps. */
  const temperate = (/** @type {number} */ y) =>
    Math.abs(nearestWrappedDelta(y, 0, size)) >= CONTINENTS_FROM_POLE * size
  /** Points along a backbone every so often, to keep landmasses apart by. */
  const samples = (/** @type {import('./spines.mjs').Spine} */ spine,
    /** @type {number} */ every) => {
    const length = spineLength(spine)
    const count = Math.max(2, Math.ceil(length / layoutLength(every, size)))

    return Array.from({ length: count + 1 }, (_, at) => {
      const s = length * at / count

      return { ...pointAlong(spine, s), reach: halfWidthAlong(spine, s) }
    })
  }
  /** @type {Continent[]} */
  let continents = []
  /** @type {{ x: number, y: number, reach: number }[]} */
  let laid = []

  // The continents are laid out afresh until all of them fit, or the layout with the most
  // that did is kept.
  for (let layout = 0; layout < LAYOUTS && continents.length < CONTINENTS.length; layout++) {
    /** @type {Continent[]} */
    const these = []
    /** @type {{ x: number, y: number, reach: number }[]} */
    const theirs = []

    for (const kind of CONTINENTS) {
      for (let tries = 0; tries < CONTINENT_TRIES; tries++) {
        const base = layoutLength(between(kind.halfWidth), size)
        const spine = bendSpine(rng, {
          x: rng() * size,
          y: rng() * size,
          length: layoutLength(between(kind.length), size),
          turn: rng() * Math.PI * 2,
          bend: kind.bend,
          points: kind.points,
          halfWidth: () => base * between(kind.swell),
        })
        const own = samples(spine, kind.gap)
        const gap = layoutLength(kind.gap, size)
        const clear = own.every((point) => temperate(point.y)
          && theirs.every((other) => apart(point, other) > point.reach + other.reach + gap))

        if (clear) {
          these.push({ spine, lift: kind.lift, fallsToStart: rng() < 0.5 })
          theirs.push(...own)
          break
        }
      }
    }

    if (these.length > continents.length) {
      continents = these
      laid = theirs
    }
  }

  /** @type {import('./land-shape.mjs').LandSeed[]} */
  const islands = []

  for (const kind of ISLANDS) {
    const count = kind.layout ? kind.count : groundCount(kind.count, size)
    const grown = (/** @type {number} */ tiles) => (kind.layout ? layoutLength(tiles, size) : tiles)

    for (let made = 0, tries = 0; made < count && tries < count * TRIES_EACH; tries++) {
      const candidate = {
        x: rng() * size,
        y: kind.poleward > 0 ? (rng() * 2 - 1) * kind.poleward * size : rng() * size,
        radius: grown(between(kind.radius)),
        squash: share(SQUASH),
        turn: rng() * Math.PI,
        lift: kind.lift,
      }
      const gap = grown(kind.gap)
      // How far the candidate's edge stands from each landmass laid before it, in tiles.
      const edges = [
        ...laid.map((other) => apart(candidate, other) - candidate.radius - other.reach),
        ...islands.map((other) => apart(candidate, other) - candidate.radius - other.radius),
      ]
      const clear = edges.every((edge) => edge > gap)
      const offshore = kind.near === 0 || edges.some((edge) => edge <= kind.near)

      if (clear && offshore) {
        islands.push(candidate)
        made++
      }
    }
  }

  return { continents, islands, lakes: planLakes(continents, rng) }
}

/**
 * Builds the elevation field: continents along their backbones and islands, broken up by
 * tileable noise so coasts wander, peninsulas and gulfs form and small islets appear
 * offshore. With it, the lie of each continent's land: every continent's plain falls
 * gently from one end to the other, as Earth's lands tilt (the plain of the Po falls
 * from the Alps' end to the Adriatic, the Thames basin from the Cotswolds to the North
 * Sea), and rises either side of its backbone, the floor of its long valley, so the
 * rivers of its interior gather into one and run along it to the sea, not each straight
 * down to the nearest shore.
 *
 * Landmasses raise the land to the highest of their lifts; the lakes are sunk into it
 * once the ranges are known (`layLakes`).
 *
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @returns {{ elevation: Float32Array, lie: Lie, plan: LandPlan }} Elevation per tile, of
 *   which only the ranking matters; the lie of the continents' land; and the plan it was
 *   drawn from.
 */
export function buildElevation(size, seed) {
  const plan = planLand(size, seed)
  const shape = new Float32Array(size * size)
  const lie = new Float32Array(size * size)
  const across = new Float32Array(size * size)
  const elevation = new Float32Array(size * size)
  const bends = layoutCycles(COAST_BENDS.cycles)
  const roughness = groundCycles(COAST_ROUGHNESS.cycles, size)

  for (const { spine, lift, fallsToStart } of plan.continents) {
    const widest = Math.max(...spine.halfWidths)
    const length = spineLength(spine)
    const { value, along } = measureSpine(spine, size, widest * REACH_IN_RADII, (distance, s) =>
      lift * Math.exp(-FALL_AWAY * (distance / halfWidthAlong(spine, s)) ** 2))

    for (let i = 0; i < shape.length; i++) {
      if (value[i] >= LIE_FROM * lift && value[i] > shape[i]) {
        lie[i] = fallsToStart ? along[i] / length : 1 - along[i] / length
        // How far from the backbone, in half-widths, from the lift there.
        across[i] = Math.sqrt(Math.log(lift / value[i]) / FALL_AWAY)
      }

      shape[i] = Math.max(shape[i], value[i])
    }
  }

  for (const mass of plan.islands) {
    layBlob(shape, size, mass)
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

  return { elevation, lie: { along: lie, across }, plan }
}
