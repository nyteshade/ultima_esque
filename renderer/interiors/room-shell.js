// @ts-check

import * as THREE from 'three'
import { part } from '../models/paint.js'
import {
  beamRows, DOOR_HEIGHT, DOOR_WIDTH, flagGrid, flagstone, glassHeight, roomWalls, sillHeight,
  WALL_THICK, windowRows,
} from './room-sizes.js'
import { FACING, windowParts } from './window.js'

export { DOOR_WIDTH, windowRows }

/**
 * Builds the shell of a room: floor, four coursed walls with a doorway in the front one,
 * windows along the side walls, and roof beams. There is no solid ceiling, so the camera
 * can look in from above.
 *
 * The room is centered on the origin with its floor at y = 0. The front wall, with the
 * door, is the one at positive z.
 *
 * @param {object} room
 * @param {number} room.w - Width along x, in meters.
 * @param {number} room.d - Depth along z, in meters.
 * @param {number} room.h - Wall height, in meters.
 * @param {string} room.wall - Wall color.
 * @param {string} room.floor - Floor color.
 * @param {boolean} [room.planks] - True for a floor of timber planks. Otherwise the
 *   floor is flagstones.
 * @returns {THREE.BufferGeometry[]} Painted parts.
 */
export function buildRoomShell({ w, d, h, wall, floor, planks }) {
  const thick = WALL_THICK
  const beams = []
  const windows = []
  const sill = sillHeight(h)

  for (const z of beamRows(d)) {
    beams.push(part(new THREE.BoxGeometry(w, 0.3, 0.3), '#4f3a26', {
      y: h, z, surface: 'wood', swap: true, repeat: w / 3,
    }))
  }

  for (const z of windowRows(d)) {
    const glass = { h: glassHeight(h) }

    windows.push(
      ...windowParts(-w / 2, sill, z, FACING.east, glass),
      ...windowParts(w / 2, sill, z, FACING.west, glass),
    )
  }

  // A stone floor is laid in flagstones, each a little different from the next.
  const flags = []

  if (!planks) {
    const tint = new THREE.Color(floor)
    const { across, down } = flagGrid(w, d)

    for (let j = 0; j < down; j++) {
      for (let i = 0; i < across; i++) {
        const flag = flagstone(i, j, w, d)

        flags.push(part(
          new THREE.BoxGeometry(flag.w, 0.04, flag.d),
          `#${tint.clone().multiplyScalar(flag.worn).getHexString()}`,
          { x: flag.x, y: 0.02, z: flag.z },
        ))
      }
    }
  }

  return [
    ...flags,
    part(new THREE.BoxGeometry(w + thick * 2, 0.2, d + thick * 2), planks ? floor : '#4a463e', {
      y: -0.1, surface: planks ? 'wood' : 'stone', repeat: planks ? d / 2.5 : 3,
    }),
    ...roomWalls(w, d, h).map((slab) => part(new THREE.BoxGeometry(slab.w, slab.h, slab.d), wall, {
      x: slab.x,
      y: slab.y,
      z: slab.z,
      surface: 'masonry',
      swap: true,
      repeat: Math.max(slab.w, slab.d) / 3,
    })),
    part(new THREE.BoxGeometry(DOOR_WIDTH, DOOR_HEIGHT, 0.1), '#f4e6c2', {
      y: DOOR_HEIGHT / 2, z: d / 2 + thick,
    }),
    ...beams,
    ...windows,
  ]
}
