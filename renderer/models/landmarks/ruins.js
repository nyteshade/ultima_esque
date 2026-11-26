// @ts-check

import * as THREE from 'three'
import { model, part } from '../paint.js'

/**
 * Ruins: a cracked floor slab with broken pillars of different heights.
 *
 * @returns {import('three').BufferGeometry} The model.
 */
export function ruins() {
  const stone = '#b8b2a3'
  const mossy = '#9aa08a'
  const stumps = [
    [-2.6, -2.2, 4.6], [2.6, -2.2, 2.1], [-2.6, 2.2, 1.2], [2.6, 2.2, 3.4], [0, -2.6, 0.8],
  ]
  const blocks = [
    [1.4, 3.6, 0.3, 0.9], [-1.2, 3.9, 1.1, 0.7], [3.9, 0.4, 0.7, 0.8], [-4.0, -0.6, 0.2, 1.0],
    [0.2, 0.6, 0.9, 0.6],
  ]

  // Whoever built the place lies round it: a scatter of leaning headstones.
  const plots = [
    [-5.2, 1.6, 0.1], [-5.6, -1.2, -0.12], [5.3, 2.4, 0.08], [5.9, -0.4, -0.2], [4.6, -3.4, 0.15],
  ]
  const graves = plots
    .flatMap(([x, z, lean]) => [
      part(new THREE.BoxGeometry(0.55, 0.9, 0.14), '#8f8b82', {
        x, y: 0.42, z, rz: lean, ry: lean * 3, surface: 'stone', rough: 0.04,
      }),
      part(new THREE.CylinderGeometry(0.275, 0.275, 0.14, 8, 1, false, 0, Math.PI), '#8f8b82', {
        x: x - Math.sin(lean) * 0.45, y: 0.87, z, rx: Math.PI / 2, rz: lean, ry: lean * 3,
      }),
    ])

  return model([
    ...graves,
    part(new THREE.BoxGeometry(7, 0.4, 6), '#a39d8f', { y: 0.2, surface: 'masonry', swap: true }),
    part(new THREE.BoxGeometry(8, 0.2, 7), '#8f8a7c', { y: 0.1, surface: 'stone' }),
    ...stumps.flatMap(([x, z, h]) => [
      part(new THREE.CylinderGeometry(0.42, 0.48, h, 10), stone, {
        x, y: 0.4 + h / 2, z, surface: 'stone', rough: 0.03,
      }),
      part(new THREE.BoxGeometry(1.15, 0.3, 1.15), mossy, { x, y: 0.55, z, surface: 'stone' }),
    ]),
    // What is left of the lintel still joins the two tallest columns at the back.
    part(new THREE.BoxGeometry(2.4, 0.5, 0.9), stone, {
      x: -2.0, y: 5.1, z: -2.2, rz: -0.06, surface: 'masonry', swap: true,
    }),
    part(new THREE.CylinderGeometry(0.42, 0.42, 3, 10), stone, {
      x: 0.6, y: 0.8, z: 1.2, rz: Math.PI / 2, ry: 0.5, surface: 'stone',
    }),
    ...blocks.map(([x, z, turn, size]) => part(
      new THREE.BoxGeometry(size, size * 0.6, size * 0.8),
      mossy,
      { x, y: size * 0.28, z, ry: turn, rz: turn * 0.2, surface: 'stone', rough: 0.05 },
    )),
  ])
}
