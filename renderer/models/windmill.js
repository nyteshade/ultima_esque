// @ts-check

import * as THREE from 'three'
import { model, part } from './paint.js'

/** Height of the windshaft the sails turn on, in meters. */
export const SHAFT_HEIGHT = 7.2

/** How far in front of the tower's middle the sails turn, in meters. */
export const SHAFT_REACH = 1.9

/**
 * Builds the body of a tower mill: a tapering stone tower with a door and a boat-shaped
 * wooden cap. The sails are separate, so they can turn.
 *
 * @returns {THREE.BufferGeometry} The tower, standing on y = 0 with its sails facing +z.
 */
export function buildMillTower() {
  return model([
    part(new THREE.CylinderGeometry(1.5, 2.3, 7, 14), '#c9c1ab', {
      y: 3.5, surface: 'masonry', swap: true, repeat: 4,
    }),
    part(new THREE.ConeGeometry(1.75, 1.9, 14), '#5d4630', { y: 7.95, surface: 'wood' }),
    part(new THREE.BoxGeometry(0.9, 1.9, 0.2), '#4a3526', { y: 0.95, z: 2.2, surface: 'wood' }),
    part(new THREE.BoxGeometry(0.6, 0.7, 0.15), '#20262c', { y: 4.4, z: 1.82 }),
    part(new THREE.CylinderGeometry(0.16, 0.16, 1.4, 8), '#4a3526', {
      y: SHAFT_HEIGHT, z: SHAFT_REACH - 0.6, rx: Math.PI / 2,
    }),
  ])
}

/**
 * Builds a mill's four sails: a stock with a lattice of cloth-covered frame along each
 * arm. They turn about the origin, in the plane facing +z.
 *
 * @returns {THREE.BufferGeometry} The sails.
 */
export function buildMillSails() {
  const arms = [0, 1, 2, 3].flatMap((arm) => {
    const turn = arm * Math.PI / 2
    const along = (/** @type {number} */ reach, /** @type {number} */ aside) => ({
      x: Math.cos(turn) * reach - Math.sin(turn) * aside,
      y: Math.sin(turn) * reach + Math.cos(turn) * aside,
      rz: turn,
    })

    return [
      part(new THREE.BoxGeometry(5.6, 0.14, 0.12), '#5d4630', { ...along(2.8, 0) }),
      part(new THREE.BoxGeometry(4.2, 0.95, 0.04), '#e6dfcf', { ...along(3.4, 0.55), z: 0.02 }),
    ]
  })

  return model([
    ...arms,
    part(new THREE.CylinderGeometry(0.28, 0.28, 0.3, 8), '#4a3526', { rx: Math.PI / 2 }),
  ])
}
