// @ts-check

import * as THREE from 'three'
import { model, part } from '../paint.js'

/**
 * A fallen log lying on the forest floor, with the stub of a broken branch.
 *
 * @param {number} length - Length, in meters.
 * @returns {THREE.BufferGeometry} The model.
 */
export function fallenLog(length) {
  return model([
    part(new THREE.CylinderGeometry(0.2, 0.26, length, 8), '#5a4632', {
      y: 0.2, rz: Math.PI / 2, surface: 'bark', repeat: length / 1.5,
    }),
    part(new THREE.CylinderGeometry(0.05, 0.08, 0.6, 5), '#5a4632', {
      x: length * 0.2, y: 0.5, rz: 0.5, surface: 'bark',
    }),
    part(new THREE.IcosahedronGeometry(0.22, 0), '#5d7a3a', { x: -length * 0.25, y: 0.36, sy: 0.4 }),
  ])
}

/**
 * A tree stump with a pale cut top.
 *
 * @param {number} radius - Radius, in meters.
 * @returns {THREE.BufferGeometry} The model.
 */
export function stump(radius) {
  return model([
    part(new THREE.CylinderGeometry(radius * 0.85, radius * 1.15, 0.5, 9), '#5a4632', {
      y: 0.25, surface: 'bark',
    }),
    part(new THREE.CylinderGeometry(radius * 0.84, radius * 0.84, 0.03, 9), '#b89a6a', { y: 0.51 }),
  ])
}

/**
 * A ring of toadstools.
 *
 * @param {string} cap - Cap color.
 * @returns {THREE.BufferGeometry} The model.
 */
export function toadstools(cap) {
  const spots = [[0, 0, 0.09], [0.16, 0.08, 0.06], [-0.1, 0.14, 0.07], [0.05, -0.15, 0.05]]

  return model(spots.flatMap(([x, z, r]) => [
    part(new THREE.CylinderGeometry(r * 0.3, r * 0.35, r * 1.8, 5), '#e6dfcf', { x, y: r * 0.9, z }),
    part(new THREE.ConeGeometry(r, r * 0.8, 7), cap, { x, y: r * 2.1, z }),
  ]))
}
