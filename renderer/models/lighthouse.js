// @ts-check

import * as THREE from 'three'
import { model, part } from './paint.js'

/** Height of the lamp above the ground, in meters. */
export const LAMP_HEIGHT = 13.2

/**
 * Builds a lighthouse: a tall tapering tower, whitewashed with a red band, with a railed
 * gallery and a capped lamp room on top. The lamp itself is separate, so it can light up.
 *
 * @returns {THREE.BufferGeometry} The tower, standing on y = 0.
 */
export function buildLighthouse() {
  return model([
    part(new THREE.CylinderGeometry(2.6, 2.9, 0.8, 14), '#8f8a80', { y: 0.4, surface: 'stone' }),
    part(new THREE.CylinderGeometry(1.5, 2.2, 5, 14), '#e9e6de', { y: 3.3, surface: 'masonry', swap: true }),
    part(new THREE.CylinderGeometry(1.25, 1.5, 2.4, 14), '#b5352a', { y: 7, surface: 'masonry', swap: true }),
    part(new THREE.CylinderGeometry(1.0, 1.25, 3.4, 14), '#e9e6de', { y: 9.9, surface: 'masonry', swap: true }),
    part(new THREE.CylinderGeometry(1.7, 1.7, 0.18, 14), '#3a3632', { y: 11.7 }),
    part(new THREE.TorusGeometry(1.65, 0.04, 5, 18), '#3a3632', { y: 12.6, rx: Math.PI / 2 }),
    part(new THREE.CylinderGeometry(0.95, 0.95, 0.2, 12), '#3a3632', { y: 14.3 }),
    part(new THREE.ConeGeometry(1.1, 1.1, 12), '#b5352a', { y: 14.95 }),
    part(new THREE.BoxGeometry(0.8, 1.8, 0.2), '#4a3526', { y: 1.7, z: 2.05, surface: 'wood' }),
  ])
}

/**
 * Builds the two beams a lighthouse sweeps round at night: long thin cones of light
 * pointing opposite ways from the lamp.
 *
 * @returns {THREE.BufferGeometry} The beams, turning about the origin in the level plane.
 */
export function buildBeams() {
  const reach = 90
  const cone = new THREE.ConeGeometry(4.5, reach, 10, 1, true)

  // A cone points up its y axis with its tip at the top. Lay it over so the tip is at
  // the lamp and it widens outward.
  cone.rotateZ(Math.PI / 2)
  cone.translate(reach / 2, 0, 0)

  const other = cone.clone()

  other.rotateY(Math.PI)

  const merged = new THREE.BufferGeometry()
  const a = cone.getAttribute('position')
  const b = other.getAttribute('position')
  const position = new Float32Array((a.count + b.count) * 3)
  const index = []

  position.set(/** @type {Float32Array} */ (a.array), 0)
  position.set(/** @type {Float32Array} */ (b.array), a.count * 3)

  for (const [geometry, offset] of /** @type {[THREE.BufferGeometry, number][]} */ ([
    [cone, 0], [other, a.count],
  ])) {
    const source = /** @type {THREE.BufferAttribute} */ (geometry.getIndex())

    for (let i = 0; i < source.count; i++) {
      index.push(source.getX(i) + offset)
    }
  }

  merged.setAttribute('position', new THREE.BufferAttribute(position, 3))
  merged.setIndex(index)

  return merged
}
