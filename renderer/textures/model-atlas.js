// @ts-check

import { fbm, smoothstep } from '/shared/noise.mjs'
import { hashInts } from '/shared/rng.mjs'
import { paintTexture } from './noise-textures.js'

/**
 * Surfaces a model part can have. Each one owns a vertical strip of the atlas; a
 * surface's index is its strip, counted from the left.
 */
export const SURFACES = Object.freeze(['bark', 'leaf', 'stone', 'plain', 'wood', 'masonry'])

/**
 * A knot in a sawn plank: small, wholly inside its plank, drawn out along the grain,
 * darkest at its heart with a darker ring at its rim, the grain parting round it. Four
 * planks of 20 cm across a repeat and four stretches of 40 cm along each, of which
 * `chance` hold a knot. Numbers as in native/render/src/things/surface_grain/wood_knot.rs.
 */
const KNOT = Object.freeze({
  planks: 4,
  cells: 4,
  chance: 0.45,
  spread: [0.3, 0.7],
  halfWidth: [0.06, 0.12],
  drawnOut: 1.8,
  plankOverRepeat: 0.2 / 1.6,
  partingReach: 2.5,
  parting: 0.7,
})

/**
 * The knot, if any, at `across` (0–1 across plank number `plank`) and `v` (0–1 along
 * the repeat).
 *
 * @param {number} plank - The plank's number across the repeat, 0–3.
 * @param {number} across - How far across the plank, 0–1.
 * @param {number} v - How far along the repeat, 0–1.
 * @returns {{ gray: number, bend: number }} What the plank's gray is multiplied by, and
 *   how far across the repeat its streaks are read from to part round the knot.
 */
function woodKnot(plank, across, v) {
  const cell = Math.floor(v * KNOT.cells)
  /** @param {number} seed - Tells the stretch's shares apart. */
  const share = (seed) => hashInts(plank, cell, seed) / 4294967296
  const none = { gray: 1, bend: 0 }

  if (share(857) >= KNOT.chance) {
    return none
  }

  const span = KNOT.spread[1] - KNOT.spread[0]
  const heartAcross = KNOT.spread[0] + span * share(859)
  const heartAlong = (cell + KNOT.spread[0] + span * share(863)) / KNOT.cells
  const halfWidth = KNOT.halfWidth[0] + (KNOT.halfWidth[1] - KNOT.halfWidth[0]) * share(877)
  const halfLength = halfWidth * KNOT.drawnOut * KNOT.plankOverRepeat
  const offAcross = across - heartAcross
  const reach = Math.hypot(offAcross / halfWidth, (v - heartAlong) / halfLength)

  if (reach >= KNOT.partingReach) {
    return none
  }

  const heart = 0.5 + 0.4 * smoothstep(0.2, 1, reach)
  const ring = 1 - 0.18 * Math.exp(-(((reach - 1) / 0.12) ** 2))
  const round = 1 - 0.08 * (1 - smoothstep(1, 2.2, reach))
  const body = reach < 1 ? heart : round
  const parting = KNOT.parting * (1 - smoothstep(0, KNOT.partingReach, reach))

  return { gray: body * ring, bend: (-offAcross / KNOT.planks) * parting }
}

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
  // One piece of sawn timber, with no seam: each beam, board and leg is a part of its
  // own, and a seam painted across it would split it in two.
  wood: (u, v) => {
    const plank = Math.floor(u * KNOT.planks)
    const knot = woodKnot(plank, u * KNOT.planks - plank, v)
    const streak = fbm(u + 0.02 * fbm(0.2, v, 2, 2, 811) + knot.bend, 0.11, 30, 2, 823)

    return (0.8 + 0.14 * streak + 0.06 * fbm(u, v, 3, 2, 839)) * knot.gray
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
 * grain, timber gets its grain and knots, and walls get coursed blocks. Each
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
