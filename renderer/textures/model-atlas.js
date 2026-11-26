// @ts-check

import { fbm } from '/shared/noise.mjs'
import { hashInts } from '/shared/rng.mjs'
import { paintTexture } from './noise-textures.js'

/**
 * Surfaces a model part can have. Each one owns a vertical strip of the atlas; a
 * surface's index is its strip, counted from the left.
 */
export const SURFACES = Object.freeze(['bark', 'leaf', 'stone', 'plain', 'wood', 'masonry'])

/** @type {Record<string, (u: number, v: number) => number>} */
const PATTERNS = {
  bark: (u, v) => {
    const wobble = 0.05 * fbm(0.3, v, 3, 2, 501)
    const furrow = 1 - Math.min(1, Math.abs(fbm(u + wobble, 0.37, 5, 3, 523)) * 3.2)
    const grain = fbm(u, v, 24, 2, 547)

    return 0.4 + 0.5 * furrow + 0.1 * grain
  },
  leaf: (u, v) => 0.82 + 0.2 * fbm(u, v, 14, 3, 601),
  stone: (u, v) => 0.87 + 0.1 * fbm(u, v, 12, 4, 701) + 0.06 * fbm(u, v, 48, 2, 709),
  plain: () => 1,
  wood: (u, v) => {
    const seam = (u * 4) % 1 < 0.035 ? 0.55 : 1
    const streak = fbm(u + 0.02 * fbm(0.2, v, 2, 2, 811), 0.11, 30, 2, 823)
    const knot = fbm(u, v, 5, 1, 853) > 0.62 ? 0.72 : 1

    return (0.8 + 0.14 * streak + 0.06 * fbm(u, v, 3, 2, 839)) * seam * knot
  },
  masonry: (u, v) => {
    const course = Math.floor(u * 8)
    const along = v * 4 + (course % 2 ? 0.5 : 0)
    const mortar = u * 8 - course < 0.07 || along % 1 < 0.035 ? 0.6 : 1
    const tone = hashInts(course, Math.floor(along) % 4, 881) / 4294967296

    return (0.82 + 0.14 * tone + 0.05 * fbm(u, v, 24, 2, 907)) * mortar
  },
}

/**
 * Makes the texture every vertex-colored model shares. It multiplies the model's color
 * and doubles as its bump map, so bark gets furrows, crowns get mottling, stone gets
 * grain, timber gets planks with grain and knots, and walls get coursed blocks. Each
 * pattern repeats across its own strip and down the texture.
 *
 * Only the direction down the texture can repeat freely. Wood grain and masonry blocks
 * run that way, so a part that is longer than it is tall asks for `swap` to turn the
 * pattern along its length.
 *
 * @returns {import('three').CanvasTexture} The atlas.
 */
export function createModelAtlas() {
  return paintTexture(512, (u, v) => {
    const strip = Math.min(SURFACES.length - 1, Math.floor(u * SURFACES.length))
    const value = PATTERNS[SURFACES[strip]](u * SURFACES.length - strip, v)
    const gray = Math.round(255 * Math.min(1, Math.max(0, value)))

    return [gray, gray, gray]
  })
}

/**
 * Maps a part's own texture coordinate into its surface's strip of the atlas.
 *
 * @param {string} surface - One of `SURFACES`.
 * @param {number} u - The part's coordinate around or across itself, 0–1.
 * @returns {number} The coordinate within the atlas.
 */
export function atlasU(surface, u) {
  const strip = Math.max(0, SURFACES.indexOf(surface))

  return (strip + 0.01 + 0.98 * Math.min(1, Math.max(0, u))) / SURFACES.length
}
