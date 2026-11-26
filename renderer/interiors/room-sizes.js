// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rules can be tested there.
import { hashInts } from '../../shared/rng.mjs'
import { placeSide } from './place-side.js'

/** Width of the doorway in the front wall, in meters. */
export const DOOR_WIDTH = 2.2

/** Height of the doorway in the front wall, in meters. */
export const DOOR_HEIGHT = 2.8

/** Thickness of a room's walls, in meters. */
export const WALL_THICK = 0.4

/** How far the first pair of windows is from the back wall, in meters. */
const FIRST_WINDOW = 2.2

/** How far apart the windows along a side wall are, in meters. */
const WINDOW_SPACING = 3.6

/** How much wall there must be between the last window and the front wall, in meters. */
const LAST_WINDOW_CLEAR = 1.5

/** How far the first roof beam is from the back wall, in meters. */
const FIRST_BEAM = 1.5

/** How far apart the roof beams are, in meters. */
const BEAM_SPACING = 3

/** The side of a flagstone a floor is laid in, as near as the room allows, in meters. */
const FLAGSTONE = 1.3

/** The gap left between flagstones, in meters. */
const FLAG_GAP = 0.04

/** The fewest flagstones along either side of a floor. */
const FEWEST_FLAGS = 2

/** How light the most worn flagstone is, as a share of the floor's color. */
const FLAG_DARKEST = 0.9

/** How much lighter than that the least worn one is. */
const FLAG_RANGE = 0.2

/** One more than the largest hash: dividing by it gives a share from 0 up to 1. */
const HASH_RANGE = 4294967296

/**
 * Works out where along a room's side walls its windows are.
 *
 * @param {number} d - Depth of the room along z, in meters.
 * @returns {number[]} The z of each pair of windows, one in each side wall. None for a
 *   room too shallow for one.
 * @throws {RangeError} When the depth is not a length a place may have (`placeSide`).
 */
export function windowRows(d) {
  placeSide(d, 'A room\'s depth')

  const rows = []

  // Counted by whole windows, each one's place worked out from its number: adding the
  // spacing to a running place drifts, and whether the last window fits would turn on it.
  for (
    let row = 0;
    -d / 2 + FIRST_WINDOW + row * WINDOW_SPACING < d / 2 - LAST_WINDOW_CLEAR;
    row++
  ) {
    rows.push(-d / 2 + FIRST_WINDOW + row * WINDOW_SPACING)
  }

  return rows
}

/**
 * @param {number} h - Wall height, in meters.
 * @returns {number} Height of the middle of a room's windows above the floor, in meters.
 */
export function sillHeight(h) {
  return Math.min(h - 1.6, Math.max(1.7, h * 0.42))
}

/**
 * @param {number} h - Wall height, in meters.
 * @returns {number} Height of the glass of a room's windows, in meters.
 */
export function glassHeight(h) {
  return Math.min(1.8, h * 0.3)
}

/**
 * Works out where a room's roof beams cross it.
 *
 * @param {number} d - Depth of the room along z, in meters.
 * @returns {number[]} The z of each beam, in meters, back wall first. None for a room
 *   too shallow for one.
 * @throws {RangeError} When the depth is not a length a place may have (`placeSide`).
 */
export function beamRows(d) {
  placeSide(d, 'A room\'s depth')

  const rows = []

  // Counted by whole beams, each one's place worked out from its number, as the windows
  // are: adding the spacing to a running place drifts.
  for (let row = 0; -d / 2 + FIRST_BEAM + row * BEAM_SPACING < d / 2; row++) {
    rows.push(-d / 2 + FIRST_BEAM + row * BEAM_SPACING)
  }

  return rows
}

/**
 * Works out how many flagstones a stone floor is laid in.
 *
 * @param {number} w - Width of the room along x, in meters.
 * @param {number} d - Depth of the room along z, in meters.
 * @returns {{ across: number, down: number }} Flagstones along x and along z.
 * @throws {RangeError} When the width or the depth is not a length a place may have
 *   (`placeSide`).
 */
export function flagGrid(w, d) {
  placeSide(w, 'A floor\'s width')
  placeSide(d, 'A floor\'s depth')

  return {
    across: Math.max(FEWEST_FLAGS, Math.round(w / FLAGSTONE)),
    down: Math.max(FEWEST_FLAGS, Math.round(d / FLAGSTONE)),
  }
}

/**
 * Says where one flagstone of a floor lies, how big it is and how worn. No two are quite
 * one color: the floor's color is multiplied by `worn`.
 *
 * @param {number} i - Which flagstone along x, from 0.
 * @param {number} j - Which flagstone along z, from 0.
 * @param {number} w - Width of the room along x, in meters.
 * @param {number} d - Depth of the room along z, in meters.
 * @returns {{ x: number, z: number, w: number, d: number, worn: number }} Its middle and
 *   size, in meters, and the share of the floor's color it is painted.
 * @throws {RangeError} When the width or the depth is not a length a place may have.
 */
export function flagstone(i, j, w, d) {
  const { across, down } = flagGrid(w, d)

  return {
    x: (i + 0.5) * w / across - w / 2,
    z: (j + 0.5) * d / down - d / 2,
    w: w / across - FLAG_GAP,
    d: d / down - FLAG_GAP,
    worn: FLAG_DARKEST + FLAG_RANGE * (hashInts(i, j, across * 31 + down) / HASH_RANGE),
  }
}

/**
 * Lists the stretches of wall that close a room in: the back wall, the two sides, the
 * front wall to either side of the doorway and the lintel over it.
 *
 * @param {number} w - Width of the room along x, in meters.
 * @param {number} d - Depth of the room along z, in meters.
 * @param {number} h - Wall height, in meters.
 * @returns {{ w: number, h: number, d: number, x: number, y: number, z: number }[]} Each
 *   stretch's size and middle, in meters.
 */
export function roomWalls(w, d, h) {
  const thick = WALL_THICK
  const side = (w - DOOR_WIDTH) / 2
  const front = d / 2 + thick / 2

  return [
    { w: w + thick * 2, h, d: thick, x: 0, y: h / 2, z: -d / 2 - thick / 2 },
    { w: thick, h, d, x: -w / 2 - thick / 2, y: h / 2, z: 0 },
    { w: thick, h, d, x: w / 2 + thick / 2, y: h / 2, z: 0 },
    { w: side, h, d: thick, x: -(DOOR_WIDTH + side) / 2, y: h / 2, z: front },
    { w: side, h, d: thick, x: (DOOR_WIDTH + side) / 2, y: h / 2, z: front },
    { w: DOOR_WIDTH, h: h - DOOR_HEIGHT, d: thick, x: 0, y: (h + DOOR_HEIGHT) / 2, z: front },
  ]
}
