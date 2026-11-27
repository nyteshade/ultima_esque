// @ts-check

import { mulberry32 } from '../../shared/rng.mjs'
import { layoutLength } from './map-scale.mjs'
import {
  halfWidthAlong, headingAlong, pointAlong, spineLength, withAlong,
} from './spines.mjs'

// The mountain ranges: where the high country of each landmass runs, and where its
// passes cross it. A range is drawn along a crest line, set off to one side of its
// continent's backbone as the great ranges of Earth stand toward one coast (the Andes,
// the Scandinavian mountains, the Southern Alps), and on a larger continent a second,
// shorter range stands toward the other coast, with the long valley of the continent
// between them (as California's Central Valley lies between the Sierra Nevada and the
// Coast Ranges), so the rivers of the interior gather and run along it. The tile map
// says only where the upland is; how high it rises comes from how far into the upland a
// place lies (`tools/relief/relief.mjs`), so a pass is made by pinching a range to a
// narrow neck (`passes.mjs`). A large island has hills along its length, too short to
// need a pass: one walks round their end.

/**
 * @typedef {object} Range
 * @property {import('./spines.mjs').Spine} spine - Its crest line, with the half-width
 *   of its upland along it before any pass pinches it, in tiles.
 * @property {import('./passes.mjs').Pass[]} passes - Where it may be crossed (`passes.mjs`);
 *   none until they are placed, and never any on an island's hills.
 * @property {boolean} crossed - True for a continent's range, which has passes; false
 *   for an island's hills, which are walked round.
 * @property {number} continent - Which continent it stands on (`continents.mjs`); -1 for
 *   an island's hills.
 * @property {number} side - Which side of its continent's backbone it stands, 1 or -1;
 *   0 for an island's hills. A continent's first range is its main range.
 */

/**
 * The ranges of a continent, in shares of the continent or tiles of the reference map
 * (`map-scale.mjs`), each from the first figure to the second: where along the
 * continent's backbone a range begins and ends; how far to one side of the backbone its
 * crest runs, as a share of the continent's half-width there; the half-width of its
 * upland (the main range's on Meridian 400 to 520 m, so it is about a kilometre across,
 * like the Malvern Hills' or the Brecon Beacons' ridges); how far its crest wanders from
 * point to point, as a share of that half-width; how much its half-width swells and
 * narrows from point to point, as a share of its own; and how many points its crest
 * line has. The second range stands on the other side of the backbone, on a continent
 * whose half-width is at least `wider` tiles of the reference map, and is shorter and
 * narrower: its ends and half-width are given as shares of the main range's. (The
 * continent's half-width is taken as the mean of its backbone's.)
 */
const MAIN_RANGE = Object.freeze({
  from: [0.04, 0.16],
  to: [0.84, 0.96],
  aside: [0.3, 0.42],
  halfWidth: [20, 26],
  wander: 0.25,
  swell: [0.85, 1.15],
  points: 10,
})
const SECOND_RANGE = Object.freeze({
  wider: 70,
  from: [0.2, 0.35],
  to: [0.7, 0.85],
  aside: [0.3, 0.42],
  halfWidth: 0.8,
})

/**
 * The hills of an island at least `least` tiles of the reference map in radius: along
 * its long axis, as long as this share of its radius, their half-width this share of its
 * short half-axis.
 */
const ISLAND_HILLS = Object.freeze({ least: 18, length: 1.1, halfWidth: 0.45, points: 5 })

/**
 * The noise that bends the foot of a range into spurs and coves, ground at its real
 * size, about 300 m from one spur to the next: its weight in shares of the range's
 * half-width, its cycles across the reference map and its octaves. It is laid in full
 * where the range is its full width and less in a pass's neck, so the noise neither
 * closes a pass nor breaks its neck in two.
 */
export const FOOT_NOISE = Object.freeze({ weight: 0.32, cycles: 17, octaves: 4 })

/**
 * @param {() => number} rng - Random numbers in `[0, 1)`.
 * @param {number[]} range - The least and most.
 * @returns {number} A number between them.
 */
function between(rng, [low, high]) {
  return low + (high - low) * rng()
}

/**
 * Lays a crest line beside a backbone: from one point along it to another, a share of
 * its half-width to one side, wandering a little.
 *
 * @param {() => number} rng - Random numbers in `[0, 1)`.
 * @param {import('./spines.mjs').Spine} backbone - The continent's backbone.
 * @param {object} lay
 * @param {number} lay.from - Where along the backbone the range begins, in tiles.
 * @param {number} lay.to - Where it ends, in tiles.
 * @param {number} lay.aside - How far to the side its crest runs, as a share of the
 *   backbone's half-width; negative to the other side.
 * @param {number} lay.halfWidth - The range's half-width, in tiles.
 * @returns {import('./spines.mjs').Spine} The range's crest line.
 */
function crestBeside(rng, backbone, { from, to, aside, halfWidth }) {
  const points = Array.from({ length: MAIN_RANGE.points }, (_, at) => {
    const s = from + (to - from) * at / (MAIN_RANGE.points - 1)
    const point = pointAlong(backbone, s)
    const heading = headingAlong(backbone, s)
    const off = aside * halfWidthAlong(backbone, s)
      + (rng() * 2 - 1) * MAIN_RANGE.wander * halfWidth

    return { x: point.x - heading.y * off, y: point.y + heading.x * off }
  })

  return withAlong(points, points.map(() => halfWidth * between(rng, MAIN_RANGE.swell)))
}

/**
 * Chooses the mountain ranges of a map: a main range along each continent, set off
 * toward one coast, and on a larger continent a second toward the other; and the hills
 * along each large island. Their passes are placed once the land is known
 * (`passes.mjs`).
 *
 * @param {import('./continents.mjs').LandPlan} plan - Where the land lies.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @returns {Range[]} The ranges.
 */
export function placeRanges(plan, size, seed) {
  const rng = mulberry32(seed + 9400)
  /**
   * @type {{ spine: import('./spines.mjs').Spine, continent: number, side: number }[]}
   *   The continents' ranges' crest lines, each with its continent and side.
   */
  const crests = []
  /** @type {Range[]} */
  const ranges = []

  for (const [continent, { spine: backbone }] of plan.continents.entries()) {
    const length = spineLength(backbone)
    const halfWidth = layoutLength(between(rng, MAIN_RANGE.halfWidth), size)
    const from = between(rng, MAIN_RANGE.from) * length
    const to = between(rng, MAIN_RANGE.to) * length
    const side = rng() < 0.5 ? -1 : 1
    const main = crestBeside(rng, backbone,
      { from, to, aside: side * between(rng, MAIN_RANGE.aside), halfWidth })

    crests.push({ spine: main, continent, side })

    if (backbone.halfWidths.reduce((sum, half) => sum + half, 0) / backbone.halfWidths.length
      >= layoutLength(SECOND_RANGE.wider, size)) {
      const second = crestBeside(rng, backbone, {
        from: from + (to - from) * between(rng, SECOND_RANGE.from),
        to: from + (to - from) * between(rng, SECOND_RANGE.to),
        aside: -side * between(rng, SECOND_RANGE.aside),
        halfWidth: halfWidth * SECOND_RANGE.halfWidth,
      })

      crests.push({ spine: second, continent, side: -side })
    }
  }

  for (const crest of crests) {
    ranges.push({ ...crest, passes: [], crossed: true })
  }

  for (const island of plan.islands) {
    if (island.radius >= layoutLength(ISLAND_HILLS.least, size)) {
      const half = island.radius * ISLAND_HILLS.length / 2
      const points = Array.from({ length: ISLAND_HILLS.points }, (_, at) => {
        const along = -half + 2 * half * at / (ISLAND_HILLS.points - 1)

        return {
          x: island.x + Math.cos(island.turn) * along,
          y: island.y + Math.sin(island.turn) * along,
        }
      })

      ranges.push({
        spine: withAlong(points,
          points.map(() => island.radius * island.squash * ISLAND_HILLS.halfWidth)),
        passes: [],
        crossed: false,
        continent: -1,
        side: 0,
      })
    }
  }

  return ranges
}

/**
 * How far a range's hills may reach from its crest, at a point along it, in tiles: its
 * half-width, and its foot's noise beyond that.
 *
 * @param {import('./spines.mjs').Spine} spine - Its crest line.
 * @param {number} s - How far along it, in tiles.
 * @returns {number} The reach, in tiles.
 */
export function rangeReach(spine, s) {
  return halfWidthAlong(spine, s) * (1 + FOOT_NOISE.weight)
}
