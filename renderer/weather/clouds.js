// @ts-check

import * as THREE from 'three'
import { attribute, positionWorld, smoothstep, uniform } from 'three/tsl'
import {
  CLOUD_HEIGHT, CLOUD_RADIUS, CLOUD_SOFT_EDGE, CLOUD_UNDERSIDE_DARK, CLOUD_UNDERSIDE_FROM,
  CLOUD_UNDERSIDE_FULL, cloudEdgeFor, cloudLayerHeight, cloudRimAlpha, cloudTint,
} from './cloud-look.js'
import { cloudClock, cloudEdge, cloudOver } from './cloud-map.js'

export { CLOUD_HEIGHT }

/**
 * Creates the cloud layer: a wide disc high overhead that follows the camera, showing
 * clouds that drift with the wind and thin to nothing at the disc's rim, so it has no
 * visible edge. A clear day has a few separate clouds with gray undersides; as the
 * weather closes in they grow and join into a sheet. The clouds are pinned to the
 * world, so flying under them moves you past them.
 *
 * @returns {{ mesh: THREE.Mesh, update: (camera: THREE.Camera, seaHeight: number,
 *   seconds: number, cover: number, gray: number, light: number) => void }} The layer.
 *   `seaHeight` is the height of mean sea level in the scene drawn, in meters, which the
 *   layer hangs `CLOUD_HEIGHT` above. `cover` is how much
 *   sky the clouds hide, 0–1, `gray` darkens them toward rain cloud, 0–1, and `light` is
 *   how much daylight falls on them, 0–1.
 */
export function createClouds() {
  const radius = CLOUD_RADIUS
  const geometry = new THREE.CircleGeometry(radius, 48)
  const position = geometry.getAttribute('position')
  const colors = new Float32Array(position.count * 4)

  for (let i = 0; i < position.count; i++) {
    const rim = Math.hypot(position.getX(i), position.getY(i)) / radius

    colors.set([1, 1, 1, cloudRimAlpha(rim)], i * 4)
  }

  geometry.setAttribute('color', new THREE.BufferAttribute(colors, 4))
  geometry.rotateX(Math.PI / 2)

  const tint = new THREE.Color()
  const edge = cloudEdge
  const cloud = cloudOver(positionWorld.xz)

  // Cloud shows where it is thicker than `edge`. Seen from below, the thick middle of a
  // cloud is gray and its thin rim is bright. `cloudOpacity` and `cloudUnderside` in
  // `cloud-look.js` are the same in plain arithmetic.
  const depth = smoothstep(
    edge.add(CLOUD_UNDERSIDE_FROM), edge.add(CLOUD_UNDERSIDE_FULL), cloud.a,
  )
  const material = new THREE.MeshBasicNodeMaterial({
    transparent: true,
    depthWrite: false,
    fog: false,
    side: THREE.DoubleSide,
  })

  material.colorNode = cloud.rgb.mul(uniform(tint)).mul(depth.mul(CLOUD_UNDERSIDE_DARK).oneMinus())
  material.opacityNode = smoothstep(edge, edge.add(CLOUD_SOFT_EDGE), cloud.a)
    .mul(attribute('color', 'vec4').a)

  const mesh = new THREE.Mesh(geometry, material)

  mesh.renderOrder = -1

  return {
    mesh,
    update: (camera, seaHeight, seconds, cover, gray, light) => {
      mesh.position.set(camera.position.x, cloudLayerHeight(seaHeight), camera.position.z)
      cloudEdge.value = cloudEdgeFor(cover)
      cloudClock.value = seconds
      cloudTint(gray, light, tint)
    },
  }
}
