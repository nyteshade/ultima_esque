// @ts-check

// The plain list of the prop models there are: which builder makes each and whether it
// has foliage. `index.js` builds them; this says what a record's model number stands for
// without building anything. Imported by a relative path, so this file loads under Node.
// `native/rules/src/models/props.rs` is the same list in Rust.

import { own } from '../../../shared/own.mjs'

/**
 * @typedef {object} PropKind
 * @property {string} shape - Which builder makes the model: `conifer`, `rock` and so on.
 * @property {boolean} leafy - True if the model has leaf, needle or frond cards, drawn
 *   with the foliage material and given a cast of leaf colour of their own.
 */

/**
 * @param {string} shape - Which builder makes the model.
 * @param {boolean} [leafy] - True if it has foliage.
 * @returns {PropKind} The entry.
 */
const kind = (shape, leafy = false) => ({ shape, leafy })

/**
 * Every prop model ID the terrain catalog names.
 *
 * @type {Record<string, PropKind>}
 */
export const PROP_KINDS = {
  conifer_a: kind('conifer', true),
  conifer_b: kind('conifer', true),
  conifer_snow_a: kind('conifer', true),
  broadleaf_a: kind('broadleaf', true),
  broadleaf_b: kind('broadleaf', true),
  jungle_a: kind('broadleaf', true),
  acacia_a: kind('broadleaf', true),
  palm_a: kind('palm', true),
  fern_a: kind('fern', true),
  cactus_a: kind('cactus'),
  kelp_a: kind('kelp', true),
  coral_a: kind('branchCoral'),
  coral_b: kind('domeCoral'),
  shrub_a: kind('shrub', true),
  shrub_b: kind('shrub', true),
  rock_a: kind('rock'),
  rock_b: kind('rock'),
  boulder_a: kind('rock'),
  ember_rock_a: kind('rock'),
  tuft_a: kind('tuft'),
  tuft_b: kind('tuft'),
  drytuft_a: kind('tuft'),
  reed_a: kind('tuft'),
  wheat_a: kind('tuft'),
  haystack_a: kind('haystack'),
  deadtree_a: kind('deadTree'),
  log_a: kind('fallenLog'),
  stump_a: kind('stump'),
  toadstool_a: kind('toadstools'),
  toadstool_b: kind('toadstools'),
}

/**
 * @param {string} id - A model ID from the manifest.
 * @returns {PropKind | undefined} What the model is, or nothing for an ID no builder knows.
 */
export function propKind(id) {
  return own(PROP_KINDS, id)
}
