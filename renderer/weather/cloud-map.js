// @ts-check

import * as THREE from 'three'
import { texture, uniform, vec2 } from 'three/tsl'
import { CLOUD_DRIFT, CLOUD_TEXELS, CLOUD_TILE, cloudPixel } from './cloud-pattern.js'
import { DOWNWIND } from './wind.js'

export { DOWNWIND }

/**
 * Paints a tileable map of cloud, texel by texel as `cloudPixel` of `cloud-pattern.js`
 * has it: thickness in its transparency, a little mottling in its color.
 *
 * @returns {THREE.CanvasTexture} The map.
 */
function createCloudTexture() {
  const size = CLOUD_TEXELS
  const canvas = document.createElement('canvas')

  canvas.width = size
  canvas.height = size

  const context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext('2d'))
  const image = context.createImageData(size, size)

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      image.data.set(cloudPixel(x / size, y / size), (y * size + x) * 4)
    }
  }

  context.putImageData(image, 0, 0)

  const texture = new THREE.CanvasTexture(canvas)

  texture.wrapS = THREE.RepeatWrapping
  texture.wrapT = THREE.RepeatWrapping
  texture.premultiplyAlpha = false

  return texture
}

/**
 * How thick cloud must be to show, 0–1. Lower it and the clouds grow and join. Set it
 * every frame from the weather.
 */
export const cloudEdge = uniform(0.8)

/** The time, in seconds, which carries the clouds downwind. Set it every frame. */
export const cloudClock = uniform(0)

/**
 * How large one repeat of the cloud pattern lies over the world, east and south, in
 * meters: `cloudTiles` of `cloud-pattern.js` for the map. Set it once the map is known.
 */
export const cloudTileSize = new THREE.Vector2(CLOUD_TILE, CLOUD_TILE)

const map = createCloudTexture()

/**
 * Looks up the cloud over a point on the ground. The sky and the shadows on the land
 * both read the same map through this, so every shadow lies under the cloud casting it.
 *
 * @param {any} place - The point's x and z in the world, in meters, as a `vec2` node.
 * @returns {any} The cloud map there: mottling in `rgb`, thickness in `a`.
 */
export function cloudOver(place) {
  // Taking the drift away from the lookup carries the pattern itself downwind.
  const drift = vec2(
    cloudClock.mul(CLOUD_DRIFT * DOWNWIND.x), cloudClock.mul(CLOUD_DRIFT * DOWNWIND.z),
  )

  return texture(map, place.div(uniform(cloudTileSize)).sub(drift))
}
