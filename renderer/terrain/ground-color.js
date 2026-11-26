// @ts-check

import * as THREE from 'three'
import { fbm, smoothstep } from '/shared/noise.mjs'
import { hashInts } from '/shared/rng.mjs'
import { own } from '/shared/own.mjs'
import { SNOW_LINE_AT_EQUATOR, SNOW_LINE_DROP } from '../whereabouts.js'

/**
 * @typedef {object} GroundPalette
 * @property {THREE.Color[]} terrain - Ground color per terrain index.
 * @property {number[]} surface - What each terrain's ground is made of: 0 grass, 1 rock,
 *   2 sand, 3 soil.
 * @property {number} molten - Index of the terrain that glows with heat, or -1.
 * @property {number} road - Index of the road terrain, or -1.
 * @property {number} bog - Index of the swamp terrain, or -1.
 * @property {number} farm - Index of the farmland terrain, or -1.
 * @property {THREE.Color} fallow - Bare ploughed earth.
 * @property {THREE.Color} mud - Mud at the edge of a marsh pool.
 * @property {THREE.Color} track - Packed earth of a worn road.
 * @property {THREE.Color} sand - Beach and shallow seabed.
 * @property {THREE.Color} deep - Deep seabed.
 * @property {THREE.Color} rock - Steep slopes.
 * @property {THREE.Color} snow - High, level ground.
 * @property {THREE.Color} dry - Patches of drier, yellower growth.
 * @property {THREE.Color} wet - Sand at the waterline.
 * @property {THREE.Color} foam - The line where the sea meets the land.
 */

/** What the ground of each terrain is made of: 1 rock, 2 sand, 3 soil. Anything else is grass. */
const SURFACES = /** @type {Record<string, number>} */ ({
  mountains: 1,
  lava: 1,
  desert: 2,
  shallows: 2,
  water: 2,
  deep_water: 2,
  bridge: 2,
  river: 2,
  snow: 2,
  forest: 3,
  taiga: 3,
  jungle: 3,
  road: 3,
  farmland: 3,
  swamp: 3,
  tundra: 3,
})

/**
 * Builds the ground palette from the world manifest.
 *
 * @param {any} manifest - The world manifest.
 * @returns {GroundPalette} Colors in the renderer's working color space.
 */
export function createGroundPalette(manifest) {
  return {
    terrain: manifest.terrains.map((/** @type {any} */ terrain) => new THREE.Color(terrain.color)),
    surface: manifest.terrains.map((/** @type {any} */ terrain) => own(SURFACES, terrain.id) ?? 0),
    molten: manifest.terrains.findIndex((/** @type {any} */ terrain) => terrain.id === 'lava'),
    road: manifest.terrains.findIndex((/** @type {any} */ terrain) => terrain.id === 'road'),
    bog: manifest.terrains.findIndex((/** @type {any} */ terrain) => terrain.id === 'swamp'),
    farm: manifest.terrains.findIndex((/** @type {any} */ terrain) => terrain.id === 'farmland'),
    fallow: new THREE.Color('#6b5236'),
    mud: new THREE.Color('#4a4732'),
    track: new THREE.Color('#8f7650'),
    sand: new THREE.Color('#cdbd8c'),
    deep: new THREE.Color('#10314f'),
    rock: new THREE.Color('#6d675f'),
    snow: new THREE.Color('#ecebe6'),
    dry: new THREE.Color('#a39a58'),
    wet: new THREE.Color('#8f8364'),
    foam: new THREE.Color('#eef3f2'),
  }
}

/** Each vertex stores its four strongest terrains. Mirrors `shared/world-loader.mjs`. */
const MATERIALS_PER_VERTEX = 4

/** Scratch color for the ground at the water's edge. */
const shore = new THREE.Color()

/**
 * Works out the ground color at one vertex.
 *
 * The color blends the four strongest terrain types by their stored weights, then adds
 * broad patches of drier and lusher growth, sand near sea level, banded rock on steep
 * slopes, snow on high ground, darker seabed with depth, wet sand and a line of foam at
 * the water's edge, and a little per-vertex variation.
 *
 * @param {THREE.Color} out - Receives the color.
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {GroundPalette} palette - Ground colors.
 * @param {number} vertex - Index of the vertex in the world's vertex grid.
 * @param {number} height - Height at the vertex, in meters, on the scale the world's sea
 *   level is given on: the rule takes the world's own sea level from it, so the shore,
 *   the seabed and the snow line are where the sea is and not at height 0.
 * @param {number} normalY - Vertical part of the unit surface normal.
 * @param {number[]} surface - Receives how much of the ground here is rock, sand and soil,
 *   each 0–1, with whatever is left over being grass, and then how strongly it glows
 *   with heat, 0–1.
 * @throws {RangeError} When the world holds no materials for the vertex, because it is
 *   not a whole number inside the grid, or when one of its materials is a terrain the
 *   palette has no color for. `native/rules/src/ground_color/blend.rs` refuses the same
 *   vertices with the same messages.
 */
export function groundColor(out, world, palette, vertex, height, normalY, surface) {
  // The grid holds as many vertices as both of its halves hold in full.
  const held = Math.floor(
    Math.min(world.materialIds.length, world.materialWeights.length) / MATERIALS_PER_VERTEX,
  )

  if (!Number.isInteger(vertex) || vertex < 0 || vertex >= held) {
    throw new RangeError(`no materials at vertex ${vertex}, expected a whole number below ${held}`)
  }

  // How far the vertex stands above mean sea level, in meters: below zero is seabed.
  const above = height - world.manifest.seaLevel * world.manifest.tileSizeMeters

  out.setRGB(0, 0, 0)
  surface.fill(0)

  let trodden = 0
  let boggy = 0
  let tilled = 0

  for (let slot = 0; slot < MATERIALS_PER_VERTEX; slot++) {
    const id = world.materialIds[vertex * MATERIALS_PER_VERTEX + slot]
    const weight = world.materialWeights[vertex * MATERIALS_PER_VERTEX + slot] / 255
    const color = palette.terrain[id]
    const made = palette.surface[id]

    if (color === undefined || made === undefined) {
      throw new RangeError(
        `the grid names terrain ${id}, and the manifest lists only ${
          palette.terrain.length} terrains`,
      )
    }

    out.r += color.r * weight
    out.g += color.g * weight
    out.b += color.b * weight

    if (made > 0) {
      surface[made - 1] += weight
    }

    if (id === palette.molten) {
      surface[3] += weight
    }

    if (id === palette.road) {
      trodden += weight
    }

    if (id === palette.bog) {
      boggy += weight
    }

    if (id === palette.farm) {
      tilled += weight
    }
  }

  const n = world.manifest.vertexWidth
  const u = (vertex % n) / n
  const v = Math.floor(vertex / n) / n
  const cycles = world.manifest.widthTiles / 8
  const patch = fbm(u, v, cycles, 3, 4401)
  const steep = smoothstep(0.14, 0.4, 1 - normalY)
  let snowy = 0

  // The edge of a marsh pool is mud, not a beach.
  shore.copy(palette.sand).lerp(palette.mud, boggy)

  if (above < 0) {
    out.lerp(shore, 0.7)
    out.lerp(palette.deep, Math.pow(Math.min(1, -above / 14), 0.7))
  }
  else {
    const growth = Math.min(1, Math.max(0, (out.g - out.b) * 5))

    out.lerp(palette.dry, Math.max(0, patch) * 0.55 * growth)
    out.multiplyScalar(1 + Math.min(0, patch) * 0.3 * growth)
    out.lerp(shore, 0.85 * (1 - smoothstep(0.05, 0.4, above)))

    if (tilled > 0.4) {
      // Ploughed land shows its furrows, running one way or the other by plot, and a
      // fallow plot is bare earth.
      const vpt = world.manifest.verticesPerTile
      const gx = vertex % n
      const gy = Math.floor(vertex / n)
      const plot = hashInts(Math.floor(gx / vpt / 2), Math.floor(gy / vpt / 2), 7717) % 6
      const furrow = (plot % 2 === 0 ? gx : gy) % 2

      out.lerp(palette.fallow, plot === 5 ? 0.8 * tilled : 0)
      out.multiplyScalar(1 - 0.16 * tilled * furrow)
    }

    // A road is a worn track down the middle of its tile, with a grassy verge.
    const track = smoothstep(0.62, 0.82, trodden)

    if (track > 0) {
      out.lerp(palette.track, track * (0.75 + 0.25 * fbm(u, v, cycles * 40, 2, 4447)))
      surface[2] = Math.max(surface[2], track)
    }
    out.lerp(palette.rock, steep)
    out.multiplyScalar(1 - steep * 0.32 * (0.5 + 0.5 * Math.sin(height * 1.3 + patch * 6)))
    // The snow line comes down toward the poles and its edge is ragged. Snow doesn't
    // hold on the steepest faces.
    const latitude = Math.abs(v - 0.5) * 2
    const snowLine = SNOW_LINE_AT_EQUATOR - SNOW_LINE_DROP * latitude + 9 * patch

    snowy = smoothstep(snowLine, snowLine + 9, above) * smoothstep(0.12, 0.4, normalY)
    out.lerp(palette.snow, snowy)
  }

  out.lerp(palette.wet, 0.6 * (1 - smoothstep(0, 0.3, Math.abs(above + 0.05))))
  out.lerp(palette.foam, 0.45 * (1 - boggy) * (1 - smoothstep(0, 0.09, Math.abs(above + 0.02))))
  const beach = above < 0 ? 1 : 0.85 * (1 - smoothstep(0.05, 0.4, above))

  surface[0] = Math.max(surface[0] * (1 - beach), above < 0 ? 0 : steep) * (1 - snowy)
  surface[1] = Math.max(surface[1] * (1 - steep), beach * (1 - steep)) * (1 - boggy)
  surface[2] = Math.max(surface[2] * (1 - steep) * (1 - beach), boggy * beach)
  surface[3] = surface[3] > 0.55
    ? smoothstep(0.55, 0.95, surface[3])
      * (0.35 + 0.65 * Math.max(0, fbm(u, v, cycles * 6, 2, 4423) + 0.35))
    : 0
  out.multiplyScalar(0.92 + 0.16 * (hashInts(vertex, 9173) / 4294967296))
}
