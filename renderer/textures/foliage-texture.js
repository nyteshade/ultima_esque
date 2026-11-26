// @ts-check

import * as THREE from 'three'
import { mulberry32 } from '/shared/rng.mjs'

/**
 * Where each foliage sprite sits in the texture, as `[u0, u1]`. Both span its full height.
 */
/** A point in the texture that is solid leaf color, for geometry with no holes in it. */
export const SOLID = Object.freeze([0.5, 0.5])

export const SPRITES = Object.freeze({
  leaves: [0.004, 0.496],
  bough: [0.504, 0.996],
})

/**
 * Draws the foliage sprites: a cluster of leaves on the left and a needle bough on the
 * right, on a see-through background, with a narrow solid strip between them. They are
 * drawn in pale, near-neutral greens so a tree's own color decides its hue.
 *
 * - The leaf cluster is a spray of a couple of hundred small leaves, each with a midrib.
 * - The bough is a twig running from the bottom edge to the top, with needles fanning
 *   out on both sides and getting shorter toward the tip. It also serves as a frond.
 *
 * @returns {THREE.CanvasTexture} The sprite sheet, with transparency.
 */
export function createFoliageTexture() {
  const size = 512
  const canvas = document.createElement('canvas')

  canvas.width = size * 2
  canvas.height = size

  const context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext('2d'))
  const rng = mulberry32(424242)

  for (let leaf = 0; leaf < 260; leaf++) {
    const turn = rng() * Math.PI * 2
    const reach = Math.sqrt(rng()) * size * 0.42
    const length = size * (0.045 + 0.03 * rng())
    const light = 58 + Math.round(36 * rng())

    context.save()
    context.translate(size / 2 + Math.cos(turn) * reach, size / 2 + Math.sin(turn) * reach)
    context.rotate(rng() * Math.PI * 2)
    context.fillStyle = `hsl(95 14% ${light}%)`
    context.beginPath()
    context.ellipse(0, 0, length, length * 0.42, 0, 0, Math.PI * 2)
    context.fill()
    context.strokeStyle = `hsl(95 12% ${light - 16}%)`
    context.lineWidth = 1.2
    context.beginPath()
    context.moveTo(-length, 0)
    context.lineTo(length, 0)
    context.stroke()
    context.restore()
  }

  const stem = size * 1.5

  context.lineCap = 'round'
  context.strokeStyle = 'hsl(40 16% 46%)'
  context.lineWidth = 7
  context.beginPath()
  context.moveTo(stem, size)
  context.lineTo(stem, size * 0.04)
  context.stroke()

  for (let needle = 0; needle < 150; needle++) {
    const along = needle / 150
    const y = size * (0.98 - 0.94 * along)
    const side = needle % 2 === 0 ? -1 : 1
    const length = size * (0.44 * (1 - along * 0.8)) * (0.8 + 0.2 * rng())
    const rise = length * (0.35 + 0.25 * rng())

    context.strokeStyle = `hsl(100 14% ${56 + Math.round(34 * rng())}%)`
    context.lineWidth = 3.4
    context.beginPath()
    context.moveTo(stem, y)
    context.lineTo(stem + side * length, y - rise)
    context.stroke()
  }

  // The strip between the two sprites is filled solid, for the inside of a crown.
  context.fillStyle = 'hsl(95 14% 62%)'
  context.fillRect(size - 5, 0, 10, size)

  const texture = new THREE.CanvasTexture(canvas)

  texture.colorSpace = THREE.SRGBColorSpace
  texture.anisotropy = 8

  return texture
}
