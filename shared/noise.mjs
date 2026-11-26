// @ts-check

import { hashInts } from './rng.mjs'
import { wrapIndex } from './wrap.mjs'

/**
 * Value noise on an integer lattice that repeats every `period` lattice cells.
 *
 * @param {number} x - Lattice x coordinate.
 * @param {number} y - Lattice y coordinate.
 * @param {number} period - Lattice cells per repeat. Must be a positive integer.
 * @param {number} seed - Noise seed.
 * @returns {number} A value in `[0, 1)`.
 */
export function valueNoise(x, y, period, seed) {
  const x0 = Math.floor(x)
  const y0 = Math.floor(y)
  const fx = x - x0
  const fy = y - y0
  const sx = fx * fx * (3 - 2 * fx)
  const sy = fy * fy * (3 - 2 * fy)
  const xa = wrapIndex(x0, period)
  const xb = wrapIndex(x0 + 1, period)
  const ya = wrapIndex(y0, period)
  const yb = wrapIndex(y0 + 1, period)
  const v00 = hashInts(xa, ya, seed) / 4294967296
  const v10 = hashInts(xb, ya, seed) / 4294967296
  const v01 = hashInts(xa, yb, seed) / 4294967296
  const v11 = hashInts(xb, yb, seed) / 4294967296
  const top = v00 + (v10 - v00) * sx
  const bottom = v01 + (v11 - v01) * sx

  return top + (bottom - top) * sy
}

/**
 * Fractal noise that repeats exactly once per map.
 *
 * @param {number} u - Position across the map, where 1 is one full map width.
 * @param {number} v - Position down the map, where 1 is one full map height.
 * @param {number} cycles - Lattice cells across the map for the first octave. Integer.
 * @param {number} octaves - How many octaves to sum.
 * @param {number} seed - Noise seed.
 * @returns {number} A value in `[-1, 1]`. With no octaves to sum (zero or fewer) there
 *   is no noise, and the answer is 0, the middle of the range.
 */
export function fbm(u, v, cycles, octaves, seed) {
  if (!(octaves > 0)) {
    return 0
  }

  let amplitude = 1
  let frequency = cycles
  let sum = 0
  let total = 0

  for (let octave = 0; octave < octaves; octave++) {
    const sample = valueNoise(u * frequency, v * frequency, frequency, seed + octave * 101)

    sum += amplitude * (sample * 2 - 1)
    total += amplitude
    amplitude *= 0.5
    frequency *= 2
  }

  return sum / total
}

/**
 * Smooth Hermite step between two edges.
 *
 * @param {number} edge0 - Where the result is 0.
 * @param {number} edge1 - Where the result is 1.
 * @param {number} x - The input.
 * @returns {number} A value in `[0, 1]`. Where the two edges coincide there is no slope
 *   to smooth and the answer is a plain step: 0 below the edge, 1 on it and above, as
 *   GLSL's `step` gives. NaN when `x` is not a number.
 */
export function smoothstep(edge0, edge1, x) {
  if (edge0 === edge1) {
    return x < edge0 ? 0 : x >= edge0 ? 1 : NaN
  }

  const t = Math.min(1, Math.max(0, (x - edge0) / (edge1 - edge0)))

  return t * t * (3 - 2 * t)
}
