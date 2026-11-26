// @ts-check

import * as THREE from 'three'
import { model, part } from './paint.js'

/**
 * Builds a signpost for a place where roads meet: a post with a pointing board for each
 * way on.
 *
 * @param {number[]} ways - Which way each road leaves, as angles in radians.
 * @returns {THREE.BufferGeometry} The model, standing on y = 0.
 */
export function buildSignpost(ways) {
  const boards = ways.map((way, index) => part(new THREE.BoxGeometry(0.07, 0.26, 1.15), '#d9c9a0', {
    x: Math.sin(way) * 0.6,
    y: 2.2 - index * 0.32,
    z: Math.cos(way) * 0.6,
    ry: way,
    surface: 'wood',
  }))

  return model([
    part(new THREE.CylinderGeometry(0.06, 0.08, 2.5, 6), '#5d4630', { y: 1.25, surface: 'bark' }),
    part(new THREE.ConeGeometry(0.1, 0.16, 6), '#5d4630', { y: 2.58 }),
    ...boards,
  ])
}
