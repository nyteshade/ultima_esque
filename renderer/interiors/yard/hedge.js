// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A clipped hedge: a low green wall, a little rounded on top.
 *
 * @param {number} x - Middle, in meters.
 * @param {number} z - Middle, in meters.
 * @param {number} w - Length along x, in meters.
 * @param {number} d - Length along z, in meters.
 * @returns {Item} The hedge.
 */
export function hedge(x, z, w, d) {
  return {
    parts: [
      part(new THREE.BoxGeometry(w, 1.0, d, Math.ceil(w), 2, Math.ceil(d)), '#3f6a34', {
        x, y: 0.5, z, rough: 0.05, shade: 0.35,
      }),
      part(new THREE.BoxGeometry(w * 0.92, 0.22, d * 0.92, Math.ceil(w), 1, Math.ceil(d)), '#4f7d3c', {
        x, y: 1.08, z, rough: 0.05,
      }),
    ],
    collider: { x, z, hw: w / 2, hd: d / 2 },
  }
}
