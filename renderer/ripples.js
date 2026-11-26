// @ts-check

import * as THREE from 'three'
import { positionLocal, vec3 } from 'three/tsl'
import {
  createRippleRings, RING_BAND, RING_COUNT, RING_LIFT, RING_SIDES,
} from './ripple-rings.js'
import { seaSurfaceNode } from './sea-surface-node.js'

/**
 * Creates the rings that spread over the water from anything moving in its surface.
 * Which rings there are and how each has spread is the rule in `ripple-rings.js`; this
 * draws them, each corner of each ring set on the sea's surface where it is drawn at that
 * place and moment, so a ring lies in the water at any tide and over any swell.
 *
 * @param {THREE.Scene} scene - Scene to add the rings to.
 * @param {{ widthTiles: number, heightTiles: number, tileSizeMeters: number,
 *   seaLevel: number }} manifest - The world manifest, for mean sea level and the size of
 *   the map.
 * @returns {{ emit: (x: number, z: number, size: number) => void,
 *   update: (dt: number, x: number, z: number) => void }} `emit` starts a ring at a
 *   point, in meters, that will grow to about `size` meters across. `update` spreads and
 *   fades the rings round the avatar, at `x` meters east and `z` south.
 */
export function createRipples(scene, manifest) {
  const ts = manifest.tileSizeMeters
  const shape = new THREE.RingGeometry(RING_BAND, 1, RING_SIDES)

  shape.rotateX(-Math.PI / 2)

  const material = new THREE.MeshBasicNodeMaterial({
    transparent: true,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    side: THREE.DoubleSide,
  })

  // By here a corner has been moved to its ring's place and size, so its east and south
  // are a place on the map; its height is the surface's there.
  material.positionNode = vec3(
    positionLocal.x,
    seaSurfaceNode(positionLocal.xz, manifest.widthTiles * ts, manifest.heightTiles * ts)
      .add(manifest.seaLevel * ts + RING_LIFT),
    positionLocal.z,
  )

  const mesh = new THREE.InstancedMesh(shape, material, RING_COUNT)
  const rings = createRippleRings({
    width: manifest.widthTiles * ts, depth: manifest.heightTiles * ts,
  })
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const still = new THREE.Quaternion()
  const scale = new THREE.Vector3()
  const fade = new THREE.Color()

  mesh.frustumCulled = false
  mesh.renderOrder = 2
  scene.add(mesh)

  return {
    emit: rings.emit,
    update: (dt, x, z) => {
      rings.update(dt, x, z).forEach((ring, index) => {
        position.set(ring.x, 0, ring.z)
        scale.set(ring.radius, 1, ring.radius)
        mesh.setMatrixAt(index, matrix.compose(position, still, scale))

        // The rings are added to the picture, so fading one to black makes it vanish.
        mesh.setColorAt(index, fade.setScalar(ring.glow))
      })
      mesh.instanceMatrix.needsUpdate = true

      if (mesh.instanceColor) {
        mesh.instanceColor.needsUpdate = true
      }
    },
  }
}
