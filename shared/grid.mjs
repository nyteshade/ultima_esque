// @ts-check

import { wrapIndex } from './wrap.mjs'

/**
 * One axis of a grid of samples.
 *
 * @typedef {object} GridAxis
 * @property {number} size - How many samples lie along the axis. A whole number of 1 or
 *   more.
 * @property {boolean} wraps - True where the grid repeats along this axis, so the sample
 *   after the last is the first again. False where it stops: beyond either edge the edge
 *   sample's value holds, however far out.
 */

/**
 * Brings a sample position onto an axis that stops at its edges, and leaves a position
 * on a wrapping axis alone, to be wrapped sample by sample.
 *
 * @param {number} position - A position along the axis, in samples. Any real number.
 * @param {GridAxis} axis - The axis.
 * @returns {number} The position to read at. NaN for a position that is not a number.
 */
function onAxis(position, axis) {
  return axis.wraps ? position : Math.min(axis.size - 1, Math.max(0, position))
}

/**
 * Finds the sample a whole-number position along an axis names.
 *
 * @param {number} index - Any whole number: a sample, or one past either edge.
 * @param {GridAxis} axis - The axis.
 * @returns {number} The sample's index, in `[0, axis.size)`: wrapped on a wrapping axis,
 *   and the nearest edge's on one that stops. NaN for an index that is not a number.
 */
export function gridIndex(index, axis) {
  return axis.wraps ? wrapIndex(index, axis.size) : Math.min(axis.size - 1, Math.max(0, index))
}

/**
 * Blends the four samples round a position: along the row above, along the row below,
 * then between the two.
 *
 * @param {ArrayLike<number>} field - Row-major grid.
 * @param {number} xa - Column of the samples on the low side.
 * @param {number} xb - Column of the samples on the high side.
 * @param {number} ya - Where the row on the low side starts in `field`.
 * @param {number} yb - Where the row on the high side starts in `field`.
 * @param {number} fx - How far from `xa` toward `xb` the position is, 0–1.
 * @param {number} fy - How far from row `ya` toward row `yb` the position is, 0–1.
 * @returns {number} The filtered value.
 */
function blendFour(field, xa, xb, ya, yb, fx, fy) {
  const top = field[ya + xa] + (field[ya + xb] - field[ya + xa]) * fx
  const bottom = field[yb + xa] + (field[yb + xb] - field[yb + xa]) * fx

  return top + (bottom - top) * fy
}

/**
 * Samples a grid with bilinear filtering. Samples sit at integer positions. The grid may
 * be wider than it is high, and each axis wraps or stops as its `GridAxis` says.
 *
 * @param {ArrayLike<number>} field - Row-major grid of `across.size * down.size` values.
 * @param {GridAxis} across - The axis along a row.
 * @param {GridAxis} down - The axis from row to row.
 * @param {number} x - Sample x, in grid cells. Any real number.
 * @param {number} y - Sample y, in grid cells. Any real number.
 * @returns {number} The filtered value. NaN for a position that is not a number, and for
 *   an endless one on an axis that wraps.
 */
export function bilinearGrid(field, across, down, x, y) {
  const px = onAxis(x, across)
  const py = onAxis(y, down)
  const x0 = Math.floor(px)
  const y0 = Math.floor(py)
  const fx = px - x0
  const fy = py - y0
  const xa = gridIndex(x0, across)
  const xb = gridIndex(x0 + 1, across)
  const ya = gridIndex(y0, down) * across.size
  const yb = gridIndex(y0 + 1, down) * across.size

  return blendFour(field, xa, xb, ya, yb, fx, fy)
}

/**
 * Samples a square grid that wraps on both axes with bilinear filtering: `bilinearGrid`
 * for the grids the precompute step works on. Samples sit at integer positions.
 *
 * @param {ArrayLike<number>} field - Row-major grid of `size * size` values.
 * @param {number} size - Grid width and height.
 * @param {number} x - Sample x, in grid cells. Any real number.
 * @param {number} y - Sample y, in grid cells. Any real number.
 * @returns {number} The filtered value.
 */
export function bilinearWrapped(field, size, x, y) {
  const x0 = Math.floor(x)
  const y0 = Math.floor(y)
  const fx = x - x0
  const fy = y - y0
  const xa = wrapIndex(x0, size)
  const xb = wrapIndex(x0 + 1, size)
  const ya = wrapIndex(y0, size) * size
  const yb = wrapIndex(y0 + 1, size) * size

  return blendFour(field, xa, xb, ya, yb, fx, fy)
}

/**
 * Blurs a square grid with a Gaussian kernel, treating both axes as wrapping.
 *
 * @param {Float32Array} field - Row-major grid of `size * size` values.
 * @param {number} size - Grid width and height.
 * @param {number} sigma - Standard deviation, in grid cells. Zero or less returns a copy.
 * @returns {Float32Array} A new blurred grid.
 */
export function gaussianBlurWrapped(field, size, sigma) {
  if (sigma <= 0) {
    return field.slice()
  }

  const radius = Math.max(1, Math.ceil(sigma * 3))
  const kernel = new Float32Array(radius * 2 + 1)
  let total = 0

  for (let k = -radius; k <= radius; k++) {
    kernel[k + radius] = Math.exp(-(k * k) / (2 * sigma * sigma))
    total += kernel[k + radius]
  }

  for (let k = 0; k < kernel.length; k++) {
    kernel[k] /= total
  }

  const pass = new Float32Array(size * size)
  const out = new Float32Array(size * size)

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let sum = 0

      for (let k = -radius; k <= radius; k++) {
        sum += field[y * size + wrapIndex(x + k, size)] * kernel[k + radius]
      }

      pass[y * size + x] = sum
    }
  }

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let sum = 0

      for (let k = -radius; k <= radius; k++) {
        sum += pass[wrapIndex(y + k, size) * size + x] * kernel[k + radius]
      }

      out[y * size + x] = sum
    }
  }

  return out
}
