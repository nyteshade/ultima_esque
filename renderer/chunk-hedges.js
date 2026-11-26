// @ts-check

import * as THREE from 'three'
import { hashInts } from '/shared/rng.mjs'
import { hedgeRuns } from './hedge-runs.js'

/** How long one stretch of hedge is: a tile. */
const TILE_SPAN = 1

/** Shared look of every hedge. */
const hedgeMaterial = new THREE.MeshStandardMaterial({
  color: '#3f6a34',
  roughness: 1,
  vertexColors: true,
  flatShading: true,
})

/** One stretch of hedge, a meter thick and a tile long, lying along x with its foot at y = 0. */
let stretch = /** @type {THREE.BufferGeometry | null} */ (null)

/**
 * Builds the hedges that divide the fields inside one chunk.
 *
 * Where they run is decided by `hedgesAt`, which collision uses too.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @returns {THREE.InstancedMesh | null} The hedges, positioned relative to the chunk's
 *   corner in meters, or `null` if the chunk has no fields.
 */
export function buildChunkHedges(manifest, sampler, cx, cy) {
  const runs = hedgeRuns(manifest, sampler, cx, cy)

  if (runs.length === 0) {
    return null
  }

  if (!stretch) {
    stretch = new THREE.BoxGeometry(TILE_SPAN, 1, 1, 10, 4, 4)

    const position = stretch.getAttribute('position')
    const shades = new Float32Array(position.count * 3)

    // Rough the box up so the hedge reads as clipped growth and not a painted wall: the
    // top is rounded over, every point is pushed in or out a little, and the leaf color
    // is mottled light and dark. Each point's share is fixed by where it is, so points
    // that coincide move together and the ends of one stretch meet the next.
    for (let i = 0; i < position.count; i++) {
      const x = position.getX(i)
      const y = position.getY(i)
      const z = position.getZ(i)
      const key = hashInts(Math.round(x * 40), Math.round(y * 40), Math.round(z * 40))
        / 4294967296 - 0.5
      const end = Math.abs(x) > 0.49 ? 0 : 1
      const crown = y > 0.2 ? 1 - 0.45 * ((y - 0.2) / 0.3) ** 2 : 1
      const shade = 0.78 + 0.5 * (hashInts(Math.round(x * 40), Math.round(z * 40), 77) / 4294967296)
        - (y < -0.2 ? 0.22 : 0)

      position.setY(i, y + 0.5 + key * 0.16 * (y > 0 ? 1 : 0))
      position.setZ(i, z * crown * (1 + key * 0.4 * end))
      shades.set([shade * 0.92, shade, shade * 0.85], i * 3)
    }

    stretch.setAttribute('color', new THREE.BufferAttribute(shades, 3))
    stretch.computeVertexNormals()
  }

  const mesh = new THREE.InstancedMesh(stretch, hedgeMaterial, runs.length)
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const turn = new THREE.Quaternion()
  const up = new THREE.Vector3(0, 1, 0)
  const size = new THREE.Vector3()
  const tint = new THREE.Color()

  runs.forEach((run, index) => {
    position.set(run.x, run.y, run.z)
    turn.setFromAxisAngle(up, run.turn)
    size.set(run.length, run.tall, run.thick)
    mesh.setMatrixAt(index, matrix.compose(position, turn, size))
    mesh.setColorAt(index, tint.setScalar(run.shade))
  })

  mesh.castShadow = true
  mesh.receiveShadow = true
  mesh.computeBoundingSphere()

  return mesh
}
