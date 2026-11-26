// @ts-check

import * as THREE from 'three'
import { bough, createFoliageBuilder } from '../foliage.js'
import { model, part } from '../paint.js'

/**
 * A palm: a leaning, ringed trunk with a spray of long fronds at the top.
 *
 * @param {number} height - Total height, in meters.
 * @param {number} fronds - How many fronds.
 * @returns {{ geometry: THREE.BufferGeometry, foliage: THREE.BufferGeometry }} The trunk
 *   and the fronds.
 */
export function palm(height, fronds) {
  const builder = createFoliageBuilder()
  const segments = 5
  const lean = 0.09
  const trunk = []
  let x = 0

  for (let segment = 0; segment < segments; segment++) {
    const tilt = lean * (segment + 1)
    const length = height / segments

    trunk.push(part(new THREE.CylinderGeometry(0.16, 0.2, length * 1.04, 7), '#7b6344', {
      x: x + Math.sin(tilt) * length / 2,
      y: length * (segment + 0.5),
      rz: -tilt,
      surface: 'bark',
      repeat: 2,
    }))
    x += Math.sin(tilt) * length
  }

  for (let frond = 0; frond < fronds; frond++) {
    const turn = frond / fronds * Math.PI * 2
    const droop = frond % 2 === 0 ? 0.35 : 0.75
    const reach = height * 0.42

    bough(
      builder,
      new THREE.Vector3(x, height * 0.99, 0),
      new THREE.Vector3(
        Math.cos(turn) * reach * Math.cos(droop),
        -reach * Math.sin(droop) + reach * 0.25,
        Math.sin(turn) * reach * Math.cos(droop),
      ),
      reach * 0.55,
      new THREE.Color(frond % 2 === 0 ? '#5d9a3a' : '#4c8431'),
    )
  }

  return { geometry: model(trunk), foliage: builder.geometry() }
}
