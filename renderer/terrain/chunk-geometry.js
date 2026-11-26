// @ts-check

import * as THREE from 'three'
import { wrapIndex } from '/shared/wrap.mjs'
import { groundColor } from './ground-color.js'

/**
 * Size of one repeat of the ground detail texture, in meters. It must divide the map's
 * width in meters, or the texture would jump at the wrap seam. `native/rules/src/shore.rs`
 * carries the same value, for the grain the foam line is broken up by.
 */
export const DETAIL_TILE = 6.4

/**
 * Builds the triangle index list every terrain chunk shares.
 *
 * @param {number} side - Quads along one edge of a chunk.
 * @returns {THREE.BufferAttribute} Indices for `(side + 1) ** 2` vertices.
 */
export function buildChunkIndex(side) {
  const row = side + 1
  const index = new Uint16Array(side * side * 6)
  let cursor = 0

  for (let j = 0; j < side; j++) {
    for (let i = 0; i < side; i++) {
      const a = j * row + i
      const b = a + row

      index.set([a, b, a + 1, a + 1, b, b + 1], cursor)
      cursor += 6
    }
  }

  return new THREE.BufferAttribute(index, 1)
}

/**
 * Builds one terrain chunk's mesh data from the world's height field.
 *
 * Normals come from the whole height field with wrapped lookups, so lighting matches
 * across chunk edges and across the wrap seam.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('./ground-color.js').GroundPalette} palette - Ground colors.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @param {THREE.BufferAttribute} index - Shared index list from `buildChunkIndex`.
 * @returns {THREE.BufferGeometry} Geometry in meters, with its corner at the origin.
 */
export function buildChunkGeometry(world, palette, cx, cy, index) {
  const { verticesPerTile: vpt, chunkTiles, tileSizeMeters: ts, vertexWidth: n } = world.manifest
  const { heights } = world
  const side = chunkTiles * vpt
  const row = side + 1
  const step = ts / vpt
  const positions = new Float32Array(row * row * 3)
  const normals = new Float32Array(row * row * 3)
  const colors = new Float32Array(row * row * 3)
  const uvs = new Float32Array(row * row * 2)
  const surfaces = new Float32Array(row * row * 4)
  const surface = [0, 0, 0, 0]
  const color = new THREE.Color()

  for (let j = 0; j < row; j++) {
    for (let i = 0; i < row; i++) {
      const gx = wrapIndex(cx * side + i, n)
      const gy = wrapIndex(cy * side + j, n)
      const vertex = gy * n + gx
      const height = heights[vertex] * ts
      const west = heights[gy * n + wrapIndex(gx - 1, n)]
      const east = heights[gy * n + wrapIndex(gx + 1, n)]
      const north = heights[wrapIndex(gy - 1, n) * n + gx]
      const south = heights[wrapIndex(gy + 1, n) * n + gx]
      const nx = (west - east) * ts
      const nz = (north - south) * ts
      const length = Math.hypot(nx, 2 * step, nz)
      const o = (j * row + i) * 3

      positions[o] = i * step
      positions[o + 1] = height
      positions[o + 2] = j * step
      uvs[(j * row + i) * 2] = (cx * side + i) * step / DETAIL_TILE
      uvs[(j * row + i) * 2 + 1] = (cy * side + j) * step / DETAIL_TILE
      normals[o] = nx / length
      normals[o + 1] = 2 * step / length
      normals[o + 2] = nz / length

      groundColor(color, world, palette, vertex, height, normals[o + 1], surface)
      surfaces.set(surface, (j * row + i) * 4)
      colors[o] = color.r
      colors[o + 1] = color.g
      colors[o + 2] = color.b
    }
  }

  const geometry = new THREE.BufferGeometry()

  geometry.setIndex(index)
  geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3))
  geometry.setAttribute('normal', new THREE.BufferAttribute(normals, 3))
  geometry.setAttribute('color', new THREE.BufferAttribute(colors, 3))
  geometry.setAttribute('uv', new THREE.BufferAttribute(uvs, 2))
  geometry.setAttribute('surface', new THREE.BufferAttribute(surfaces, 4))
  geometry.computeBoundingSphere()

  return geometry
}
