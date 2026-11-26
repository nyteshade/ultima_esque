// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'
import { placeSide } from '../place-side.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A kitchen garden: a bed of dug earth planted in rows of cabbages, beans or herbs.
 *
 * @param {number} x - Middle, in meters.
 * @param {number} z - Middle, in meters.
 * @param {number} w - Width along x, in meters.
 * @param {number} d - Depth along z, in meters.
 * @returns {Item} The garden. It can be walked over.
 */
export function plot(x, z, w, d) {
  placeSide(w, 'A garden plot\'s width')
  placeSide(d, 'A garden plot\'s depth')

  const rows = Math.max(2, Math.floor(d / 0.9))
  const plants = []

  for (let row = 0; row < rows; row++) {
    const rz = z - d / 2 + (row + 0.5) * d / rows
    const tall = row % 3 === 1

    const spacing = tall ? 0.5 : 0.7

    // Counted by whole plants, each one's place worked out from its number: adding the
    // spacing to a running place drifts, and whether the last plant fits would turn on it.
    for (let plant = 0; x - w / 2 + 0.4 + plant * spacing < x + w / 2 - 0.2; plant++) {
      const px = x - w / 2 + 0.4 + plant * spacing

      plants.push(tall
        ? part(new THREE.ConeGeometry(0.12, 0.7, 5), '#4f8a3c', { x: px, y: 0.4, z: rz })
        : part(new THREE.IcosahedronGeometry(0.2, 0), row % 2 === 0 ? '#6fa05a' : '#8ab05a', {
          x: px, y: 0.16, z: rz, sy: 0.7,
        }))
    }
  }

  return {
    parts: [
      part(new THREE.BoxGeometry(w, 0.1, d), '#5a4632', { x, y: 0.05, z, surface: 'stone' }),
      ...plants,
    ],
    paved: { x, z, hw: w / 2, hd: d / 2 },
  }
}
