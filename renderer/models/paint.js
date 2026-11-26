// @ts-check

import * as THREE from 'three'
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js'
import { hashInts } from '/shared/rng.mjs'
import { atlasU, createModelAtlas } from '../textures/model-atlas.js'

/**
 * @typedef {object} Placement
 * @property {number} [x] - Offset along x, in meters.
 * @property {number} [y] - Offset along y, in meters.
 * @property {number} [z] - Offset along z, in meters.
 * @property {number} [rx] - Rotation about x, in radians.
 * @property {number} [ry] - Rotation about y, in radians.
 * @property {number} [rz] - Rotation about z, in radians.
 * @property {number} [sx] - Scale along x.
 * @property {number} [sy] - Scale along y.
 * @property {number} [sz] - Scale along z.
 * @property {number} [rough] - How far to push vertices in and out, as a share of size.
 * @property {'bark' | 'leaf' | 'stone' | 'plain' | 'wood' | 'masonry'} [surface] - Which
 *   surface texture the part gets. Defaults to `plain`, which is untextured.
 * @property {boolean} [swap] - True to run the surface texture's repeating direction
 *   across the part instead of up it: along a wall, a beam or a table top.
 * @property {number} [repeat] - How many times the surface texture repeats along the
 *   part. Defaults to 1.
 * @property {number} [shade] - How much darker the part's underside is than its top, 0–1.
 *   It stands in for the light a crown or rock blocks from itself.
 */

/**
 * Turns a primitive into one painted, placed part of a model.
 *
 * @param {THREE.BufferGeometry} geometry - The primitive. It is consumed.
 * @param {string} hex - The part's color.
 * @param {Placement} [placement] - Where the part sits within the model.
 * @returns {THREE.BufferGeometry} A non-indexed geometry with a `color` attribute.
 */
export function part(geometry, hex, placement = {}) {
  const flat = geometry.index ? geometry.toNonIndexed() : geometry
  const position = flat.getAttribute('position')
  const color = new THREE.Color(hex)
  const colors = new Float32Array(position.count * 3)

  if (placement.rough) {
    const point = new THREE.Vector3()

    for (let i = 0; i < position.count; i++) {
      point.fromBufferAttribute(position, i)

      const key = hashInts(
        Math.round(point.x * 1000),
        Math.round(point.y * 1000),
        Math.round(point.z * 1000),
      )

      point.multiplyScalar(1 + placement.rough * (key / 2147483648 - 1))
      position.setXYZ(i, point.x, point.y, point.z)
    }
  }

  flat.computeBoundingBox()

  const box = /** @type {THREE.Box3} */ (flat.boundingBox)
  const tall = Math.max(1e-6, box.max.y - box.min.y)
  const shade = placement.shade ?? 0

  for (let i = 0; i < position.count; i++) {
    const light = 1 - shade * (1 - (position.getY(i) - box.min.y) / tall)

    colors[i * 3] = color.r * light
    colors[i * 3 + 1] = color.g * light
    colors[i * 3 + 2] = color.b * light
  }

  const uv = flat.getAttribute('uv')
  const uvs = new Float32Array(position.count * 2)

  for (let i = 0; i < position.count; i++) {
    const across = uv ? uv.getX(i) : 0.5
    const up = uv ? uv.getY(i) : 0.5

    uvs[i * 2] = atlasU(placement.surface ?? 'plain', placement.swap ? up : across)
    uvs[i * 2 + 1] = (placement.swap ? across : up) * (placement.repeat ?? 1)
  }

  flat.setAttribute('uv', new THREE.BufferAttribute(uvs, 2))
  flat.setAttribute('color', new THREE.BufferAttribute(colors, 3))
  flat.applyMatrix4(new THREE.Matrix4().compose(
    new THREE.Vector3(placement.x ?? 0, placement.y ?? 0, placement.z ?? 0),
    new THREE.Quaternion().setFromEuler(
      new THREE.Euler(placement.rx ?? 0, placement.ry ?? 0, placement.rz ?? 0),
    ),
    new THREE.Vector3(placement.sx ?? 1, placement.sy ?? 1, placement.sz ?? 1),
  ))

  return flat
}

/**
 * Joins painted parts into one model with faceted normals.
 *
 * @param {THREE.BufferGeometry[]} parts - Parts made by `part`.
 * @returns {THREE.BufferGeometry} One geometry, with its base at y = 0.
 */
export function model(parts) {
  const merged = mergeGeometries(parts)

  merged.computeVertexNormals()
  merged.computeBoundingSphere()

  return merged
}

const atlas = createModelAtlas()

/** Shared material for every vertex-colored model. */
export const modelMaterial = new THREE.MeshStandardMaterial({
  vertexColors: true,
  map: atlas,
  bumpMap: atlas,
  bumpScale: 2.5,
  roughness: 0.9,
  metalness: 0,
})
