// @ts-check

// The plain rule of how one prop of the world file stands in its chunk: where, turned how
// far, how large and what colour, and which cast of leaf a tree's crown takes.
// `chunk-props.js` draws them. No imports, so this file loads under Node and the rule can
// be tested there. `native/rules/src/prop_instances/` is the same rule in Rust.

/**
 * Casts of color an evergreen may have, as multipliers on its red, green and blue. They
 * stay within green: a pine doesn't turn gold.
 */
export const NEEDLE_CASTS = [
  [1, 1, 1], [0.88, 1.02, 1.06], [0.84, 0.92, 0.86], [0.94, 1.05, 0.9], [1, 1, 1],
]

/**
 * Casts of leaf color a broadleaf tree may have: mostly plain, with some yellower, some
 * bluer, some darker and a few turning gold.
 */
export const LEAF_CASTS = [
  [1, 1, 1], [1, 1, 1], [1, 1, 1], [1.18, 1.06, 0.72], [0.86, 1.02, 1.08], [0.82, 0.9, 0.84],
  [1.1, 1.08, 0.9], [0.92, 1.06, 0.88], [1, 1, 1], [1.45, 1.05, 0.5],
]

/** How much a dusting of snow lightens whatever it lies on. */
export const FROSTED = 1.75

/** How far a prop's foot is sunk into the ground, in meters, so none floats on a slope. */
export const PROP_SINK = 0.05

/**
 * Depth below mean sea level, in meters, at which what lies on the seabed has lost all
 * the light it is going to lose.
 */
export const FULLY_SUNK = 9

/** How much of its red, green and blue a prop at that depth has lost: red goes first. */
export const SUNK_LOSS = [0.8, 0.62, 0.45]

/** A solid prop's green and blue against its red, a slightly cool grey. */
export const SOLID_CAST = [1, 1.03, 1.07]

/**
 * A model's solid part casts a shadow when the sphere round it is wider than this, in
 * meters at scale 1, and its foliage when the sphere round that is wider than the second.
 */
export const SOLID_SHADOW_FROM = 0.9
export const LEAF_SHADOW_FROM = 1.2

/**
 * The tree's own number, from how it is turned, that picks its cast of leaf: the turn
 * times this, rounded down.
 */
const CAST_SPREAD = 9973

/**
 * @typedef {object} PropInstance
 * @property {number} x - East of the chunk's corner, in meters.
 * @property {number} y - Height of its foot, in meters.
 * @property {number} z - South of the chunk's corner, in meters.
 * @property {number} turn - How far it is turned about the vertical, in radians.
 * @property {number} scale - Its size, as a multiple of the model's.
 * @property {number} red - What its solid part's red is multiplied by.
 * @property {number} green - The same for green.
 * @property {number} blue - The same for blue.
 */

/**
 * Says whether a model keeps its needles: its crown then takes a cast from
 * `NEEDLE_CASTS`, where any other takes one from `LEAF_CASTS`.
 *
 * @param {string} id - A model ID from the manifest.
 * @returns {boolean} True for conifers, palms, cacti and kelp.
 */
export function isEvergreen(id) {
  return /conifer|palm|cactus|kelp/.test(id)
}

/**
 * Says where one prop stands in its chunk and what colour its solid part is.
 *
 * @param {{ chunkTiles: number, tileSizeMeters: number }} manifest - The world manifest.
 * @param {{ heightAt: (tx: number, ty: number) => number,
 *   terrainAt: (tx: number, ty: number) => number }} sampler - World lookups.
 * @param {number} snow - Index of the snow terrain in the manifest, or -1 with none.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @param {import('../shared/prop-record.mjs').PropRecord} record - The prop.
 * @param {boolean} leafy - True if its model has foliage. Whatever has none and lies out
 *   in the snow, a boulder or a fallen log, is dusted with it.
 * @returns {PropInstance} The prop, relative to the chunk's corner.
 */
export function propInstance(manifest, sampler, snow, cx, cy, record, leafy) {
  const { chunkTiles, tileSizeMeters: ts } = manifest
  const span = chunkTiles * ts
  const tx = (cx + record.localX) * chunkTiles
  const ty = (cy + record.localZ) * chunkTiles
  const ground = sampler.heightAt(tx, ty) * ts

  // Light fails with depth, so whatever lies on the seabed is dim and blue.
  const sunk = Math.min(1, Math.max(0, -ground / FULLY_SUNK))
  const frost = !leafy && sampler.terrainAt(tx, ty) === snow ? FROSTED : 1

  return {
    x: record.localX * span,
    y: ground - PROP_SINK,
    z: record.localZ * span,
    turn: record.rotation * Math.PI * 2,
    scale: record.scale,
    red: record.tint * (1 - SUNK_LOSS[0] * sunk) * frost,
    green: record.tint * (1 - SUNK_LOSS[1] * sunk) * frost * SOLID_CAST[1],
    blue: record.tint * (1 - SUNK_LOSS[2] * sunk) * frost * SOLID_CAST[2],
  }
}

/**
 * Says what colour a tree's crown is. No two trees are the same green: each takes one of
 * a few casts of leaf, set by the tree itself, so it is the same tree every time it is
 * seen.
 *
 * @param {{ rotation: number, tint: number }} record - The prop: how it is turned, as a
 *   share of a whole turn from 0 up to 1, and its brightness.
 * @param {boolean} evergreen - What `isEvergreen` says of its model.
 * @returns {number[]} What the crown's red, green and blue are multiplied by.
 */
export function leafTint(record, evergreen) {
  const casts = evergreen ? NEEDLE_CASTS : LEAF_CASTS
  const cast = casts[Math.floor(record.rotation * CAST_SPREAD) % casts.length]

  return [cast[0] * record.tint, cast[1] * record.tint, cast[2] * record.tint]
}
