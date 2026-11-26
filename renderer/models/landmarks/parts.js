// @ts-check

import * as THREE from 'three'
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js'
import { part } from '../paint.js'

/**
 * A house: a box under a four-sided roof.
 *
 * @param {object} spec
 * @param {number} spec.x - Center x, in meters.
 * @param {number} spec.z - Center z, in meters.
 * @param {number} spec.w - Width, in meters.
 * @param {number} spec.h - Wall height, in meters.
 * @param {number} spec.d - Depth, in meters.
 * @param {number} [spec.ry] - Turn about the vertical axis, in radians.
 * @param {string} [spec.wall] - Wall color.
 * @param {string} [spec.roof] - Roof color.
 * @returns {THREE.BufferGeometry[]} Painted parts.
 */
export function house({ x, z, w, h, d, ry = 0, wall = '#d8cdb4', roof = '#9c4a34' }) {
  const roofHeight = Math.max(w, d) * 0.55

  return [
    part(new THREE.BoxGeometry(w, h, d), wall, {
      x, y: h / 2, z, ry, surface: 'masonry', swap: true,
    }),
    part(new THREE.ConeGeometry(Math.max(w, d) * 0.78, roofHeight, 4), roof, {
      x,
      y: h + roofHeight / 2,
      z,
      ry: ry + Math.PI / 4,
    }),
  ]
}

/**
 * A round tower with a pointed roof.
 *
 * @param {object} spec
 * @param {number} spec.x - Center x, in meters.
 * @param {number} spec.z - Center z, in meters.
 * @param {number} spec.r - Radius, in meters.
 * @param {number} spec.h - Wall height, in meters.
 * @param {string} [spec.wall] - Wall color.
 * @param {string} [spec.roof] - Roof color.
 * @returns {THREE.BufferGeometry[]} Painted parts.
 */
export function tower({ x, z, r, h, wall = '#a9a59b', roof = '#4f5d7a' }) {
  return [
    part(new THREE.CylinderGeometry(r, r * 1.08, h, 10), wall, {
      x,
      y: h / 2,
      z,
      surface: 'masonry',
      swap: true,
      repeat: 2,
    }),
    part(new THREE.CylinderGeometry(r * 1.15, r * 1.15, h * 0.08, 10), wall, { x, y: h, z }),
    part(new THREE.ConeGeometry(r * 1.2, r * 2, 10), roof, { x, y: h * 1.04 + r, z }),
  ]
}

/**
 * A straight wall segment with a toothed parapet along its top.
 *
 * @param {object} spec
 * @param {number} spec.x - Center x, in meters.
 * @param {number} spec.z - Center z, in meters.
 * @param {number} spec.w - Length along x, in meters.
 * @param {number} spec.h - Height, in meters.
 * @param {number} spec.d - Thickness along z, in meters.
 * @param {string} [spec.color] - Wall color.
 * @param {boolean} [spec.plain] - True to leave the top flat.
 * @returns {THREE.BufferGeometry} One painted part.
 */
export function wall({ x, z, w, h, d, color = '#a9a59b', plain = false }) {
  const along = w >= d
  const length = Math.max(w, d)
  const teeth = Math.max(2, Math.round(length / 0.9))
  const merlons = Array.from({ length: plain ? 0 : teeth }, (_, index) => index)
    .filter((index) => index % 2 === 0)
    .map((index) => {
      const offset = (index + 0.5) / teeth * length - length / 2

      const span = length / teeth
      const tooth = new THREE.BoxGeometry(along ? span : w, 0.45, along ? d : span)

      return part(tooth, color, {
        x: x + (along ? offset : 0), y: h + 0.22, z: z + (along ? 0 : offset), surface: 'masonry',
      })
    })

  return mergeGeometries([
    part(new THREE.BoxGeometry(w, h, d), color, {
      x, y: h / 2, z, surface: 'masonry', swap: true, repeat: Math.max(w, d) / 3,
    }),
    ...merlons,
  ])
}

/**
 * A pennant on a pole.
 *
 * @param {object} spec
 * @param {number} spec.x - Foot of the pole, in meters.
 * @param {number} spec.y - Height of the foot of the pole, in meters.
 * @param {number} spec.z - Foot of the pole, in meters.
 * @param {string} [spec.color] - Color of the cloth.
 * @returns {THREE.BufferGeometry[]} Painted parts.
 */
export function pennant({ x, y, z, color = '#8a2f3f' }) {
  const cloth = new THREE.BufferGeometry()

  cloth.setAttribute('position', new THREE.Float32BufferAttribute([
    0, 0.5, 0, 0, -0.5, 0, 1.9, 0, 0.12,
    0, -0.5, 0, 0, 0.5, 0, 1.9, 0, 0.12,
  ], 3))
  cloth.setAttribute('uv', new THREE.Float32BufferAttribute([0, 1, 0, 0, 1, 0.5, 0, 0, 0, 1, 1, 0.5], 2))
  cloth.computeVertexNormals()

  return [
    part(new THREE.CylinderGeometry(0.05, 0.06, 3.2, 6), '#4a3a2c', { x, y: y + 1.6, z }),
    part(cloth, color, { x: x + 0.05, y: y + 2.65, z }),
  ]
}
