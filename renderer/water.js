// @ts-check

import * as THREE from 'three'
import {
  color, mix, modelWorldMatrix, normalView, positionLocal, positionViewDirection,
  smoothstep, texture, time, uniform, vec2, vec3, vec4,
} from 'three/tsl'
import { FLOE_EDGES, floeSpans, FLOE_WEIGHTS } from './sea-ice.js'
import { iceCoverNode, seaRiseNode } from './sea-surface-node.js'
import {
  CLOUD_SHADE_TEXELS, createCloudShadeTexture, createWaterNormalTexture,
} from './textures/noise-textures.js'
import {
  CLEARER_STRAIGHT_DOWN, DEFAULT_COLOR, DEFAULT_OPACITY, GLANCE_POWER, ICE_COLOR, ICE_ROUGHNESS,
  OPACITY_AT_A_GLANCE, SHEEN, SKY_SHARE, snappedToGrid, surfaceState, waterGrid, waveOffset,
  waveTile,
} from './water-surface.js'
import { DOWNWIND } from './weather/cloud-map.js'
import { cloudShade } from './weather/cloud-shade.js'

/**
 * Creates the water surface: one plane at sea level that follows the camera's focus.
 *
 * The plane is see-through, and the seabed under it darkens with depth, so the water's
 * color follows the depth read from the height field. A drifting wave pattern catches
 * the sun, and a slow swell lifts and drops the whole surface, so the sea laps up and
 * down the shore. The patterns are pinned to the world and repeat a whole number of times
 * across it, so they don't slide as the plane moves and are the same a whole map on. The
 * plane moves a whole cell of its grid at a time, so its corners stay at fixed places and
 * the swell does not shimmer under them. `water-surface.js` holds the rules it follows.
 * Both faces are drawn, so the surface is still there when seen from below. Looked at
 * straight down the water is clear and shows the bed; toward the horizon it turns
 * opaque and takes the color of the sky, as real water does. Near the poles it carries
 * ice.
 *
 * @param {any} manifest - The world manifest.
 * @returns {{ mesh: THREE.Mesh, sky: THREE.Color,
 *   update: (x: number, z: number, seconds: number, rain?: number, wind?: number) => void }}
 *   The plane, the sky color it reflects (copy the current one into it each frame), and a
 *   function that moves it to a focus point, in meters, at a given time, with how hard
 *   it is raining and blowing, each 0–1. How high the surface stands is not set here: the
 *   tide and the swell are turned once a frame for everything that reads them (`tide.js`,
 *   `sea-surface-node.js`), and `sea.js` answers where the surface is.
 */
export function createWater(manifest) {
  const widthOfMap = manifest.widthTiles * manifest.tileSizeMeters
  const depthOfMap = manifest.heightTiles * manifest.tileSizeMeters
  const grid = waterGrid(widthOfMap, depthOfMap)
  const span = [grid.across * grid.cells, grid.along * grid.cells]
  const tile = [waveTile(widthOfMap), waveTile(depthOfMap)]
  const spec = manifest.terrains.find((/** @type {any} */ terrain) => terrain.id === 'water')?.water
  const geometry = new THREE.PlaneGeometry(span[0], span[1], grid.cells, grid.cells)
  const waves = createWaterNormalTexture()

  geometry.rotateX(-Math.PI / 2)
  waves.repeat.set(span[0] / tile[0], span[1] / tile[1])

  const place = modelWorldMatrix.mul(vec4(positionLocal, 1)).xz
  const sky = new THREE.Color('#bcd4e6')
  const glancing = normalView.dot(positionViewDirection).abs().oneMinus().pow(GLANCE_POWER)
  const material = new THREE.MeshStandardNodeMaterial({
    transparent: true,
    roughness: SHEEN,
    metalness: 0,
    normalMap: waves,
    normalScale: new THREE.Vector2(0.2, 0.2),
    depthWrite: false,
    side: THREE.DoubleSide,
  })
  const mesh = new THREE.Mesh(geometry, material)

  // In a strong wind the tops of the waves break white. The flecks are patches of a
  // noise map, more of them the harder it blows, streaming downwind.
  const chop = uniform(0)
  const fleckMap = createCloudShadeTexture()
  const streaming = vec2(time.mul(0.053 * DOWNWIND.x), time.mul(0.053 * DOWNWIND.z))
  // Stretched across the wind, as breaking crests are, and small enough to read as
  // crests on a river as well as on the open sea.
  const lie = vec2(
    place.x.mul(DOWNWIND.x).add(place.y.mul(DOWNWIND.z)),
    place.y.mul(DOWNWIND.x).sub(place.x.mul(DOWNWIND.z)).mul(0.45),
  )
  const flecks = texture(fleckMap, lie.div(12).sub(streaming)).r
    .mul(texture(fleckMap, lie.div(4.3).sub(streaming.mul(1.7))).r)
  // The product of the two samples averages about 0.4, so these limits whiten roughly a
  // tenth of the sea in a full gale and almost none of it in a stiff breeze.
  const whitecaps = smoothstep(chop.mul(-0.14).add(0.7), chop.mul(-0.14).add(0.78), flecks)
    .mul(chop)

  // Toward the poles the sea carries ice: scattered floes at first, then pack ice with
  // leads of open water through it. How far north or south a point is comes from where
  // it lies on the map, so the ice edge is a place and stays put. `seaIceAt` works out
  // the same thing for whoever needs to know whether a point can be stood on.
  const sheen = uniform(SHEEN)
  const icy = iceCoverNode(place.y, depthOfMap)
  const across = floeSpans(widthOfMap)
  const along = floeSpans(depthOfMap)
  // A texel of the map holds the pattern at its corner and is read at its middle, so the
  // lookup is moved half a texel to read what `seaIceAt` works out for the same point.
  const toCorner = vec2(0.5 / CLOUD_SHADE_TEXELS, -0.5 / CLOUD_SHADE_TEXELS)
  const floeMap = FLOE_WEIGHTS
    .map((weight, index) =>
      texture(fleckMap, place.div(vec2(across[index], along[index])).add(toCorner)).r.mul(weight))
    .reduce((sum, layer) => sum.add(layer))
  const edge = mix(FLOE_EDGES[0], FLOE_EDGES[1], icy)
  const floes = smoothstep(edge, edge.add(0.025), floeMap).mul(smoothstep(0, 0.05, icy))

  // The whole surface rises and falls with the tide, and the swell rides on that. Ice
  // lies still: both die away as the sea freezes over. Each corner of the grid is lifted
  // by the rise at its own place; between corners the surface is where the mesh joins
  // them, which is what `seaSurfaceAt` answers for whatever floats in it.
  material.positionNode = positionLocal
    .add(vec3(0, seaRiseNode(place, widthOfMap, depthOfMap), 0))

  material.colorNode = mix(
    mix(
      mix(color(spec?.color ?? DEFAULT_COLOR), uniform(sky), glancing.mul(SKY_SHARE)),
      vec3(0.9, 0.93, 0.95),
      whitecaps.mul(0.8).mul(floes.oneMinus()),
    ),
    vec3(...ICE_COLOR),
    floes,
  ).mul(cloudShade)
  material.opacityNode = mix(
    mix((spec?.opacity ?? DEFAULT_OPACITY) - CLEARER_STRAIGHT_DOWN, OPACITY_AT_A_GLANCE, glancing),
    1,
    floes,
  )
  material.roughnessNode = mix(sheen, ICE_ROUGHNESS, floes)

  mesh.position.y = manifest.seaLevel * manifest.tileSizeMeters
  mesh.renderOrder = 1
  mesh.receiveShadow = true

  return {
    mesh,
    sky,
    update: (x, z, seconds, rain = 0, wind = 0) => {
      const state = surfaceState(rain, wind)

      chop.value = state.chop
      material.normalScale.setScalar(state.waveStrength)
      sheen.value = state.sheen
      mesh.position.x = snappedToGrid(x, grid.across)
      mesh.position.z = snappedToGrid(z, grid.along)

      const { x: px, z: pz } = mesh.position
      const [drifted, risen] = waveOffset(px, pz, seconds, tile[0], tile[1])

      waves.offset.set(drifted, risen)
    },
  }
}
