// @ts-check

import { bilinearWrapped } from '../../shared/grid.mjs'
import { smoothstep } from '../../shared/noise.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { toMap } from '../sites/facing.mjs'
import { GATE_ROAD_HALF_WIDTH, YARD_SKIRT } from '../sites/ground-rules.mjs'
import { inSiteFrame, outsideRect } from './sites.mjs'
import { BLOCKED_THRESHOLD } from './walk.mjs'

/** The terrain a settlement's ground is made of, and the one its way out is. */
const YARD = 'yard'
const ROAD = 'road'

/**
 * Half the least thickness a wall has in the walk grid, as a share of the grid's step:
 * 0.6. Collision reads the grid between its vertices, so a band narrower than one step
 * (half of it each side of the wall's line) can fall between two rows of vertices and
 * stop nobody; the tenth over is so that it never falls exactly on the threshold.
 */
const WALK_WALL_HALF_STEPS = 0.6

/**
 * The least width a gateway has in the walk grid, in steps of the grid: two, for the
 * same reason. Where the model's own gateway is narrower (a gatehouse's is 2 to 3 m and
 * the grid's step is 2.5 m), the native renderer's collision with the model itself
 * narrows it to the true width; the browser, which has the grid only, lets the avatar
 * through the gate and not through the wall.
 */
const WALK_GATE_STEPS = 2

/** Spacing of the points a wall and a gateway are checked at, in meters. */
const CHECK_EVERY = 0.25

/**
 * How far outside and inside the wall the way through a gate is checked, in meters: to
 * the end of the trodden way out and as far in.
 */
const CHECK_THROUGH = 8

/**
 * @typedef {object} Gate
 * @property {number} x - Middle of the gateway's threshold across the map, in tiles.
 * @property {number} y - The same down the map.
 * @property {number} widthTiles - Clear width of the gateway, in tiles.
 */

/**
 * Says where a walled site's gate is on the map.
 *
 * @param {import('./sites.mjs').Site} site - A site.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} ts - Side of a tile, in meters.
 * @returns {Gate | null} The gate, on the wall's outer face; `null` for a site with none.
 */
export function gateOf(site, size, ts) {
  const { plan, gate } = site.footprint

  if (!plan || !gate) {
    return null
  }

  const off = toMap(site.turn, gate.at / ts, plan.depth / 2 / ts)
  const wrap = (/** @type {number} */ value) => ((value % size) + size) % size

  return { x: wrap(site.x + off.x), y: wrap(site.y + off.y), widthTiles: gate.width / ts }
}

/**
 * Calls back with every vertex within reach of a site.
 *
 * @param {import('./sites.mjs').Site} site - The site.
 * @param {number} n - Vertex grid width and height.
 * @param {number} vpt - Vertices per tile edge.
 * @param {number} beyond - How far past the footprint to go, in tiles.
 * @param {(i: number, x: number, z: number) => void} visit - Given the vertex's index and
 *   where it is in the site's own frame, in tiles.
 */
function eachVertexNear(site, n, vpt, beyond, visit) {
  const reach = Math.ceil((Math.hypot(site.halfWidth, site.halfDepth) + beyond) * vpt) + 1
  const vx0 = Math.round(site.x * vpt)
  const vy0 = Math.round(site.y * vpt)

  for (let oy = -reach; oy <= reach; oy++) {
    for (let ox = -reach; ox <= reach; ox++) {
      const own = inSiteFrame(site, n / vpt, (vx0 + ox) / vpt, (vy0 + oy) / vpt)

      visit(wrapIndex(vy0 + oy, n) * n + wrapIndex(vx0 + ox, n), own.x, own.z)
    }
  }
}

/**
 * How far the trodden way from a gate runs out, in tiles from the site's middle: to the
 * middle of the first tile wholly outside the footprint, which is where worldgen begins
 * the road.
 *
 * @param {import('./sites.mjs').Site} site - A walled site.
 * @returns {number} The distance, in tiles.
 */
const roadBegins = (site) => Math.ceil(site.halfDepth + 0.5)

/**
 * Makes the ground of every settlement what a settlement has: packed earth from wall to
 * wall and a trodden way from its gate out to where its road begins. Grass, fields and
 * forest start outside the wall, with a strip of earth along its foot.
 *
 * @param {(Float32Array | null)[]} vertexWeights - Weight per terrain per vertex, changed
 *   in place. They still sum to 1 at every vertex.
 * @param {string[]} terrainIds - Catalog terrain IDs, in the weights' order.
 * @param {import('./sites.mjs').Site[]} sites - Every site.
 * @param {{ verticesPerTile: number, tileSizeMeters: number }} config - World config.
 * @param {number} n - Vertex grid width and height.
 * @throws {Error} When the catalog has no `yard` or `road` terrain.
 */
export function paveSettlements(vertexWeights, terrainIds, sites, config, n) {
  const vpt = config.verticesPerTile
  const ts = config.tileSizeMeters
  const step = 1 / vpt
  const yard = terrainIds.indexOf(YARD)
  const road = terrainIds.indexOf(ROAD)

  if (yard < 0 || road < 0) {
    throw new Error(`The terrain catalog needs both "${YARD}" and "${ROAD}" to pave a settlement`)
  }

  /**
   * @param {number} terrain - The terrain to lay.
   * @param {number} i - Vertex index.
   * @param {number} share - How much of the vertex it takes, 0–1. The rest keep their
   *   proportions.
   */
  const lay = (terrain, i, share) => {
    const field = (vertexWeights[terrain] ??= new Float32Array(n * n))
    const now = field[i]

    if (share <= now) {
      return
    }

    const others = 1 - now
    const left = 1 - share

    for (let t = 0; t < vertexWeights.length; t++) {
      const weights = vertexWeights[t]

      if (weights && t !== terrain) {
        weights[i] = others > 0 ? weights[i] * left / others : 0
      }
    }

    field[i] = share
  }

  for (const site of sites) {
    const { plan, gate } = site.footprint

    if (site.ground !== 'yard' || !plan) {
      continue
    }

    const halfWidth = (plan.width / 2 + YARD_SKIRT) / ts
    const halfDepth = (plan.depth / 2 + YARD_SKIRT) / ts
    const wayHalf = GATE_ROAD_HALF_WIDTH / ts
    const wayEnd = roadBegins(site)

    eachVertexNear(site, n, vpt, 2, (i, x, z) => {
      lay(yard, i, 1 - smoothstep(0, step, outsideRect(x, z, halfWidth, halfDepth)))

      if (gate && z >= halfDepth && z <= wayEnd + step) {
        const aside = Math.max(0, Math.abs(x - gate.at / ts) - wayHalf)

        lay(road, i, (1 - smoothstep(0, step, aside)) * (1 - smoothstep(wayEnd, wayEnd + step, z)))
      }
    })
  }
}

/**
 * Builds every settlement's wall into the walk grid, with its gateway left open, so the
 * avatar walks in through the gate and nowhere else. The wall is drawn as a band about
 * its own line whose blocked value falls off with distance, so the boundary an avatar
 * slides along is the wall's face and not a staircase of vertices.
 *
 * @param {Uint8Array} blocked - Blocked value per vertex, changed in place.
 * @param {import('./sites.mjs').Site[]} sites - Every site.
 * @param {{ verticesPerTile: number, tileSizeMeters: number }} config - World config.
 * @param {number} n - Vertex grid width and height.
 * @throws {Error} When a wall can be walked through or a gateway cannot, naming the site.
 */
export function wallSettlements(blocked, sites, config, n) {
  const vpt = config.verticesPerTile
  const ts = config.tileSizeMeters
  const stepMeters = ts / vpt
  const problems = []

  for (const site of sites) {
    const { plan, wall, gate } = site.footprint

    if (site.ground !== 'yard' || !plan || !wall || !gate) {
      continue
    }

    const half = Math.max(wall.thickness / 2, WALK_WALL_HALF_STEPS * stepMeters)
    const opening = Math.max(gate.width, WALK_GATE_STEPS * stepMeters)
    // The wall's own line, down the middle of its thickness.
    const lineX = plan.width / 2 - wall.thickness / 2
    const lineZ = plan.depth / 2 - wall.thickness / 2
    // The band reaches `half` past the end of a stretch, so each stretch beside the
    // gate ends that far short of the opening.
    const jamb = opening / 2 + half
    /** The wall's stretches in the site's frame, in meters: x0, z0, x1, z1. */
    const stretches = [
      [-lineX, -lineZ, lineX, -lineZ],
      [-lineX, -lineZ, -lineX, lineZ],
      [lineX, -lineZ, lineX, lineZ],
      [-lineX, lineZ, gate.at - jamb, lineZ],
      [gate.at + jamb, lineZ, lineX, lineZ],
    ]
    const toWall = (/** @type {number} */ x, /** @type {number} */ z) => {
      let nearest = Infinity

      for (const [x0, z0, x1, z1] of stretches) {
        const along = Math.min(1, Math.max(0,
          ((x - x0) * (x1 - x0) + (z - z0) * (z1 - z0))
          / Math.max(1e-9, (x1 - x0) ** 2 + (z1 - z0) ** 2)))

        nearest = Math.min(
          nearest,
          Math.hypot(x - x0 - along * (x1 - x0), z - z0 - along * (z1 - z0)),
        )
      }

      return nearest
    }

    eachVertexNear(site, n, vpt, 1, (i, x, z) => {
      const value = 0.5 + (half - toWall(x * ts, z * ts)) / stepMeters

      blocked[i] = Math.max(blocked[i], Math.round(Math.min(1, Math.max(0, value)) * 255))
    })

    const closedAt = (/** @type {number} */ x, /** @type {number} */ z) => {
      const off = toMap(site.turn, x / ts, z / ts)

      return bilinearWrapped(blocked, n, (site.x + off.x) * vpt, (site.y + off.y) * vpt)
        >= BLOCKED_THRESHOLD
    }

    for (let z = lineZ - CHECK_THROUGH; z <= lineZ + CHECK_THROUGH; z += CHECK_EVERY) {
      if (closedAt(gate.at, z)) {
        problems.push(
          `${site.name}: its gateway is closed ${(z - lineZ).toFixed(2)} m from the wall's line`,
        )
        break
      }
    }

    for (const [x0, z0, x1, z1] of stretches) {
      const length = Math.hypot(x1 - x0, z1 - z0)

      for (let along = 0; along <= length; along += CHECK_EVERY) {
        const x = x0 + (x1 - x0) * along / length
        const z = z0 + (z1 - z0) * along / length

        if (!closedAt(x, z)) {
          problems.push(
            `${site.name}: its wall can be walked through at (${x.toFixed(2)}, ${
              z.toFixed(2)}) m`,
          )
          break
        }
      }
    }
  }

  if (problems.length > 0) {
    throw new Error(`Walls the walk grid does not hold:\n${problems.join('\n')}`)
  }
}
