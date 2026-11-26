// @ts-check

import * as THREE from 'three'
import { buildBladeClump } from './blade-clump.js'
import { buildFlowerClump } from './flower-clump.js'
import { createGrassCells, RADIUS } from './grass-cells.js'
import { COVER_KINDS, coverBounds, createGrassCover, grassCell } from './grass-cover.js'
import { createGrassMaterial } from './grass-material.js'

/**
 * Creates the ground cover that grows around the avatar and nowhere else: dense grass,
 * wildflowers scattered through it, and standing wheat on farmland.
 *
 * The ground is split into cells. Cells within range are filled and cells out of range
 * are thrown away: which, and when, is the rule in `grass-cells.js`. What grows in a
 * cell is the rule in `grass-cover.js`; it depends only on the cell's wrapped map
 * position, so the ground looks the same on every visit and matches across the wrap seam.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {THREE.Scene} scene - Scene to add the ground cover to.
 * @returns {{ update: (x: number, z: number, blowing: number, standing?: boolean) => void,
 *   stats: () => { cells: number, clumps: number } }} `update` takes the focus in meters,
 *   which doesn't need to be wrapped, how hard the wind is blowing, 0–1, and whether the
 *   avatar is standing at the focus, treading the grass down.
 */
export function createGrass(world, sampler, scene) {
  const { material, focus, wind, trodden } = createGrassMaterial(RADIUS)
  const coverOf = createGrassCover(world, sampler, (hex) => new THREE.Color(hex))
  const cell = grassCell(world.manifest)
  const places = createGrassCells(cell)
  const blades = buildBladeClump()
  const flowers = buildFlowerClump()
  // One clump per kind of ground cover, in the order of `COVER_KINDS`: a crop is drawn
  // with the clump grass is, larger.
  const clumpOf = COVER_KINDS.map((kind) => kind.flowers ? flowers : blades)
  /** @type {Map<string, THREE.Mesh[]>} */
  const cells = new Map()
  let clumps = 0

  /**
   * Fills one cell with one kind of ground cover.
   *
   * @param {number} kind - What to scatter, as its position in `COVER_KINDS`.
   * @param {number} ix - Cell column. Not wrapped.
   * @param {number} iz - Cell row. Not wrapped.
   * @returns {THREE.Mesh | null} The mesh, or `null` if none of it grows there.
   */
  const scatter = (kind, ix, iz) => {
    const cover = coverOf(kind, ix, iz)

    if (!cover) {
      return null
    }

    const shape = clumpOf[kind]
    const bounds = coverBounds(cover.low, cover.high, cell)
    const geometry = new THREE.InstancedBufferGeometry()
    const instanced = (/** @type {number[]} */ values, /** @type {number} */ size) =>
      new THREE.InstancedBufferAttribute(new Float32Array(values), size)

    geometry.setAttribute('position', shape.getAttribute('position'))
    geometry.setAttribute('normal', shape.getAttribute('normal'))
    geometry.setAttribute('color', shape.getAttribute('color'))
    geometry.setAttribute('offset', instanced(cover.offsets, 3))
    geometry.setAttribute('shape', instanced(cover.shapes, 2))
    geometry.setAttribute('tint', instanced(cover.tints, 3))
    geometry.instanceCount = cover.shapes.length / 2
    geometry.boundingSphere = new THREE.Sphere(
      new THREE.Vector3(bounds.x, bounds.y, bounds.z),
      bounds.radius,
    )

    const mesh = new THREE.Mesh(geometry, material)

    mesh.position.set(ix * cell.width, 0, iz * cell.depth)
    mesh.receiveShadow = true

    return mesh
  }
  const countOf = (/** @type {THREE.Mesh} */ mesh) =>
    /** @type {THREE.InstancedBufferGeometry} */ (mesh.geometry).instanceCount

  return {
    stats: () => ({ cells: cells.size, clumps }),
    update: (x, z, blowing, standing = true) => {
      wind.value = blowing
      trodden.value = standing ? 1 : 0
      focus.set(x, z)

      const { dropped, built } = places.step(x, z)

      for (const { key } of dropped) {
        for (const mesh of cells.get(key) ?? []) {
          clumps -= countOf(mesh)
          scene.remove(mesh)
          mesh.geometry.dispose()
        }

        cells.delete(key)
      }

      for (const { key, ix, iz } of built) {
        const meshes = COVER_KINDS.flatMap((_, kind) => scatter(kind, ix, iz) ?? [])

        cells.set(key, meshes)

        for (const mesh of meshes) {
          clumps += countOf(mesh)
          scene.add(mesh)
        }
      }
    },
  }
}
