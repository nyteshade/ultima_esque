// @ts-check

// The plain list of the landmark models there are and which have window panes.
// `index.js` builds them; this says what a landmark's model stands for without building
// anything. Imported by a relative path, so this file loads under Node.
// `native/rules/src/models/landmarks.rs` is the same list in Rust.

import { own } from '../../../shared/own.mjs'

/** The climate a landmark is built for when none is given. */
export const DEFAULT_CLIMATE = 'temperate'

/**
 * Every landmark model ID the terrain catalog names, and whether the model has window
 * panes, which are drawn with the window glass and glow after dark.
 *
 * @type {Record<string, { glass: boolean }>}
 */
export const LANDMARK_KINDS = {
  cave: { glass: false },
  citadel: { glass: false },
  keep: { glass: true },
  menhir: { glass: false },
  ruins: { glass: false },
  shrine: { glass: false },
  town: { glass: true },
  village: { glass: true },
  waystone: { glass: false },
}

/**
 * @param {string} id - A landmark's model ID from the manifest.
 * @returns {{ glass: boolean } | undefined} What the model is, or nothing for an ID no
 *   builder knows.
 */
export function landmarkKind(id) {
  return own(LANDMARK_KINDS, id)
}

/**
 * Names one built model: a landmark is built once for each climate it is met in, and
 * shared after that.
 *
 * @param {string} id - A landmark's model ID.
 * @param {string} [climate] - The climate it stands in.
 * @returns {string} The key the built model is kept under.
 */
export function landmarkKey(id, climate = DEFAULT_CLIMATE) {
  return `${id}@${climate}`
}
