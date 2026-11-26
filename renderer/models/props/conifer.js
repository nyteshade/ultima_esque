// @ts-check

import * as THREE from 'three'
import { bough, createFoliageBuilder } from '../foliage.js'
import { model, part } from '../paint.js'

/**
 * A conifer: a trunk with tiers of needle boughs that droop and shorten toward the top.
 *
 * @param {number} height - Total height, in meters.
 * @param {number} width - Reach of the lowest boughs, in meters.
 * @param {string[]} greens - Needle colors, lowest tier first. Used in turn.
 * @param {{ tiers?: number, snow?: string }} [look] - Tier count, and a snow color to
 *   dust the upper side of every bough with.
 * @returns {{ geometry: THREE.BufferGeometry, foliage: THREE.BufferGeometry }} The trunk
 *   and the needles.
 */
export function conifer(height, width, greens, look = {}) {
  const tiers = look.tiers ?? 7
  const bare = height * 0.16
  const builder = createFoliageBuilder()

  for (let tier = 0; tier < tiers; tier++) {
    const rise = tier / tiers
    const reach = width * (1 - rise * 0.82)
    const boughs = Math.max(4, 8 - tier)
    const droop = 0.42 - rise * 0.3
    const snowy = look.snow && tier % 2 === 1
    const color = new THREE.Color(snowy ? look.snow : greens[tier % greens.length])

    for (let b = 0; b < boughs; b++) {
      const turn = (b + tier * 0.37) / boughs * Math.PI * 2

      bough(
        builder,
        new THREE.Vector3(0, bare + (height - bare) * rise * 0.94, 0),
        new THREE.Vector3(
          Math.cos(turn) * reach * Math.cos(droop),
          -reach * Math.sin(droop),
          Math.sin(turn) * reach * Math.cos(droop),
        ),
        reach * 0.72,
        color,
      )
    }
  }

  for (const turn of [0, Math.PI / 2]) {
    bough(
      builder,
      new THREE.Vector3(0, height * 0.82, 0),
      new THREE.Vector3(Math.cos(turn) * 0.05, height * 0.2, Math.sin(turn) * 0.05),
      width * 0.42,
      new THREE.Color(greens[greens.length - 1]),
    )
  }

  return {
    geometry: model([
      part(new THREE.CylinderGeometry(0.06, 0.26, height * 0.96, 6), '#614c3b', {
        y: height * 0.48,
        surface: 'bark',
        repeat: height / 2,
      }),
    ]),
    foliage: builder.geometry(),
  }
}
