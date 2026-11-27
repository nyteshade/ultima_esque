// @ts-check

import * as THREE from 'three'
import { propChunkOf } from '/shared/prop-chunk-of.mjs'
import { decodePropRecord } from '/shared/prop-record.mjs'
import { foliageMaterial } from './models/foliage.js'
import { modelMaterial } from './models/paint.js'
import {
  isEvergreen, leafTint, LEAF_SHADOW_FROM, propInstance, SOLID_SHADOW_FROM,
} from './prop-instances.js'

/**
 * Builds the props of one chunk: one instanced mesh per model, plus one more for the
 * model's foliage if it has any, so every copy of a model in the chunk draws in one or
 * two calls. Each copy has its own rotation, size and tint.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {import('./models/props/index.js').PropModel[]} models - Model per model number.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @returns {THREE.Group} Meshes positioned relative to the chunk's corner, in meters.
 */
export function buildChunkProps(world, sampler, models, cx, cy) {
  const { propRecordBytes } = world.manifest
  const entry = propChunkOf(world.manifest, cx, cy)
  const view = new DataView(world.props, entry.offset, entry.count * propRecordBytes)
  /** @type {import('/shared/prop-record.mjs').PropRecord[][]} */
  const byModel = models.map(() => [])
  const group = new THREE.Group()
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const rotation = new THREE.Quaternion()
  const scale = new THREE.Vector3()
  const up = new THREE.Vector3(0, 1, 0)
  const tint = new THREE.Color()
  const snow = world.manifest.terrains.findIndex((/** @type {any} */ t) => t.id === 'snow')

  for (let i = 0; i < entry.count; i++) {
    const record = decodePropRecord(view, i * propRecordBytes)

    byModel[record.model].push(record)
  }

  byModel.forEach((records, model) => {
    if (records.length === 0) {
      return
    }

    const { geometry, foliage } = models[model]
    const mesh = new THREE.InstancedMesh(geometry, modelMaterial, records.length)

    records.forEach((record, i) => {
      const leafy = Boolean(foliage)
      const placed = propInstance(world.manifest, sampler, snow, cx, cy, record, leafy)

      position.set(placed.x, placed.y, placed.z)
      rotation.setFromAxisAngle(up, placed.turn)
      scale.setScalar(placed.scale)
      mesh.setMatrixAt(i, matrix.compose(position, rotation, scale))
      mesh.setColorAt(i, tint.setRGB(placed.red, placed.green, placed.blue))
    })

    mesh.instanceMatrix.needsUpdate = true
    mesh.computeBoundingSphere()
    mesh.castShadow =
      /** @type {THREE.Sphere} */ (geometry.boundingSphere).radius > SOLID_SHADOW_FROM
    mesh.receiveShadow = true

    if (foliage) {
      const leaves = new THREE.InstancedMesh(foliage, foliageMaterial, records.length)

      const evergreen = isEvergreen(world.manifest.models[model])

      leaves.instanceMatrix = mesh.instanceMatrix

      records.forEach((record, i) => {
        const [red, green, blue] = leafTint(record, evergreen)

        leaves.setColorAt(i, tint.setRGB(red, green, blue))
      })
      leaves.computeBoundingSphere()
      leaves.castShadow =
        /** @type {THREE.Sphere} */ (foliage.boundingSphere).radius > LEAF_SHADOW_FROM
      leaves.receiveShadow = true
      group.add(leaves)
    }

    group.add(mesh)
  })

  return group
}
