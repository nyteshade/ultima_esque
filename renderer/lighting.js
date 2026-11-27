// @ts-check

import * as THREE from 'three'

/** Sky light colors at midday and in the middle of the night. */
const DAY_SKY = new THREE.Color('#bcd6ff')
const NIGHT_SKY = new THREE.Color('#4a5f9a')

/** Sunlight on a clear day. `native/rules/src/lighting/lights.rs` has the same value. */
export const SUN_INTENSITY = 3.4

/**
 * Sky light at a clear noon is this many times its share: open sky fills shadows in, so
 * they are dim and blue, never black. `native/rules/src/lighting/lights.rs` has the same
 * value.
 */
export const SKY_GAIN = 1.3

/** Shadow map width and height, in texels. */
const SHADOW_MAP_SIZE = 4096

/**
 * @typedef {object} Lighting
 * @property {THREE.Vector3} sunDirection - Unit vector pointing from the ground to the sun.
 * @property {(color: THREE.Color, sunLevel: number, skyLevel: number) => void} setLight -
 *   Sets the color of the sun or moon light, and it and the sky light as shares of a
 *   clear noon, for the time of day and the weather.
 * @property {(target: THREE.Vector3, cameraDistance: number) => void} update - Re-centers
 *   the shadowed area on the avatar and sizes it to the zoom.
 */

/**
 * Adds a sun with shadows and soft sky light to the scene.
 *
 * Shadows cover a square around the avatar. The square grows as the camera zooms out, so
 * near zoom gets sharp shadows and far zoom still shades the whole view.
 *
 * @param {THREE.Scene} scene - Scene to light.
 * @param {any} renderer - The renderer, to switch shadows on.
 * @returns {Lighting} The lighting controls.
 */
export function createLighting(scene, renderer) {
  const sunDirection = new THREE.Vector3(0.62, 0.66, 0.42).normalize()
  const sun = new THREE.DirectionalLight('#fff0d2', SUN_INTENSITY)
  const sky = new THREE.HemisphereLight('#bcd6ff', '#7a745c', 1.0)

  renderer.shadowMap.enabled = true
  renderer.shadowMap.type = THREE.PCFShadowMap
  sun.castShadow = true
  sun.shadow.mapSize.set(SHADOW_MAP_SIZE, SHADOW_MAP_SIZE)
  sun.shadow.bias = -0.0004
  scene.add(sun, sun.target, sky)

  return {
    sunDirection,
    setLight: (color, sunLevel, skyLevel) => {
      sun.color.copy(color)
      sun.intensity = SUN_INTENSITY * sunLevel
      sky.intensity = skyLevel * SKY_GAIN
      sky.color.lerpColors(NIGHT_SKY, DAY_SKY, Math.min(1, skyLevel))
    },
    update: (target, cameraDistance) => {
      const half = Math.min(560, Math.max(50, cameraDistance * 1.15))
      const reach = half * 2 + 250
      const shadowCamera = sun.shadow.camera

      shadowCamera.left = -half
      shadowCamera.right = half
      shadowCamera.top = half
      shadowCamera.bottom = -half
      shadowCamera.near = 1
      shadowCamera.far = reach * 2
      shadowCamera.updateProjectionMatrix()
      sun.shadow.normalBias = 2 * half / SHADOW_MAP_SIZE * 3
      sun.target.position.copy(target)
      sun.position.copy(target).addScaledVector(sunDirection, reach)
    },
  }
}
