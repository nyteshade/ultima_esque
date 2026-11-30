// @ts-check

import * as THREE from 'three'
import {
  attribute, float, Fn, If, mix, normalWorld, positionWorld, sin, smoothstep, texture, time,
  uniform, uv, vec2, vec3,
} from 'three/tsl'
import { seaSurfaceNode } from '../sea-surface-node.js'
import {
  createCloudShadeTexture, createGroundDetailTexture, createRockTexture, createSandTexture,
  createSoilTexture,
} from '../textures/noise-textures.js'
import { TIDE_REACH } from '../tide.js'
import { cloudShade } from '../weather/cloud-shade.js'
import {
  CAUSTIC_DEPTHS, CAUSTIC_DRIFT, CAUSTIC_LINE, CAUSTIC_SHALLOWS, CAUSTIC_STRENGTH, CAUSTIC_WAYS,
  causticSpans, DAMP, FOAM_BREAKS, FOAM_COLOR, FOAM_EDGE, FOAM_HEIGHTS, FOAM_SHOWS, FOAM_STRENGTH,
  LAP, lapWave,
} from './shore.js'
import { WET_DARKER, WET_SMOOTHER } from './wet-ground.js'

/**
 * How rough the dry ground is to light, 0–1: nearly matt. three.js still takes the little
 * such a surface mirrors off its matt light and gives it a broad dim highlight, which the
 * native ground's shader does too (`native/render/src/scene/glossy.wgsl`).
 */
export const GROUND_ROUGHNESS = 0.95

/**
 * Creates the material every terrain chunk is drawn with.
 *
 * A chunk's geometry carries a color and a `surface` attribute at each vertex: how much
 * of the ground there is rock, sand and soil, with the rest grass, and how strongly it
 * glows with heat. The material lays the matching texture over each, and adds what
 * depends on the moment: foam at the tideline, the shadows of clouds, rippling light on
 * the seabed and the sheen of rain. The figures of the tideline and the seabed's light
 * are in `shore.js`; their patterns repeat a whole number of times across the map.
 *
 * @param {any} manifest - The world manifest, for the sea level and tile size.
 * @returns {{ material: THREE.Material, wetness: { value: number } }} The material, and
 *   how wet the ground is, 0–1, to be set as it rains and dries.
 */
export function createGroundMaterial(manifest) {
  const ts = manifest.tileSizeMeters
  const widthOfMap = manifest.widthTiles * ts
  const depthOfMap = manifest.heightTiles * ts
  const detail = createGroundDetailTexture()
  const material = new THREE.MeshStandardNodeMaterial({
    bumpMap: detail,
    bumpScale: 1.5,
    roughness: GROUND_ROUGHNESS,
    metalness: 0,
  })
  const made = attribute('surface', 'vec4')
  const grass = made.x.add(made.y).add(made.z).oneMinus().max(0)

  const wetness = uniform(0)

  material.emissiveNode = vec3(1, 0.32, 0.06).mul(made.w).mul(2.2)
  material.roughnessNode = wetness.mul(-WET_SMOOTHER).add(GROUND_ROUGHNESS)
  // The sea laps at the shore: foam lies from the water's edge up to where the thin edge
  // of the water has run, and the sand it has just left stays dark.
  const above = positionWorld.y.sub(manifest.seaLevel * ts)
  const along = lapWave(widthOfMap, depthOfMap)
  const lap = sin(
    time.mul(LAP.rate).add(positionWorld.x.mul(along.east)).add(positionWorld.z.mul(along.south)),
  ).mul(LAP.reach).add(LAP.mean)
  const grain = texture(detail, uv().mul(FOAM_BREAKS.repeat)).r
  // The foam starts where the drawn surface meets the ground, at this place and moment,
  // and thins up the beach to nothing where the lap has run to, torn into patches by the
  // ground's grain. Only ground near enough the sea's level to be reached is asked where
  // the surface is.
  const foam = Fn(() => {
    const lies = float(0).toVar()
    // Read before the branch: a texture cannot be read at its usual sharpness inside one.
    const grainHere = grain.toVar()

    If(above.greaterThan(FOAM_HEIGHTS[0]).and(above.lessThan(FOAM_HEIGHTS[1])), () => {
      // How far the ground stands above the water's surface here: below 0 it is under it.
      const dry = above.sub(seaSurfaceNode(positionWorld.xz, widthOfMap, depthOfMap))
      const thick = dry.div(lap).clamp(0, 1).oneMinus()
        .add(grainHere.sub(FOAM_BREAKS.mean).mul(FOAM_BREAKS.gain))

      lies.assign(
        smoothstep(FOAM_SHOWS[0], FOAM_SHOWS[1], thick)
          .mul(smoothstep(FOAM_EDGE[0], FOAM_EDGE[1], dry.negate()).oneMinus()),
      )
    })

    return lies
  })()
  // The sand stays dark up to where high water reaches.
  const damp = smoothstep(DAMP.from + TIDE_REACH, DAMP.to + TIDE_REACH, above).oneMinus()
    .mul(DAMP.strength)
  // Rock is laid on from three sides and blended by which way the surface faces, so a
  // cliff shows level strata instead of a texture smeared down it from above. As three.js's
  // `triplanarTextures`, but seen from the east the map is laid south across and height up,
  // as from the south it is east across and height up: three.js lays that side height
  // across and south up, which stood the strata of a cliff facing east or west on end.
  // native/render/src/terrain/terrain.wgsl lays it the same way.
  const rockTexture = createRockTexture()
  const rockScale = float(1 / 12.8)
  const rockFacing = normalWorld.normalize().abs()
  const rockShares = rockFacing.div(rockFacing.dot(vec3(1)))
  const rockFace = texture(rockTexture, positionWorld.zy.mul(rockScale)).r.mul(rockShares.x)
    .add(texture(rockTexture, positionWorld.zx.mul(rockScale)).r.mul(rockShares.y))
    .add(texture(rockTexture, positionWorld.xy.mul(rockScale)).r.mul(rockShares.z))
  const ground = attribute('color', 'vec3').mul(wetness.mul(-WET_DARKER).add(1)).mul(
    texture(detail, uv()).r.mul(grass)
      .add(rockFace.mul(made.x))
      .add(texture(createSandTexture(), uv()).r.mul(made.y))
      .add(texture(createSoilTexture(), uv()).r.mul(made.z)),
  )

  // Under the sea, sunlight bent by the waves plays over the bed in a moving net of
  // bright lines. It is strongest in the shallows and gone by twenty meters down.
  const below = above.negate()
  const swim = time.mul(CAUSTIC_DRIFT)
  const ripple = createCloudShadeTexture()
  const across = causticSpans(widthOfMap)
  const down = causticSpans(depthOfMap)
  const [netA, netB] = CAUSTIC_WAYS.map(([east, south], index) =>
    texture(
      ripple,
      positionWorld.xz.div(vec2(across[index], down[index]))
        .add(vec2(swim.mul(east), swim.mul(south))),
    ).r)
  const caustics = smoothstep(0, CAUSTIC_LINE, netA.sub(netB).abs()).oneMinus()
    .mul(smoothstep(CAUSTIC_SHALLOWS[0], CAUSTIC_SHALLOWS[1], below))
    .mul(smoothstep(CAUSTIC_DEPTHS[0], CAUSTIC_DEPTHS[1], below).oneMinus())

  material.colorNode = mix(
    ground.mul(damp.oneMinus()).mul(caustics.mul(CAUSTIC_STRENGTH).add(1)),
    vec3(...FOAM_COLOR),
    // Foam does not gather on soil.
    foam.mul(made.z.oneMinus()).mul(FOAM_STRENGTH),
  ).mul(cloudShade)

  return { material, wetness }
}
