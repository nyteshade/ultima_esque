// @ts-check

import {
  CLOUD_SHADE_TEXELS, cloudShadePixel, GROUND_DETAIL_TEXELS, groundDetailPixel,
  WATER_NORMAL_TEXELS, waterNormalPixel,
} from '../../../renderer/textures/noise-textures.js'
import { encodeValue } from '../encode.mjs'

/**
 * Paints every texel of a square texture as `paintTexture` in noise-textures.js does,
 * and writes each row as text: two hexadecimal digits per byte, texel after texel.
 *
 * @param {number} size - Width and height, in texels.
 * @param {(u: number, v: number) => number[]} pixel - The bytes of one texel.
 * @returns {string[]} One string per row, top row first.
 */
function rows(size, pixel) {
  return Array.from({ length: size }, (_, y) =>
    Array.from({ length: size }, (_unused, x) =>
      pixel(x / size, y / size).map((byte) => byte.toString(16).padStart(2, '0')).join(''))
      .join(''))
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/textures/noise-textures.js',
  tracked: true,
  build() {
    return {
      sizes: encodeValue({ CLOUD_SHADE_TEXELS, GROUND_DETAIL_TEXELS, WATER_NORMAL_TEXELS }),
      // Every texel of each texture the water and the shore are drawn with.
      waterNormal: encodeValue(rows(WATER_NORMAL_TEXELS, waterNormalPixel)),
      groundDetail: encodeValue(rows(GROUND_DETAIL_TEXELS, (u, v) => [groundDetailPixel(u, v)])),
      cloudShade: encodeValue(rows(CLOUD_SHADE_TEXELS, (u, v) => [cloudShadePixel(u, v)])),
      groups: {},
    }
  },
}
