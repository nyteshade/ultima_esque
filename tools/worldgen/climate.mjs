// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { groundCycles, layoutCycles } from './map-scale.mjs'

/**
 * The noises that bend the climate. The wander of the belts, which bends the lines of
 * latitude where ice, taiga and desert begin, is a feature of the layout: six cycles
 * across the map. Regional rainfall is too: twelve cycles. Warm and cold patches are
 * ground at its real size, about 28 tiles across. Each with the weight it has.
 */
const BELT_WANDER = Object.freeze({ weight: 0.07, cycles: 6, octaves: 3 })
const RAIN_PATCHES = Object.freeze({ weight: 0.22, cycles: 12, octaves: 4 })
const WARM_PATCHES = Object.freeze({ weight: 0.05, cycles: 18, octaves: 3 })

/**
 * Measures how far every tile is from the sea, walking in four directions over the
 * wrapping map.
 *
 * @param {Uint8Array} land - 1 for land tiles, 0 for water.
 * @param {number} size - Map width and height, in tiles.
 * @returns {Uint16Array} Steps to the nearest water tile. Water tiles are 0.
 */
function distanceToSea(land, size) {
  const distance = new Uint16Array(size * size).fill(65535)
  let frontier = []

  for (let i = 0; i < land.length; i++) {
    if (!land[i]) {
      distance[i] = 0
      frontier.push(i)
    }
  }

  while (frontier.length > 0) {
    const next = []

    for (const i of frontier) {
      const x = i % size
      const y = (i - x) / size
      const around = [
        y * size + wrapIndex(x - 1, size),
        y * size + wrapIndex(x + 1, size),
        wrapIndex(y - 1, size) * size + x,
        wrapIndex(y + 1, size) * size + x,
      ]

      for (const j of around) {
        if (distance[j] > distance[i] + 1) {
          distance[j] = distance[i] + 1
          next.push(j)
        }
      }
    }

    frontier = next
  }

  return distance
}

/**
 * How wet a latitude is before anything else is considered, 0–1. It follows the bands
 * seen on Earth: a wet equator, dry subtropics, a wet temperate belt and dry poles.
 *
 * @param {number} latitude - 0 at the equator, 1 at the pole.
 * @returns {number} Rainfall for the band, 0–1.
 */
function rainBand(latitude) {
  if (latitude <= 0.62) {
    return 0.5 + 0.5 * Math.cos(latitude / 0.62 * Math.PI * 2)
  }

  return 1 - (latitude - 0.62) / 0.38 * 0.75
}

/**
 * Works out how warm and how wet every tile is.
 *
 * The map's middle row is the equator and its top and bottom rows, which meet at the wrap
 * seam, are the pole. Warmth falls from equator to pole and with altitude. Moisture
 * follows the rain bands, rises near the sea and falls inland. A little noise bends both
 * so the belts wander instead of running in straight lines.
 *
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @param {Uint8Array} land - 1 for land tiles, 0 for water.
 * @param {Float32Array} altitude - How high each land tile stands, 0–1.
 * @returns {{ warmth: Float32Array, moisture: Float32Array }} Both 0–1 per tile.
 */
export function buildClimate(size, seed, land, altitude) {
  const warmth = new Float32Array(size * size)
  const moisture = new Float32Array(size * size)
  const toSea = distanceToSea(land, size)
  const wanderCycles = layoutCycles(BELT_WANDER.cycles)
  const rainCycles = layoutCycles(RAIN_PATCHES.cycles)
  const warmCycles = groundCycles(WARM_PATCHES.cycles, size)

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const i = y * size + x
      const u = x / size
      const v = y / size
      const wander = BELT_WANDER.weight * fbm(u, v, wanderCycles, BELT_WANDER.octaves, seed + 5000)
      const latitude = Math.min(1, Math.max(0, Math.abs(v - 0.5) * 2 + wander))
      const coastal = Math.exp(-toSea[i] / 6)

      warmth[i] = Math.min(1, Math.max(0,
        1 - latitude - 0.22 * altitude[i]
        + WARM_PATCHES.weight * fbm(u, v, warmCycles, WARM_PATCHES.octaves, seed + 5100)))
      moisture[i] = Math.min(1, Math.max(0,
        0.62 * rainBand(latitude) + 0.16 * coastal
        + RAIN_PATCHES.weight
          * (0.5 + 0.9 * fbm(u, v, rainCycles, RAIN_PATCHES.octaves, seed + 2000))))
    }
  }

  return { warmth, moisture }
}
