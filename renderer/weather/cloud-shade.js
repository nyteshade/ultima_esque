// @ts-check

import * as THREE from 'three'
import { positionWorld, smoothstep, uniform } from 'three/tsl'
import { cloudEdge, cloudOver } from './cloud-map.js'
import { SHADOW_SOFT_EDGE } from './cloud-shadow.js'

/**
 * How dark the shadow of a cloud is, 0–1. Set it every frame: it follows the daylight,
 * and under a solid overcast no single shadow can be told from the gloom.
 */
export const cloudShadeStrength = uniform(0)

/**
 * How far, in meters across the ground, a cloud's shadow falls from the point right
 * under it, which depends on where the sun is. Set it every frame.
 */
export const cloudShadeOffset = new THREE.Vector2()

const overhead = cloudOver(positionWorld.xz.add(uniform(cloudShadeOffset))).a

/**
 * How much sunlight reaches a point on the ground, 0–1: a multiplier for a material's
 * color. Each cloud in the sky throws its own shadow, which crosses the land as the cloud
 * drifts. `cloudShadowLight` in `cloud-shadow.js` is the same in plain arithmetic.
 */
export const cloudShade = smoothstep(cloudEdge, cloudEdge.add(SHADOW_SOFT_EDGE), overhead)
  .mul(cloudShadeStrength).oneMinus()
