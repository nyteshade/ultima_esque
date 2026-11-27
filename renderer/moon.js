// @ts-check

import * as THREE from 'three'

/** How many days the moon takes to go from new to full and back. */
export const LUNAR_DAYS = 8

/** The moon's dark seas, as x, y and radius in shares of the picture's width. */
const SEAS = [[0.38, 0.36, 0.16], [0.62, 0.3, 0.1], [0.55, 0.62, 0.2], [0.3, 0.66, 0.09]]

/** Width and height of the picture the moon's face is painted on, in pixels. */
const PICTURE_PIXELS = 128

/** How many pixels of the picture are left clear around the moon's disc. */
const DISC_MARGIN = 2

/** The phase at which the moon is full: half way from new moon to new. */
const FULL_PHASE = 0.5

/**
 * Creates the face of the moon as a picture that can be redrawn for any phase.
 *
 * @returns {{ texture: THREE.CanvasTexture, draw: (phase: number) => void }} The picture
 *   and a function that redraws it. `phase` runs from 0 at new moon through 0.5 at full
 *   and back to new at 1.
 */
export function createMoonFace() {
  const size = PICTURE_PIXELS
  const canvas = document.createElement('canvas')

  canvas.width = size
  canvas.height = size

  const context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext('2d'))
  const texture = new THREE.CanvasTexture(canvas)
  const half = size / 2
  const radius = half - DISC_MARGIN

  texture.colorSpace = THREE.SRGBColorSpace

  return {
    texture,
    draw: (phase) => {
      const waxing = phase < FULL_PHASE
      // How far the edge of the shadow bulges across the disc: -1 leaves a thin
      // crescent lit, 0 is a half moon and 1 is full.
      const bulge = -Math.cos(phase * Math.PI * 2)

      context.clearRect(0, 0, size, size)

      // The lit limb is a half circle, and the terminator is half an ellipse that
      // either adds to it past half or cuts into it before.
      context.fillStyle = '#e9eef6'
      context.beginPath()
      context.arc(half, half, radius, -Math.PI / 2, Math.PI / 2, !waxing)
      context.ellipse(
        half,
        half,
        Math.abs(bulge) * radius,
        radius,
        0,
        Math.PI / 2,
        -Math.PI / 2,
        waxing ? bulge < 0 : bulge > 0,
      )
      context.fill()

      // Seas: a few darker patches, clipped to the lit part.
      context.globalCompositeOperation = 'source-atop'
      context.fillStyle = 'rgba(120, 130, 150, 0.45)'

      for (const [x, y, r] of SEAS) {
        context.beginPath()
        context.arc(x * size, y * size, r * size, 0, Math.PI * 2)
        context.fill()
      }

      context.globalCompositeOperation = 'source-over'
      texture.needsUpdate = true
    },
  }
}
