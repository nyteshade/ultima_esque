// @ts-check

import * as THREE from 'three'
import { model, part } from '../paint.js'
import { roundOff } from '../round-off.js'

/**
 * A cave: an outcrop of weathered rock with a dark mouth under a leaning slab, and scree
 * spilled out in front of it.
 *
 * @returns {import('three').BufferGeometry} The model.
 */
export function cave() {
  const rock = (
    /** @type {number} */ r,
    /** @type {string} */ color,
    /** @type {import('../paint.js').Placement} */ place,
  ) => part(new THREE.IcosahedronGeometry(r, 2), color, {
    rough: 0.22, shade: 0.3, surface: 'stone', ...place,
  })
  const scree = [
    [-2.2, 4.4, 0.45], [1.9, 4.9, 0.35], [0.4, 5.4, 0.28], [-3.4, 3.2, 0.5], [3.3, 3.6, 0.4],
  ]

  return roundOff(model([
    rock(3.8, '#77726a', { y: 1.5, sy: 0.95 }),
    rock(2.4, '#6b665f', { x: 2.9, y: 0.9, z: -1.0 }),
    rock(2.0, '#7d776e', { x: -3.0, y: 0.8, z: 0.6, sy: 0.8 }),
    rock(1.5, '#6f6a62', { x: -1.9, y: 1.1, z: 2.7, sy: 1.3 }),
    rock(1.4, '#746f66', { x: 1.9, y: 1.0, z: 2.8, sy: 1.25 }),
    rock(1.9, '#69645d', { y: 2.9, z: 2.5, sy: 0.45, sx: 1.25 }),
    part(new THREE.SphereGeometry(1.25, 12, 10), '#0d0b09', { y: 1.0, z: 2.75, sy: 1.15 }),
    ...scree.map(([x, z, r]) => rock(r, '#7a756c', { x, y: r * 0.5, z, sy: 0.7 })),
  ]))
}
