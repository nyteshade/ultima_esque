// @ts-check

import * as THREE from 'three'
import { model, part } from '../paint.js'

/**
 * A shrine: a ring of pillars on a round dais, around a pale obelisk.
 *
 * @returns {import('three').BufferGeometry} The model.
 */
export function shrine() {
  const stone = '#d9d6cc'
  const pillars = Array.from({ length: 6 }, (_, i) => {
    const turn = i / 6 * Math.PI * 2

    return part(new THREE.CylinderGeometry(0.28, 0.32, 4.2, 12), stone, {
      x: Math.cos(turn) * 2.6,
      y: 2.5,
      z: Math.sin(turn) * 2.6,
      surface: 'stone',
    })
  })

  return model([
    part(new THREE.CylinderGeometry(3.4, 3.7, 0.5, 24), '#bdb9ad', { y: 0.25, surface: 'masonry', repeat: 5 }),
    part(new THREE.CylinderGeometry(4.2, 4.4, 0.24, 24), '#a9a599', { y: 0.12, surface: 'stone' }),
    part(new THREE.CylinderGeometry(2.95, 2.95, 0.34, 24, 1, true), stone, { y: 4.62, surface: 'masonry', repeat: 5 }),
    ...pillars,
    part(new THREE.TorusGeometry(2.6, 0.26, 6, 18), stone, { y: 4.75, rx: Math.PI / 2 }),
    part(new THREE.ConeGeometry(0.5, 5.5, 4), '#f1e9c9', { y: 3.2, ry: Math.PI / 4 }),
  ])
}
