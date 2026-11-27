// @ts-check

// The plain rule of what a harbour holds and how it keeps time: where the pier lies in
// its chunk, where the angler, the lantern and the gulls are on it, where the lighthouse
// and its keeper stand, and how the gulls shift and the beams sweep. Where the pier
// meets the shore is `harbourShore` in `harbour-site.js`; `chunk-harbour.js` draws it
// all. Imported by relative paths, so this file loads under Node and the rule can be
// tested there. `native/rules/src/harbour_fittings/` is the same rule in Rust.

import { ANGLER_ACROSS, ANGLER_SHORT_OF_END, lightkeeperOf } from './bystanders.js'
import {
  harbourShore, LIGHTHOUSE_ALONG, LIGHTHOUSE_BACK, lighthouseSite, PIER_LENGTH,
} from './harbour-site.js'

/**
 * Everything on a pier is placed in the pier's own frame, in meters: x across it, y up
 * from mean sea level and z out along it from the shore.
 */

/** Where the angler stands, near the end of the pier, and what the angler wears. */
export const ANGLER_AT = { x: ANGLER_ACROSS, y: 0.71, z: PIER_LENGTH - ANGLER_SHORT_OF_END }
export const ANGLER_LOOK = { tunic: '#5a6a4a', hose: '#4a3f34', cloak: '#6a5a3a', hat: 'straw' }

/**
 * The angler's rod, in the angler's own frame: where its middle is held, how far it is
 * tipped forward, in radians, and its length and the thickness of its tip and its butt.
 */
export const ROD = { x: 0.3, y: 1.5, z: 1.0, tilt: 1.05, length: 2.6, tip: 0.012, butt: 0.02 }

/** The lantern on the last post, for boats coming in after dark, and the box it is. */
export const PIER_LANTERN_AT = { x: 1.05, y: 1.1, z: PIER_LENGTH - 0.05 }
export const PIER_LANTERN_SIZE = { x: 0.26, y: 0.34, z: 0.26 }

/** The posts a gull sits on, as how far across the pier and how far along it. */
export const GULL_POSTS = [[-1.05, 4], [1.05, 10]]

/** How high a gull sits: the top of a post. */
export const GULL_PERCH = 0.93

/** The way the first gull faces, in radians, and how much farther round each next one. */
const GULL_TURN = 1.2
const GULL_TURN_APART = 2.3

/** How fast a gull shifts from foot to foot, in radians a second, and how far it tips. */
const GULL_SHIFT_RATE = 0.9
const GULL_SHIFT_APART = 2
const GULL_SHIFT = 0.06

/**
 * How often a gull hops, in radians a second, how far apart two gulls' hops are, how
 * sharp the hop is (the power its wave is raised to) and how high, in meters.
 */
const GULL_HOP_RATE = 0.37
const GULL_HOP_APART = 3
const GULL_HOP_SHARP = 8
const GULL_HOP = 0.04

/** Where the keeper takes the air, outside the lighthouse door, and the way they face. */
const KEEPER_AT = { x: 14.2, z: -2.2 }
export const KEEPER_TURN = 0.5
export const KEEPER_LOOK = {
  tunic: '#3f4f6a', hose: '#3a3a40', cloak: '#2a3440', hat: 'cap', hair: '#9a9a9a',
}

/** How strong a lighthouse beam is with the lamps fully lit, as opacity added to the picture. */
const BEAM_FULL = 0.11

/** A beam fainter than this is not drawn. */
const BEAM_SEEN_FROM = 0.005

/** How fast the beams sweep round, in radians a second. */
const BEAM_SWEEP = 0.5

/**
 * @typedef {object} HarbourSite
 * @property {number} x - Where the pier meets the shore, east of the chunk's corner, in
 *   meters.
 * @property {number} y - The pier's own height: 0, mean sea level.
 * @property {number} z - The same place, south of the chunk's corner, in meters.
 * @property {number} turn - How far the pier is turned about the vertical, in radians.
 * @property {{ x: number, y: number, z: number } | null} lighthouse - Where a town's
 *   lighthouse stands, in the pier's frame, or `null` for a harbour with none.
 * @property {{ x: number, y: number, z: number } | null} keeper - Where its keeper
 *   stands, in the pier's frame, or `null` with no keeper.
 */

/**
 * Finds the harbour of a coastal settlement.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @param {number} cx - Chunk column the landmark is in.
 * @param {number} cy - Chunk row the landmark is in.
 * @returns {HarbourSite | null} The harbour, or `null` if the landmark is no port or has
 *   no water near enough.
 */
export function harbourSite(manifest, sampler, landmark, cx, cy) {
  const { chunkTiles, tileSizeMeters: ts } = manifest
  const shore = harbourShore(manifest, sampler, landmark)

  if (!shore) {
    return null
  }

  // A town with a harbour keeps a light for it, a little way along the shore from the
  // pier, where the ground is above the tide.
  const site = lighthouseSite(manifest, sampler, landmark)
  const post = site ? lightkeeperOf(manifest, sampler, landmark) : undefined

  return {
    x: (shore.x - cx * chunkTiles) * ts,
    y: 0,
    z: (shore.y - cy * chunkTiles) * ts,
    turn: shore.turn,
    lighthouse: site
      ? { x: LIGHTHOUSE_ALONG, y: sampler.heightAt(site.x, site.y) * ts, z: -LIGHTHOUSE_BACK }
      : null,
    keeper: post
      ? { x: KEEPER_AT.x, y: sampler.heightAt(post.x, post.y) * ts, z: KEEPER_AT.z }
      : null,
  }
}

/**
 * @param {number} n - Which gull, from 0.
 * @returns {number} The way it faces on its post, in radians.
 */
export function gullTurn(n) {
  return GULL_TURN + n * GULL_TURN_APART
}

/**
 * Says how a gull on its post is shifting from foot to foot.
 *
 * @param {number} seconds - The frame's time, in seconds.
 * @param {number} n - Which gull, from 0.
 * @returns {{ tip: number, y: number }} How far it tips to one side, in radians, and how
 *   high it is, in meters in the pier's frame: on its post but for a short hop now and then.
 */
export function gullShift(seconds, n) {
  return {
    tip: Math.sin(seconds * GULL_SHIFT_RATE + n * GULL_SHIFT_APART) * GULL_SHIFT,
    y: GULL_PERCH
      + Math.max(0, Math.sin(seconds * GULL_HOP_RATE + n * GULL_HOP_APART)) ** GULL_HOP_SHARP
      * GULL_HOP,
  }
}

/**
 * Says how the beams of a lighthouse show. They show only after dark, when the lamp
 * glass is lit.
 *
 * @param {number} lamp - How brightly the lamps glow, 0 by day to 1.6 at night.
 * @param {number} seconds - The frame's time, in seconds.
 * @returns {{ opacity: number, shown: boolean, turn: number }} How much the beams add to
 *   the picture, whether they are drawn at all, and how far round they have swept, in
 *   radians.
 */
export function beamSweep(lamp, seconds) {
  const opacity = Math.min(1, lamp) * BEAM_FULL

  return { opacity, shown: opacity > BEAM_SEEN_FROM, turn: seconds * BEAM_SWEEP }
}
