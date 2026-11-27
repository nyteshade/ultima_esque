// @ts-check

import { smoothstep } from '../../shared/noise.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import {
  APRON_METERS, DRY_FREEBOARD, MONUMENT_APRON_METERS, MONUMENT_SLOPE, MOST_CUT_OR_FILL,
  YARD_SLOPE,
} from '../sites/ground-rules.mjs'
import { inSiteFrame, outsideRect } from './sites.mjs'

/**
 * The least a lone landmark's ground stands above the sea, in meters: 0.8, as the
 * one-tile rule had it (0.08 tile).
 */
const MONUMENT_FREEBOARD = 0.8

/**
 * @typedef {object} Grade
 * @property {number} height - Height of the platform at the site's middle, in tiles.
 * @property {number} slope - How steep the platform is, as rise over run.
 * @property {number} cutOrFill - The most the ground was raised or lowered under the
 *   footprint, in meters.
 * @property {number} wet - How many vertices of ground under the sea the grading reached.
 */

/**
 * Grades the ground under and round one site.
 *
 * Under the footprint the ground becomes one plane: the plane that fits the natural
 * ground best, so as little as possible is cut or filled, tipped no more than the
 * steepest a yard drains on (`YARD_SLOPE`) or a monument's footing takes
 * (`MONUMENT_SLOPE`), and lifted if need be until its lowest corner is dry. A building
 * laid out on a level plan then meets the ground at every door. Beyond the footprint an
 * apron blends the platform's edge back into the natural ground by a smooth step over
 * `APRON_METERS`, so there is no kerb at the footprint's edge and none at the apron's.
 *
 * @param {Float32Array} heights - Vertex heights in tiles, changed in place.
 * @param {number} n - Vertex grid width and height.
 * @param {number} vpt - Vertices per tile edge.
 * @param {import('./sites.mjs').Site} site - The site.
 * @param {{ tileSizeMeters: number }} config - World config.
 * @param {number} seaLevel - Height of the sea, in tiles.
 * @returns {Grade} What the grading came to.
 */
export function gradeSite(heights, n, vpt, site, config, seaLevel) {
  const ts = config.tileSizeMeters
  const size = n / vpt
  const yard = site.ground === 'yard'
  const apron = (yard ? APRON_METERS : MONUMENT_APRON_METERS) / ts
  const mostSlope = yard ? YARD_SLOPE : MONUMENT_SLOPE
  const freeboard = (yard ? DRY_FREEBOARD : MONUMENT_FREEBOARD) / ts
  const { halfWidth, halfDepth } = site
  const reach = Math.ceil((Math.hypot(halfWidth, halfDepth) + apron) * vpt) + 1
  const vx0 = Math.round(site.x * vpt)
  const vy0 = Math.round(site.y * vpt)
  let count = 0
  let sum = 0
  let sumX = 0
  let sumZ = 0
  let sumXX = 0
  let sumZZ = 0
  let sumXH = 0
  let sumZH = 0

  /**
   * @param {(i: number, x: number, z: number) => void} visit - Called with each vertex
   *   near the site: its index and where it is in the site's own frame, in tiles.
   */
  const eachVertex = (visit) => {
    for (let oy = -reach; oy <= reach; oy++) {
      for (let ox = -reach; ox <= reach; ox++) {
        const own = inSiteFrame(site, size, (vx0 + ox) / vpt, (vy0 + oy) / vpt)

        visit(wrapIndex(vy0 + oy, n) * n + wrapIndex(vx0 + ox, n), own.x, own.z)
      }
    }
  }

  eachVertex((i, x, z) => {
    if (outsideRect(x, z, halfWidth, halfDepth) === 0) {
      count++
      sum += heights[i]
      sumX += x
      sumZ += z
      sumXX += x * x
      sumZZ += z * z
      sumXH += x * heights[i]
      sumZH += z * heights[i]
    }
  })

  // A footprint smaller than the grid's step holds no vertex: it stands on the ground
  // at its middle as it is.
  if (count === 0) {
    eachVertex((i, x, z) => {
      if (Math.hypot(x, z) * vpt < Math.SQRT1_2 + 1e-9) {
        count++
        sum += heights[i]
      }
    })
  }

  const meanX = sumX / count
  const meanZ = sumZ / count
  const mean = sum / count
  const spreadX = sumXX - count * meanX * meanX
  const spreadZ = sumZZ - count * meanZ * meanZ
  // The vertices under a footprint lie evenly about its middle, so the two slopes of the
  // best-fitting plane can be found one at a time.
  let slopeX = spreadX > 0 ? (sumXH - count * meanX * mean) / spreadX : 0
  let slopeZ = spreadZ > 0 ? (sumZH - count * meanZ * mean) / spreadZ : 0
  const steep = Math.hypot(slopeX, slopeZ)

  if (steep > mostSlope) {
    slopeX *= mostSlope / steep
    slopeZ *= mostSlope / steep
  }

  const lowestCorner = Math.abs(slopeX) * halfWidth + Math.abs(slopeZ) * halfDepth
  const height = Math.max(
    mean - slopeX * meanX - slopeZ * meanZ,
    seaLevel + freeboard + lowestCorner,
  )
  const platform = (/** @type {number} */ x, /** @type {number} */ z) =>
    height
    + slopeX * Math.min(halfWidth, Math.max(-halfWidth, x))
    + slopeZ * Math.min(halfDepth, Math.max(-halfDepth, z))
  let cutOrFill = 0
  let wet = 0

  eachVertex((i, x, z) => {
    const outside = outsideRect(x, z, halfWidth, halfDepth)
    const blend = 1 - smoothstep(0, apron, outside)

    if (blend <= 0) {
      return
    }

    const change = (platform(x, z) - heights[i]) * blend

    if (heights[i] < seaLevel) {
      wet++
    }

    if (outside === 0) {
      cutOrFill = Math.max(cutOrFill, Math.abs(change) * ts)
    }

    heights[i] += change
  })

  return { height, slope: Math.hypot(slopeX, slopeZ), cutOrFill, wet }
}

/**
 * Grades every site and refuses a settlement the levelling would do harm at: one whose
 * platform would stand so far above or below the natural ground that the apron would be
 * a cliff, or whose grading would reach ground under the sea or a river and so move a
 * shore. Worldgen chooses sites to pass; this is the check that it did.
 *
 * @param {Float32Array} heights - Vertex heights in tiles, changed in place.
 * @param {number} n - Vertex grid width and height.
 * @param {number} vpt - Vertices per tile edge.
 * @param {import('./sites.mjs').Site[]} sites - Every site.
 * @param {{ tileSizeMeters: number }} config - World config.
 * @param {number} seaLevel - Height of the sea, in tiles.
 * @returns {Grade[]} The grade of each site, in the sites' order.
 * @throws {Error} Naming every settlement that failed and by how much.
 */
export function gradeSites(heights, n, vpt, sites, config, seaLevel) {
  const problems = []
  const grades = sites.map((site) => {
    const grade = gradeSite(heights, n, vpt, site, config, seaLevel)

    if (site.ground === 'yard' && grade.cutOrFill > MOST_CUT_OR_FILL) {
      problems.push(
        `${site.name}: levelling moves the ground ${grade.cutOrFill.toFixed(2)} m, more than `
        + `the ${MOST_CUT_OR_FILL.toFixed(2)} m its apron can take without becoming a cliff`,
      )
    }

    if (site.ground === 'yard' && grade.wet > 0) {
      problems.push(
        `${site.name}: levelling reaches ${grade.wet} vertices of ground under water, `
        + 'which would move a shore or a river bank',
      )
    }

    return grade
  })

  if (problems.length > 0) {
    throw new Error(
      `Sites the ground cannot be levelled for (choose them again in tools/worldgen):\n${
        problems.join('\n')}`,
    )
  }

  return grades
}
