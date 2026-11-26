// @ts-check

import * as THREE from 'three'
import {
  attribute, cos, float, length, modelWorldMatrix, positionLocal, sin, smoothstep, time,
  uniform, vec3, vec4,
} from 'three/tsl'
import { cloudShade } from '../weather/cloud-shade.js'
import { BLADE_HEIGHT } from './blade-clump-shape.js'
import {
  FADE_FROM, GUST_IN_STILL_AIR, GUST_PER_WIND, GUST_REACH, QUICK_GUST, SLOW_GUST,
  SLOW_GUST_SHARE, TREAD_EDGE, TREAD_PRESS, TREAD_PUSH, WIND_LEAN,
} from './grass-sway.js'

/**
 * Creates the grass material. All per-clump work happens on the GPU:
 *
 * - `offset`, `shape` (turn, scale) and `tint` are per-clump attributes, so one draw call
 *   covers every clump in a cell.
 * - Blades shrink to nothing toward the edge of the grass radius, so grass fades in
 *   around the avatar instead of popping.
 * - Blades sway in a wind that travels across the ground. Roots stay put; tips move most.
 * - Blades right where the avatar stands are trodden down a little and pushed aside.
 *
 * Every figure of the fade, the sway and the tread is in `grass-sway.js`, which also says
 * each step as a plain function.
 *
 * @param {number} radius - How far from the focus grass is drawn, in meters.
 * @returns {{ material: THREE.Material, focus: THREE.Vector2, wind: { value: number },
 *   trodden: { value: number } }} The material, the point in meters that grass is
 *   centered on, how hard the wind is blowing, 0–1, and whether anything is standing at
 *   the focus to tread the grass down, 0 or 1. Set all three every frame.
 */
export function createGrassMaterial(radius) {
  const focus = new THREE.Vector2()
  const focusNode = uniform(focus)
  const wind = uniform(0.2)
  const offset = attribute('offset', 'vec3')
  const shape = attribute('shape', 'vec2')
  const root = modelWorldMatrix.mul(vec4(offset, 1)).xyz
  const fade = smoothstep(radius * FADE_FROM, radius, length(root.xz.sub(focusNode))).oneMinus()
  const scaled = positionLocal.mul(shape.y).mul(fade)
  const turnCos = cos(shape.x)
  const turnSin = sin(shape.x)
  const turned = vec3(
    scaled.x.mul(turnCos).add(scaled.z.mul(turnSin)),
    scaled.y,
    scaled.z.mul(turnCos).sub(scaled.x.mul(turnSin)),
  )
  const bend = positionLocal.y.div(BLADE_HEIGHT).pow(2).mul(shape.y).mul(fade)
  const gust = sin(time.mul(QUICK_GUST.rate).add(root.x.mul(QUICK_GUST.east))
    .add(root.z.mul(QUICK_GUST.south)))
    .add(sin(time.mul(SLOW_GUST.rate).add(root.x.mul(SLOW_GUST.east))).mul(SLOW_GUST_SHARE))
  const sway = vec3(gust.mul(GUST_REACH.east), float(0), gust.mul(GUST_REACH.south)).mul(bend)
    .mul(wind.mul(GUST_PER_WIND).add(GUST_IN_STILL_AIR))
    .add(vec3(wind.mul(WIND_LEAN.east), float(0), wind.mul(WIND_LEAN.south)).mul(bend))
  // Grass is pressed flat where the avatar stands and leans away from its legs.
  const off = root.xz.sub(focusNode)
  const trodden = uniform(1)
  const tread = smoothstep(TREAD_EDGE[0], TREAD_EDGE[1], length(off)).oneMinus().mul(bend)
    .mul(trodden)
  const pushed = vec3(off.x, float(0), off.y).normalize().mul(tread).mul(TREAD_PUSH)
    .add(vec3(float(0), tread.mul(-TREAD_PRESS), float(0)))
  const material = new THREE.MeshStandardNodeMaterial({ roughness: 0.85, metalness: 0 })

  material.positionNode = offset.add(turned).add(sway).add(pushed)
  material.colorNode = attribute('color', 'vec3').mul(attribute('tint', 'vec3')).mul(cloudShade)

  return { material, focus, wind, trodden }
}
