// @ts-check

import * as THREE from 'three'
import { propChunkOf } from '/shared/prop-chunk-of.mjs'
import { decodePropRecord } from '/shared/prop-record.mjs'
import { farStandIn, standInFor } from './far-stand-ins.js'

/** Plain material for trees seen from far away. */
const farMaterial = new THREE.MeshStandardMaterial({ roughness: 1, metalness: 0 })

/** A conifer from far away: a cone. Its base is at y = 0 and it is one meter tall. */
const spire = new THREE.ConeGeometry(0.3, 1, 6)

/** A broadleaf tree from far away: a ball on a short trunk's worth of air. */
const ball = new THREE.IcosahedronGeometry(0.42, 0)

spire.translate(0, 0.55, 0)
ball.translate(0, 0.66, 0)

/** The shape each kind of stand-in is drawn with. */
const SHAPES = { spire, ball }

/**
 * Builds stand-ins for one chunk's trees, for when the chunk is too far away to be worth
 * drawing leaf by leaf: a cone for each conifer and a ball for each broadleaf tree, in
 * the tree's place and at its size. From a distance they read as the same woodland.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @returns {THREE.Group} Meshes positioned relative to the chunk's corner, in meters.
 */
export function buildChunkFarProps(world, sampler, cx, cy) {
  const { propRecordBytes, models } = world.manifest
  const entry = propChunkOf(world.manifest, cx, cy)
  const view = new DataView(world.props, entry.offset, entry.count * propRecordBytes)
  const kinds = models.map(standInFor)
  /** @type {Map<THREE.BufferGeometry, any[]>} */
  const byShape = new Map([[spire, []], [ball, []]])
  const group = new THREE.Group()
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const still = new THREE.Quaternion()
  const scale = new THREE.Vector3()
  const tint = new THREE.Color()

  for (let i = 0; i < entry.count; i++) {
    const record = decodePropRecord(view, i * propRecordBytes)
    const kind = kinds[record.model]

    if (kind) {
      /** @type {any[]} */ (byShape.get(SHAPES[kind.shape])).push({ record, kind })
    }
  }

  for (const [shape, trees] of byShape) {
    if (trees.length === 0) {
      continue
    }

    const mesh = new THREE.InstancedMesh(shape, farMaterial, trees.length)

    trees.forEach(({ record, kind }, i) => {
      const tree = farStandIn(world.manifest, sampler, cx, cy, record, kind)

      position.set(tree.x, tree.y, tree.z)
      scale.set(tree.size, tree.size, tree.size)
      mesh.setMatrixAt(i, matrix.compose(position, still, scale))
      mesh.setColorAt(i, tint.set(tree.color).multiplyScalar(tree.tint))
    })

    mesh.computeBoundingSphere()
    group.add(mesh)
  }

  return group
}
