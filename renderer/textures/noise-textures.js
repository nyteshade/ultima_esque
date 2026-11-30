// @ts-check

import * as THREE from 'three'
import { fbm, smoothstep } from '/shared/noise.mjs'

/**
 * Fills a square canvas texture pixel by pixel.
 *
 * @param {number} size - Width and height, in pixels.
 * @param {(u: number, v: number) => number[]} pixel - Returns `[r, g, b]`, 0–255, for a
 *   position where 1 is one full texture width.
 * @returns {THREE.CanvasTexture} A repeating texture holding raw (non-color) data.
 */
export function paintTexture(size, pixel) {
  const canvas = document.createElement('canvas')

  canvas.width = size
  canvas.height = size

  const context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext('2d'))
  const image = context.createImageData(size, size)

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const [r, g, b] = pixel(x / size, y / size)
      const o = (y * size + x) * 4

      image.data[o] = r
      image.data[o + 1] = g
      image.data[o + 2] = b
      image.data[o + 3] = 255
    }
  }

  context.putImageData(image, 0, 0)

  const texture = new THREE.CanvasTexture(canvas)

  texture.wrapS = THREE.RepeatWrapping
  texture.wrapT = THREE.RepeatWrapping
  texture.colorSpace = THREE.NoColorSpace
  texture.anisotropy = 8

  return texture
}

/** Width and height of the ground's grain texture, in texels. */
export const GROUND_DETAIL_TEXELS = 256

/**
 * The gray of the ground's grain texture where it has no grain, 0–1: the grain moves it
 * up and down from here. `FOAM_BREAKS.mean` in `terrain/shore.js` is the same number.
 */
export const GROUND_DETAIL_BASE = 0.86

/**
 * One texel of the ground's grain texture. `native/rules/src/textures/` paints the same.
 *
 * @param {number} u - Position across the texture, 0–1.
 * @param {number} v - Position down the texture as it is painted, 0–1.
 * @returns {number} The gray there, 0–255, the same in red, green and blue.
 */
export function groundDetailPixel(u, v) {
  const coarse = fbm(u, v, 6, 3, 41)
  const fine = fbm(u, v, 48, 2, 97)

  return Math.round(255 * Math.min(1, GROUND_DETAIL_BASE + 0.1 * coarse + 0.07 * fine))
}

/**
 * Makes a tileable grain texture that multiplies the ground color, so the ground has
 * texture between its vertices.
 *
 * @returns {THREE.CanvasTexture} Gray values between about 0.72 and 1.
 */
export function createGroundDetailTexture() {
  return paintTexture(GROUND_DETAIL_TEXELS, (u, v) => {
    const gray = groundDetailPixel(u, v)

    return [gray, gray, gray]
  })
}

/** Width and height of the water's normal map, in texels. */
export const WATER_NORMAL_TEXELS = 256

/**
 * Height of the small waves the water's normal map is the slope of.
 *
 * @param {number} u - Position across the pattern, in repeats.
 * @param {number} v - Position down the pattern, in repeats.
 * @returns {number} The height, about -1.5 to 1.5.
 */
function waveHeight(u, v) {
  return fbm(u, v, 5, 4, 211) + 0.5 * fbm(u, v, 19, 2, 307)
}

/**
 * One texel of the water's normal map. `native/rules/src/textures/` paints the same.
 *
 * @param {number} u - Position across the texture, 0–1.
 * @param {number} v - Position down the texture as it is painted, 0–1.
 * @returns {number[]} `[r, g, b]`, 0–255: the tangent-space normal there.
 */
export function waterNormalPixel(u, v) {
  const step = 1 / WATER_NORMAL_TEXELS
  const dx = (waveHeight(u + step, v) - waveHeight(u - step, v)) * 9
  const dy = (waveHeight(u, v + step) - waveHeight(u, v - step)) * 9
  const length = Math.hypot(dx, dy, 1)

  return [
    Math.round(255 * (0.5 - 0.5 * dx / length)),
    Math.round(255 * (0.5 - 0.5 * dy / length)),
    Math.round(255 * (0.5 + 0.5 / length)),
  ]
}

/**
 * Makes a tileable normal map of small waves for the water surface.
 *
 * @returns {THREE.CanvasTexture} A tangent-space normal map.
 */
export function createWaterNormalTexture() {
  return paintTexture(WATER_NORMAL_TEXELS, waterNormalPixel)
}

/**
 * Makes a tileable rock texture: tilted strata of harder and softer stone, broken by
 * cracks and speckled with grit.
 *
 * @returns {THREE.CanvasTexture} Gray values between about 0.55 and 1.
 */
export function createRockTexture() {
  return paintTexture(256, (u, v) => {
    const fold = 0.12 * fbm(u, v, 3, 3, 1301)
    const strata = Math.sin((v + u * (1 / 3) + fold) * Math.PI * 2 * 9)
    const crack = Math.abs(fbm(u, v, 7, 3, 1307)) < 0.02 ? 0.8 : 1
    const grit = fbm(u, v, 40, 2, 1319)
    const ledge = Math.max(0, Math.sin((v + u * (1 / 3) + fold) * Math.PI * 2 * 3 + 1.3)) ** 6
    const stone = 0.78 + 0.13 * strata + 0.13 * grit - 0.2 * ledge
    const gray = Math.round(255 * Math.min(1, stone * crack))

    return [gray, gray, gray]
  })
}

/**
 * Makes a tileable sand texture: long wind ripples with fine grain over them.
 *
 * @returns {THREE.CanvasTexture} Gray values between about 0.8 and 1.
 */
export function createSandTexture() {
  return paintTexture(256, (u, v) => {
    const drift = 0.08 * fbm(u, v, 4, 2, 1401)
    const ripple = Math.sin((u + v * (2 / 7) + drift) * Math.PI * 2 * 14)
    const grain = fbm(u, v, 64, 1, 1409)
    const gray = Math.round(255 * Math.min(1, 0.9 + 0.05 * ripple + 0.05 * grain))

    return [gray, gray, gray]
  })
}

/**
 * Makes a tileable soil texture: clods and litter, darker and rougher than grass.
 *
 * @returns {THREE.CanvasTexture} Gray values between about 0.6 and 1.
 */
export function createSoilTexture() {
  return paintTexture(256, (u, v) => {
    const clods = fbm(u, v, 14, 3, 1501)
    // Litter fades in over a band of its noise rather than at one value, so that seen
    // up close its edge is soft and not a stair of texels.
    const litter = 1 - 0.18 * smoothstep(0.19, 0.31, fbm(u, v, 46, 2, 1511))
    const gray = Math.round(255 * Math.min(1, (0.84 + 0.14 * clods) * litter))

    return [gray, gray, gray]
  })
}

/** Width and height of the map of broken cloud, in texels. */
export const CLOUD_SHADE_TEXELS = 128

/**
 * Makes a tileable map of broken cloud seen from below: soft-edged patches that are
 * white where cloud is thick and black where the sky is open.
 *
 * @returns {THREE.CanvasTexture} Gray values from 0 to 1.
 */
export function createCloudShadeTexture() {
  return paintTexture(CLOUD_SHADE_TEXELS, (u, v) => {
    const gray = cloudShadePixel(u, v)

    return [gray, gray, gray]
  })
}

/**
 * One texel of the map of broken cloud, which is also the map the sea ice breaks into
 * floes by and the seabed's net of light is made from. `floePattern` in `sea-ice.js`
 * gives the same value before it is rounded to a byte.
 *
 * @param {number} u - Position across the texture, 0–1.
 * @param {number} v - Position down the texture as it is painted, 0–1.
 * @returns {number} The gray there, 0–255, the same in red, green and blue.
 */
export function cloudShadePixel(u, v) {
  const spread = (fbm(u, v, 3, 4, 1601) + 0.62) / 1.24

  return Math.round(255 * Math.min(1, Math.max(0, spread)))
}
