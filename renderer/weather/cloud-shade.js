// @ts-check

import * as THREE from 'three'
import { positionWorld, smoothstep, step, uniform } from 'three/tsl'
import { CLOUD_HEIGHT } from './cloud-look.js'
import { cloudEdge, cloudOver } from './cloud-map.js'
import { SHADOW_SOFT_EDGE } from './cloud-shadow.js'

/**
 * How dark the shadow of a cloud is, 0–1. Set it every frame: it follows the daylight,
 * and under a solid overcast no single shadow can be told from the gloom.
 */
export const cloudShadeStrength = uniform(0)

/**
 * How far, in meters across the ground, a cloud's shadow falls from the point right under
 * the cloud for each meter the cloud stands above the point, which depends on where the
 * sun is (`cloudShadowReach` of `cloud-shadow.js`). Set it every frame.
 */
export const cloudShadeReach = new THREE.Vector2()

/**
 * How high the cloud layer hangs in the scene being drawn, in meters
 * (`cloudLayerHeight` of `cloud-look.js`). Set it with the scene.
 */
export const cloudShadeLayer = uniform(CLOUD_HEIGHT)

/** How far the layer stands above the point being drawn, in meters. */
const above = cloudShadeLayer.sub(positionWorld.y)

const overhead = cloudOver(positionWorld.xz.add(uniform(cloudShadeReach).mul(above.max(0)))).a

/**
 * How much sunlight reaches a point on the ground, 0–1: a multiplier for a material's
 * color. Each cloud in the sky throws its own shadow along the sunlight from it, which
 * crosses the land as the cloud drifts; a point at or above the layer has no cloud over
 * it. `cloudShadowOffset` and `cloudShadowLight` in `cloud-shadow.js` are the same in
 * plain arithmetic.
 */
export const cloudShade = smoothstep(cloudEdge, cloudEdge.add(SHADOW_SOFT_EDGE), overhead)
  .mul(cloudShadeStrength).mul(step(0, above)).oneMinus()
