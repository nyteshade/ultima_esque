// @ts-check

import * as THREE from 'three'
import { placeSide } from '../place-side.js'
import { FACING, onWall, windowParts } from '../window.js'
import { hashInts } from '/shared/rng.mjs'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * Builds a gabled roof: two slopes meeting at a ridge, and the two triangles of wall
 * under the ridge at each end. The ridge runs along the building's longer side.
 *
 * @param {number} w - Building width along x, in meters.
 * @param {number} d - Building depth along z, in meters.
 * @param {number} rise - Height of the ridge above the eaves, in meters.
 * @returns {{ slopes: THREE.BufferGeometry, gables: THREE.BufferGeometry }} Both pieces,
 *   with the eaves at y = 0.
 */
function gableRoof(w, d, rise) {
  const alongX = w >= d
  const length = (alongX ? w : d) / 2 + 0.35
  const span = (alongX ? d : w) / 2 + 0.3
  const inset = (alongX ? w : d) / 2
  /**
   * @param {number[][]} corners - Triangle corners as `[along, up, across, u, v]`.
   * @returns {THREE.BufferGeometry} The triangles.
   */
  const mesh = (corners) => {
    const geometry = new THREE.BufferGeometry()

    geometry.setAttribute('position', new THREE.Float32BufferAttribute(
      corners.flatMap(([along, up, across]) =>
        (alongX ? [along, up, across] : [across, up, -along])),
      3,
    ))
    geometry.setAttribute('uv', new THREE.Float32BufferAttribute(
      corners.flatMap(([, , , u, v]) => [u, v]),
      2,
    ))
    geometry.computeVertexNormals()

    return geometry
  }
  const slope = (/** @type {number} */ side) => {
    const low = [[-length, -0.08, side * span, 0, 0], [length, -0.08, side * span, 1, 0]]
    const high = [[length, rise, 0, 1, 1], [-length, rise, 0, 0, 1]]
    const quad = [low[0], low[1], high[0], low[0], high[0], high[1]]

    return side > 0 ? quad : quad.toReversed()
  }
  const gable = (/** @type {number} */ end) => {
    const triangle = [
      [end * inset, 0, span - 0.3, 0, 0],
      [end * inset, 0, -span + 0.3, 1, 0],
      [end * inset, rise - 0.15, 0, 0.5, 1],
    ]

    return end > 0 ? triangle : triangle.toReversed()
  }

  return {
    slopes: mesh([...slope(1), ...slope(-1)]),
    gables: mesh([...gable(1), ...gable(-1)]),
  }
}

/** Colors of the flowers grown in window boxes. */
const BLOOMS = ['#d94a5a', '#f2c94c', '#e6e6f0', '#c05ad0', '#f08a3a']

/**
 * A building seen from outside: coursed walls on a stone footing under a gabled roof
 * with a chimney, a framed door on its south face, and rows of windows on every side,
 * one row per storey. Some have corner posts and a wall plate of dark timber, some a
 * lean-to against one side and some a porch over the door.
 *
 * @param {number} x - Center x, in meters.
 * @param {number} z - Center z, in meters.
 * @param {number} w - Width along x, in meters.
 * @param {number} d - Depth along z, in meters.
 * @param {number} h - Wall height, in meters.
 * @param {{ to?: string, label?: string, wall?: string, roof?: string, timber?: boolean,
 *   flat?: boolean, sign?: string }} [look] - `to` names the place the door opens into;
 *   leave it out for a building that stays shut. `timber` builds the walls of planks
 *   instead of stone and `flat` gives it a nearly flat roof, as in dry country. `sign`
 *   hangs a painted board of that color by the door, as an inn has.
 * @returns {Item} The building.
 */
export function building(x, z, w, d, h, look = {}) {
  // Windows are counted along each wall and up each storey.
  placeSide(w, 'A building\'s width')
  placeSide(d, 'A building\'s depth')
  placeSide(h, 'A building\'s height')

  const rise = Math.min(w, d) * (look.flat ? 0.1 : 0.5)
  const wall = look.wall ?? '#d8cdb4'
  const roof = gableRoof(w, d, rise)
  const storeys = Math.max(1, Math.floor((h - 0.3) / 2.9))
  const shutters = look.timber ? undefined : '#4f6a4a'
  const face = onWall(x, 0, z + d / 2, FACING.south)
  const windows = []
  const bedded = hashInts(Math.round(x * 10), Math.round(z * 10), 191)
  const flowered = look.flat || bedded % 5 > 1 ? 0 : 1 + bedded % 3

  for (const [turn, length, fx, fz] of [
    [FACING.south, w, x, z + d / 2],
    [FACING.north, w, x, z - d / 2],
    [FACING.east, d, x + w / 2, z],
    [FACING.west, d, x - w / 2, z],
  ]) {
    const count = Math.max(1, Math.floor((length - 1.4) / 2.7))

    for (let storey = 0; storey < storeys; storey++) {
      for (let i = 0; i < count; i++) {
        const along = (i + 0.5) / count * length - length / 2

        if (turn === FACING.south && storey === 0 && Math.abs(along) < 1.5) {
          continue
        }

        windows.push(...windowParts(
          fx + along * Math.cos(turn),
          1.6 + storey * 2.9,
          fz - along * Math.sin(turn),
          turn,
          { shutters, lit: (i * 7 + storey * 3 + Math.round(fx + fz)) % 10 < 6 },
        ))

        // Some houses keep a box of flowers under each front window.
        if (turn === FACING.south && storey === 0 && flowered) {
          const bx = fx + along
          const blooms = [-0.3, -0.1, 0.1, 0.3].map((off, n) => {
            const color = BLOOMS[(n + i + flowered) % BLOOMS.length]

            return part(new THREE.IcosahedronGeometry(0.09, 0), color, {
              x: bx + off, y: 1.2, z: fz + 0.2,
            })
          })

          windows.push(
            part(new THREE.BoxGeometry(0.9, 0.16, 0.22), '#5d4630', {
              x: bx, y: 1.05, z: fz + 0.2, surface: 'wood',
            }),
            part(new THREE.BoxGeometry(0.8, 0.1, 0.16), '#4f8a3c', { x: bx, y: 1.15, z: fz + 0.2 }),
            ...blooms,
          )
        }
      }
    }
  }

  // What sets one house apart from its neighbor is decided by where it stands, so a
  // street has variety and each house is the same every time it is seen.
  const quirk = hashInts(Math.round(x * 10), Math.round(z * 10), 77)
  const roofColor = look.roof ?? '#9c4a34'
  const beam = '#4a3526'
  const lean = !look.flat && w > 5 && quirk % 5 < 2 ? (quirk % 2 === 0 ? 1 : -1) : 0
  const porch = w > 5 && (quirk >>> 3) % 3 === 0
  const framed = !look.flat && (quirk >>> 5) % 3 !== 0
  const extras = [
    part(new THREE.BoxGeometry(w + 0.16, 0.4, d + 0.16), '#7d776c', {
      x, y: 0.2, z, surface: 'stone', repeat: Math.max(w, d) / 3,
    }),
  ]

  if (lean) {
    extras.push(
      part(new THREE.BoxGeometry(1.5, h * 0.62, d * 0.6), wall, {
        x: x + lean * (w / 2 + 0.75),
        y: h * 0.31,
        z,
        surface: look.timber ? 'wood' : 'masonry',
        swap: true,
      }),
      part(new THREE.BoxGeometry(1.85, 0.1, d * 0.6 + 0.3), roofColor, {
        x: x + lean * (w / 2 + 0.8), y: h * 0.62 + 0.3, z, rz: -lean * 0.42,
      }),
    )
  }

  if (porch) {
    extras.push(
      face(2.4, 0.1, 1.4, roofColor, 0, 2.78, 0.7, { rx: 0.22 }),
      face(0.12, 2.7, 0.12, beam, -1.05, 1.35, 1.25, { surface: 'wood' }),
      face(0.12, 2.7, 0.12, beam, 1.05, 1.35, 1.25, { surface: 'wood' }),
    )
  }

  if (look.sign) {
    // A painted board hangs from an iron bracket beside the door.
    extras.push(
      face(0.06, 0.06, 1.0, '#2b2622', 1.5, 2.9, 0.5),
      face(0.7, 0.55, 0.06, look.sign, 1.5, 2.5, 0.75, { surface: 'wood' }),
      face(0.5, 0.35, 0.07, '#e6dfcf', 1.5, 2.5, 0.75),
    )
  }

  if (framed) {
    for (const [sx, sz] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) {
      extras.push(part(new THREE.BoxGeometry(0.2, h, 0.2), beam, {
        x: x + sx * (w / 2), y: h / 2, z: z + sz * (d / 2), surface: 'wood',
      }))
    }

    extras.push(part(new THREE.BoxGeometry(w + 0.1, 0.18, d + 0.1), beam, {
      x, y: h - 0.09, z, surface: 'wood', swap: true,
    }))

    if (storeys > 1) {
      extras.push(part(new THREE.BoxGeometry(w + 0.1, 0.18, d + 0.1), beam, {
        x, y: 2.95, z, surface: 'wood', swap: true,
      }))
    }
  }

  return {
    parts: [
      ...extras,
      part(new THREE.BoxGeometry(w, h, d), wall, {
        x,
        y: h / 2,
        z,
        surface: look.timber ? 'wood' : 'masonry',
        swap: true,
        repeat: Math.max(w, d) / 3,
      }),
      part(roof.slopes, look.roof ?? '#9c4a34', {
        x, y: h, z, surface: 'masonry', swap: true, repeat: Math.max(w, d) / 2,
      }),
      part(roof.gables, wall, { x, y: h, z, surface: look.timber ? 'wood' : 'stone' }),
      part(new THREE.BoxGeometry(0.8, rise + 1.2, 0.8), '#8a8378', {
        x: x + w * 0.22, y: h + (rise + 1.2) / 2, z: z - d * 0.12, surface: 'masonry', swap: true,
      }),
      face(1.3, 2.25, 0.08, look.to ? '#6b4a2e' : '#4a3a2c', 0, 1.125, 0.04, { surface: 'wood' }),
      face(0.16, 2.4, 0.2, '#4a3526', -0.73, 1.2, 0.06, { surface: 'wood' }),
      face(0.16, 2.4, 0.2, '#4a3526', 0.73, 1.2, 0.06, { surface: 'wood' }),
      face(1.78, 0.18, 0.22, '#4a3526', 0, 2.42, 0.06, { surface: 'wood', swap: true }),
      face(1.9, 0.16, 0.7, '#a59f93', 0, 0.08, 0.35, { surface: 'stone' }),
      face(0.06, 0.06, 0.08, '#2b2622', 0.45, 1.1, 0.11),
      ...windows,
    ],
    collider: { x: x + lean * 0.75, z, hw: w / 2 + Math.abs(lean) * 0.75, hd: d / 2, h: h + rise },
    smoke: { x: x + w * 0.22, y: h + rise + 1.4, z: z - d * 0.12 },
    door: look.to
      ? {
        x,
        z: z + d / 2 + 1.0,
        r: 1.7,
        to: look.to.includes('@')
          ? look.to
          : `${look.to}@${hashInts(Math.round(x * 10), Math.round(z * 10), Math.round(w * 100))}`,
        label: `enter the ${look.label ?? 'house'}`,
      }
      : undefined,
  }
}
