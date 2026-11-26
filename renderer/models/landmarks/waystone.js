// @ts-check

import * as THREE from 'three'
import { model, part } from '../paint.js'

/**
 * A waystone: a bright upright ring on a stone plinth. A marker only; it doesn't
 * transport anyone.
 *
 * @returns {import('three').BufferGeometry} The model.
 */
export function waystone() {
  return model([
    part(new THREE.CylinderGeometry(1.5, 1.8, 0.5, 8), '#8e8a82', { y: 0.25 }),
    part(new THREE.TorusGeometry(2.1, 0.22, 6, 20), '#7fe9ff', { y: 2.9 }),
    part(new THREE.TorusGeometry(1.5, 0.08, 5, 16), '#d7fbff', { y: 2.9 }),
  ])
}
