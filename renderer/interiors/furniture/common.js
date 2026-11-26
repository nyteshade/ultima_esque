// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/**
 * @typedef {object} Item
 * @property {THREE.BufferGeometry[]} parts - Painted parts, placed in the room.
 * @property {{ x: number, z: number, hw: number, hd: number, h?: number }} [collider] -
 *   Floor area the avatar can't walk through: a center and half sizes, in meters. `h` is
 *   its height, given for things tall enough to block the camera.
 * @property {{ x: number, y: number, z: number }} [lamp] - Where the item's lamp hangs,
 *   for things that light the street at night.
 * @property {{ x: number, z: number, hw: number, hd: number }} [paved] - Ground the item
 *   covers, where nothing grows.
 * @property {THREE.BufferGeometry} [foliage] - Leaf cards belonging to the item, drawn
 *   with the foliage material.
 * @property {{ x: number, y: number, z: number }} [smoke] - Where smoke leaves the item,
 *   for things with a chimney.
 * @property {import('../interior.js').Door} [door] - A door on the item that leads
 *   somewhere.
 * @property {{ x: number, y: number, z: number, color: string, power: number }} [light] -
 *   A point light the item gives off.
 * @property {{ x: number, z: number, turn: number, palette?: object, seat?: number,
 *   bed?: { x: number, z: number }, hours?: [number, number], trade?: string }} [person] -
 *   Someone who stands here, facing `turn`, in radians, with what `person` in
 *   `./person.js` was told of how they keep their day.
 * @property {import('../labelled.js').Made} [made] - Which builder made the item and what
 *   it was called with. Every item a plan gets from `../furniture.js` or
 *   `../yard-items.js` has it.
 */

export const WOOD = '#7a5a3a'
export const DARK_WOOD = '#4f3a26'
export const STONE = '#9a958b'

/**
 * @param {number} w - Width, in meters.
 * @param {number} h - Height, in meters.
 * @param {number} d - Depth, in meters.
 * @param {string} color - Color.
 * @param {import('../../models/paint.js').Placement} at - Placement.
 * @returns {THREE.BufferGeometry} A painted box.
 */
export const box = (w, h, d, color, at) => part(new THREE.BoxGeometry(w, h, d), color, at)
