// @ts-check

import * as THREE from 'three'
import { mulberry32 } from '/shared/rng.mjs'
import { buildBladeClump } from '../grass/blade-clump.js'
import { placeSide } from './place-side.js'

/** Clumps of grass per square meter of open ground in a yard. */
const DENSITY = 1.6

/**
 * Grows grass over the open ground of a walled place, leaving paths and buildings bare.
 *
 * @param {number} halfW - Half the place's width, in meters.
 * @param {number} halfD - Half the place's depth, in meters.
 * @param {(x: number, z: number) => boolean} bare - True where nothing should grow.
 * @param {string} color - Color of the ground the grass grows from.
 * @returns {THREE.InstancedMesh} The grass.
 */
export function growYardGrass(halfW, halfD, bare, color) {
  // The clumps are counted over the whole ground.
  placeSide(halfW, 'Half a yard\'s width')
  placeSide(halfD, 'Half a yard\'s depth')

  const rng = mulberry32(Math.round(halfW * 31 + halfD * 17))
  const wanted = Math.round(halfW * halfD * 4 * DENSITY)
  const mesh = new THREE.InstancedMesh(
    buildBladeClump(),
    new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.85 }),
    wanted,
  )
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const turn = new THREE.Quaternion()
  const scale = new THREE.Vector3()
  const up = new THREE.Vector3(0, 1, 0)
  const base = new THREE.Color(color).lerp(new THREE.Color('#86b548'), 0.35)
  const tint = new THREE.Color()
  let grown = 0

  for (let i = 0; i < wanted; i++) {
    const x = (rng() * 2 - 1) * (halfW - 1.5)
    const z = (rng() * 2 - 1) * (halfD - 1.5)
    const size = 0.6 + rng() * 0.6
    const bright = 0.85 + rng() * 0.3

    if (bare(x, z)) {
      continue
    }

    position.set(x, 0, z)
    turn.setFromAxisAngle(up, rng() * Math.PI * 2)
    scale.setScalar(size)
    mesh.setMatrixAt(grown, matrix.compose(position, turn, scale))
    mesh.setColorAt(grown, tint.copy(base).multiplyScalar(bright))
    grown++
  }

  mesh.count = grown
  mesh.receiveShadow = true
  mesh.frustumCulled = false

  return mesh
}
