// @ts-check

import * as THREE from 'three'
import {
  AURORA_SHOWS_FROM, CURTAIN_HEIGHT, CURTAIN_LENGTH, CURTAIN_STRIPS, CURTAINS, curtainFold,
  curtainGlow, curtainPlace, RAY_SLIDE, RAY_STOPS, RAY_TEXELS, rayGlows, RAYS,
} from './aurora-curtains.js'

/**
 * Paints one curtain of the aurora: rays of uneven brightness that are strongest low
 * down and fade out upward and at the very bottom.
 *
 * @returns {THREE.CanvasTexture} The curtain, white on see-through.
 */
function createCurtainTexture() {
  const canvas = document.createElement('canvas')

  canvas.width = RAYS
  canvas.height = RAY_TEXELS

  const context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext('2d'))

  rayGlows().forEach((glow, x) => {
    const ray = context.createLinearGradient(0, 0, 0, canvas.height)

    for (const [down, share] of RAY_STOPS) {
      ray.addColorStop(down, `rgba(255, 255, 255, ${share * glow})`)
    }

    context.fillStyle = ray
    context.fillRect(x, 0, 1, canvas.height)
  })

  const texture = new THREE.CanvasTexture(canvas)

  texture.wrapS = THREE.RepeatWrapping

  return texture
}

/**
 * Creates the aurora: curtains of green light that hang in the polar sky on clear nights,
 * rippling slowly and brightening and fading.
 *
 * @returns {{ group: THREE.Group, update: (camera: THREE.Camera, seconds: number,
 *   strength: number) => void }} The aurora. `strength` is how bright it is, 0–1.
 */
export function createAurora() {
  const group = new THREE.Group()
  const rays = createCurtainTexture()
  const curtains = CURTAINS.map(({ color }, index) => {
    const shape = new THREE.PlaneGeometry(CURTAIN_LENGTH, CURTAIN_HEIGHT, CURTAIN_STRIPS, 1)
    const position = shape.getAttribute('position')

    for (let i = 0; i < position.count; i++) {
      position.setZ(i, curtainFold(position.getX(i) / CURTAIN_LENGTH, index))
    }

    const curtain = new THREE.Mesh(shape, new THREE.MeshBasicMaterial({
      map: rays,
      color,
      transparent: true,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
      fog: false,
      side: THREE.DoubleSide,
    }))
    const place = curtainPlace(index)

    curtain.position.set(place.x, place.y, place.z)
    curtain.rotation.y = place.turn
    curtain.renderOrder = -6
    group.add(curtain)

    return curtain
  })

  group.visible = false

  return {
    group,
    update: (camera, seconds, strength) => {
      group.visible = strength > AURORA_SHOWS_FROM
      group.position.copy(camera.position)
      rays.offset.x = seconds * RAY_SLIDE
      curtains.forEach((curtain, index) => {
        curtain.material.opacity = curtainGlow(strength, seconds, index)
      })
    },
  }
}
