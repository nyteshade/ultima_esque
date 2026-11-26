// @ts-check

// The plain rule of what stands in for a tree seen from far away: which shape, how tall,
// what colour and where. `chunk-far-props.js` draws them. No imports, so this file loads
// under Node and the rule can be tested there. `native/rules/src/far_stand_ins.rs` is
// the same rule in Rust.

/**
 * @typedef {object} StandIn
 * @property {RegExp} match - Matches the model IDs that use this stand-in.
 * @property {'spire' | 'ball'} shape - A cone, for a conifer, or a ball on a short
 *   trunk's worth of air, for any other tree.
 * @property {number} height - How tall the stand-in is at scale 1, in meters.
 * @property {string} color - Its colour, as the sRGB hex text a page would show.
 */

/**
 * Which stand-in each tree model uses, its height in meters and its color. The first
 * that matches is the one; a model none matches has no stand-in and is not seen from afar.
 *
 * @type {StandIn[]}
 */
export const STAND_INS = [
  { match: /conifer_snow/, shape: 'spire', height: 8.5, color: '#55705f' },
  { match: /conifer/, shape: 'spire', height: 8.5, color: '#2c5238' },
  { match: /jungle/, shape: 'ball', height: 13, color: '#3a7a30' },
  { match: /palm/, shape: 'ball', height: 8, color: '#4c8431' },
  { match: /acacia/, shape: 'ball', height: 6.5, color: '#7a9442' },
  { match: /broadleaf/, shape: 'ball', height: 7.5, color: '#4f8a3c' },
]

/**
 * @param {string} id - A model ID from the manifest.
 * @returns {StandIn | undefined} What stands in for it from far away, if anything does.
 */
export function standInFor(id) {
  return STAND_INS.find((kind) => kind.match.test(id))
}

/**
 * Says where one tree's stand-in is and how large: in the tree's place and at its size.
 *
 * @param {{ chunkTiles: number, tileSizeMeters: number }} manifest - The world manifest.
 * @param {{ heightAt: (tx: number, ty: number) => number }} sampler - World lookups.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @param {{ localX: number, localZ: number, scale: number, tint: number }} record - The
 *   tree's prop record.
 * @param {StandIn} kind - What `standInFor` says of its model.
 * @returns {{ x: number, y: number, z: number, size: number, color: string,
 *   tint: number }} Where its foot is, relative to the chunk's corner in meters; its
 *   height, in meters, which the unit-tall shape is scaled by in every direction; and its
 *   colour, which is `color` made darker or lighter by `tint` once it is linear.
 */
export function farStandIn(manifest, sampler, cx, cy, record, kind) {
  const { chunkTiles, tileSizeMeters: ts } = manifest
  const span = chunkTiles * ts
  const tx = (cx + record.localX) * chunkTiles
  const ty = (cy + record.localZ) * chunkTiles

  return {
    x: record.localX * span,
    y: sampler.heightAt(tx, ty) * ts,
    z: record.localZ * span,
    size: kind.height * record.scale,
    color: kind.color,
    tint: record.tint,
  }
}
