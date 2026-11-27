// @ts-check

import { layBlob } from './land-shape.mjs'
import { halfWidthAlong, headingAlong, pointAlong, spineLength } from './spines.mjs'

// The lakes of the continents: drawn with the land's plan, and sunk into the land on the
// floor of each continent's long valley, away from its main range, once the ranges are
// known.

/**
 * @typedef {object} Lake
 * @property {number} continent - Which continent it lies in.
 * @property {number} along - Where along the continent's backbone, a share of its length.
 * @property {number} aside - How far from the backbone, a share of its half-width there.
 * @property {number} radius - Its size along its long axis, a share of that half-width.
 * @property {number} squash - Its short axis as a share of its long axis.
 * @property {number} turn - Direction of its long axis, in radians.
 */

/**
 * The lakes of a continent: how many it holds, from the first figure to the second;
 * where along its backbone (a share of its length, kept off the ends) and how far from
 * it, away from the main range, as a share of its half-width there: on the floor of its
 * long valley, where Earth's lowland lakes lie, not up among the hills; how big, as a
 * share of its half-width (on Meridian 200 to 350 m across); how round; and how deep it
 * sinks the land.
 */
const INLAND_SEA = Object.freeze({
  count: [1, 2],
  along: { least: 0.15, spread: 0.7 },
  aside: { least: 0, spread: 0.15 },
  radius: { least: 0.12, spread: 0.1 },
  squash: { least: 0.5, spread: 0.4 },
  lift: -1.3,
})

/**
 * Draws the lakes of the continents: as many for each as `INLAND_SEA` gives, where along
 * its backbone, how far from it and how big. Which side of the backbone a lake lies is
 * known only once the ranges are (`layLakes`).
 *
 * @param {import('./continents.mjs').Continent[]} continents - The continents.
 * @param {() => number} rng - Random numbers in `[0, 1)`: the land plan's own, so the
 *   draws come in the order they always have.
 * @returns {Lake[]} The lakes.
 */
export function planLakes(continents, rng) {
  const between = (/** @type {number[]} */ [low, high]) => low + (high - low) * rng()
  const share = (/** @type {{ least: number, spread: number }} */ range) =>
    range.least + range.spread * rng()

  /** @type {Lake[]} */
  const lakes = continents.flatMap((_, continent) => Array.from({
    length: Math.round(between(INLAND_SEA.count)),
  }, () => {
    const along = share(INLAND_SEA.along)
    const aside = share(INLAND_SEA.aside)

    // A side was drawn here once; the lake now lies away from the continent's main range
    // (`layLakes`), but the draw is kept so that every draw after it, and the land they
    // lay out, is as it was.
    rng()

    return {
      continent,
      along,
      aside,
      radius: share(INLAND_SEA.radius),
      squash: share(INLAND_SEA.squash),
      turn: rng() * Math.PI,
    }
  }))

  return lakes
}

/**
 * Sinks the land under the continents' lakes: each on the floor of its continent's long
 * valley, away from its main range. Lakes come after the land is raised, so they sink
 * whatever lies under them.
 *
 * @param {Float32Array} elevation - The elevation, changed in place.
 * @param {import('./continents.mjs').LandPlan} plan - Where the land and its lakes lie.
 * @param {number} size - Map width and height, in tiles.
 * @param {number[]} rangeSides - Which side of its backbone each continent's main range
 *   stands, 1 or -1 (`ranges.mjs`).
 */
export function layLakes(elevation, plan, size, rangeSides) {
  for (const lake of plan.lakes) {
    const { spine } = plan.continents[lake.continent]
    const s = spineLength(spine) * lake.along
    const middle = pointAlong(spine, s)
    const heading = headingAlong(spine, s)
    const halfWidth = halfWidthAlong(spine, s)
    const aside = -rangeSides[lake.continent] * lake.aside * halfWidth

    layBlob(elevation, size, {
      x: middle.x - heading.y * aside,
      y: middle.y + heading.x * aside,
      radius: lake.radius * halfWidth,
      squash: lake.squash,
      turn: lake.turn,
      lift: INLAND_SEA.lift,
    })
  }
}
