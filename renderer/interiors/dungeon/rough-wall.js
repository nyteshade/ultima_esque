// @ts-check

import * as THREE from 'three'
import { hashInts } from '/shared/rng.mjs'
import { part } from '../../models/paint.js'

/**
 * Builds one block of cave wall: a box whose faces have been pushed in and out into
 * rough rock.
 *
 * How far a point moves depends only on where it is, so the faces of two blocks that
 * meet are pushed the same way and no gap opens between them.
 *
 * @param {number} x - Center, in meters.
 * @param {number} z - Center, in meters.
 * @param {number} side - Side of the block, in meters.
 * @param {number} height - Height of the block, in meters.
 * @param {string} color - Rock color.
 * @returns {THREE.BufferGeometry} One painted part.
 */
export function roughWall(x, z, side, height, color) {
  const block = part(new THREE.BoxGeometry(side, height, side, 4, 4, 4), color, {
    x, y: height / 2, z, surface: 'stone', repeat: side / 3,
  })
  const position = block.getAttribute('position')
  const push = (/** @type {number} */ a, /** @type {number} */ b, /** @type {number} */ c) =>
    hashInts(Math.round(a * 8), Math.round(b * 8), Math.round(c * 8)) / 4294967296 - 0.5

  for (let i = 0; i < position.count; i++) {
    const px = position.getX(i)
    const py = position.getY(i)
    const pz = position.getZ(i)
    const held = py < 0.01 ? 0.25 : 1

    position.setXYZ(
      i,
      px + push(px, py, pz) * 0.9 * held,
      py < 0.01 || py > height - 0.01 ? py : py + push(pz, px, py) * 0.5,
      pz + push(pz, py, px) * 0.9 * held,
    )
  }

  block.computeVertexNormals()

  return block
}
