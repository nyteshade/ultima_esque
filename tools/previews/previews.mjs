// @ts-check

import { mkdir, writeFile } from 'node:fs/promises'
import path from 'node:path'
import { decodePropRecord, PROP_RECORD_BYTES } from '../../shared/prop-record.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { encodePng } from './png.mjs'

/**
 * @param {string} hex - A `#rrggbb` color.
 * @returns {number[]} Red, green and blue, 0–255.
 */
function rgbOf(hex) {
  return [1, 3, 5].map((start) => parseInt(hex.slice(start, start + 2), 16))
}

/**
 * Renders one image by asking for the color of each vertex.
 *
 * @param {number} n - Vertex grid width and height.
 * @param {(i: number, x: number, y: number) => number[]} colorAt - Returns `[r, g, b]`.
 * @returns {Buffer} PNG file contents.
 */
function render(n, colorAt) {
  const rgb = new Uint8Array(n * n * 3)

  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      const i = y * n + x
      const [r, g, b] = colorAt(i, x, y)

      rgb[i * 3] = r
      rgb[i * 3 + 1] = g
      rgb[i * 3 + 2] = b
    }
  }

  return encodePng(rgb, n, n)
}

/**
 * Writes preview PNGs of a built world for human review.
 *
 * @param {string} dir - Output folder. Created if missing.
 * @param {import('../precompute/pipeline.mjs').BuiltWorld} built - The built world.
 * @returns {Promise<string[]>} Names of the files written.
 */
export async function writePreviews(dir, built) {
  const n = built.manifest.vertexWidth
  const { heights } = built
  const colors = built.manifest.terrains.map((/** @type {any} */ terrain) => rgbOf(terrain.color))
  const flat = built.manifest.terrains.map((/** @type {any} */ terrain) =>
    rgbOf(terrain.water?.color ?? terrain.color))
  let low = Infinity
  let high = -Infinity

  for (const h of heights) {
    low = Math.min(low, h)
    high = Math.max(high, h)
  }

  const shadeAt = (/** @type {number} */ x, /** @type {number} */ y) => {
    const west = heights[y * n + wrapIndex(x - 1, n)]
    const east = heights[y * n + wrapIndex(x + 1, n)]
    const north = heights[wrapIndex(y - 1, n) * n + x]
    const south = heights[wrapIndex(y + 1, n) * n + x]
    const scale = built.manifest.verticesPerTile / 2

    return Math.min(1.5, Math.max(0.35, 1 + ((west - east) + (north - south)) * scale * 0.7))
  }

  const density = new Float32Array(n * n)
  const tilesPerChunk = built.manifest.chunkTiles

  built.propChunks.forEach((chunk, index) => {
    const view = new DataView(chunk.buffer, chunk.byteOffset, chunk.byteLength)
    const cx = index % built.chunksPerSide
    const cy = Math.floor(index / built.chunksPerSide)

    for (let offset = 0; offset < chunk.length; offset += PROP_RECORD_BYTES) {
      const prop = decodePropRecord(view, offset)
      const vx = Math.floor((cx + prop.localX) * tilesPerChunk * built.manifest.verticesPerTile)
      const vy = Math.floor((cy + prop.localZ) * tilesPerChunk * built.manifest.verticesPerTile)

      density[wrapIndex(vy, n) * n + wrapIndex(vx, n)] += 1
    }
  })

  const images = {
    'heights.png': render(n, (i) => {
      const v = Math.round((heights[i] - low) / (high - low) * 255)

      return [v, v, v]
    }),
    'relief.png': render(n, (i, x, y) => {
      const base = heights[i] < built.manifest.seaLevel
        ? [40, 90, 140]
        : colors[built.materialIds[i * 4]]
      const shade = shadeAt(x, y)

      return base.map((/** @type {number} */ c) => Math.min(255, Math.round(c * shade)))
    }),
    'tiles.png': render(n, (i, x, y) => {
      const vpt = built.manifest.verticesPerTile
      const size = built.classified.size

      return flat[built.classified.terrainIndex[Math.floor(y / vpt) * size + Math.floor(x / vpt)]]
    }),
    'materials.png': render(n, (i) => colors[built.materialIds[i * 4]]),
    'walkability.png': render(n, (i) => {
      const v = built.blocked[i]

      return v >= 128 ? [150 + (v - 128) * 0.8, 40, 40] : [40, 90 + (127 - v), 60]
    }),
    'props.png': render(n, (i) => {
      const v = Math.min(255, density[i] * 90)

      return heights[i] < built.manifest.seaLevel ? [20, 30, 50] : [v, Math.max(40, v), 40]
    }),
  }

  await mkdir(dir, { recursive: true })

  for (const [name, png] of Object.entries(images)) {
    await writeFile(path.join(dir, name), png)
  }

  return Object.keys(images)
}
