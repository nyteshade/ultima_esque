// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rules can be tested there.
import { placeSide } from './place-side.js'

/** Walls at least this high, in meters, are built for defence: toothed and gated. */
export const DEFENDED = 5

/** Width of the gateway in the south wall, in meters. */
export const GATE_WIDTH = 7

/** Thickness of the wall round an open-air place, in meters. */
export const YARD_WALL_THICK = 1.2

/** How long each tooth and each gap of a parapet is, as near as the wall allows, in meters. */
const TOOTH = 1.1

/** The fewest teeth and gaps, together, along a stretch of defended wall. */
const FEWEST_TEETH = 2

/**
 * Lists the stretches of wall round an open-air place: the north wall, the two sides,
 * and the south wall to either side of the gateway.
 *
 * @param {number} w - Width of the place along x, in meters.
 * @param {number} d - Depth of the place along z, in meters.
 * @returns {{ w: number, d: number, x: number, z: number }[]} Each stretch's size and
 *   middle, in meters.
 */
export function yardWalls(w, d) {
  const thick = YARD_WALL_THICK
  const side = (w - GATE_WIDTH) / 2

  return [
    { w, d: thick, x: 0, z: -d / 2 },
    { w: thick, d, x: -w / 2, z: 0 },
    { w: thick, d, x: w / 2, z: 0 },
    { w: side, d: thick, x: -(GATE_WIDTH + side) / 2, z: d / 2 },
    { w: side, d: thick, x: (GATE_WIDTH + side) / 2, z: d / 2 },
  ]
}

/**
 * Works out the teeth along the top of one stretch of wall. A wall lower than `DEFENDED`
 * has none.
 *
 * @param {number} sw - The stretch's size along x, in meters.
 * @param {number} sd - The stretch's size along z, in meters.
 * @param {number} h - Wall height, in meters.
 * @returns {{ along: boolean, span: number, offsets: number[] }} Whether the stretch runs
 *   along x, how long each tooth is, in meters, and where the middle of each is along
 *   the stretch, from its own middle, in meters.
 * @throws {RangeError} When either size is not a length a place may have (`placeSide`).
 */
export function merlons(sw, sd, h) {
  const along = sw >= sd
  const length = Math.max(placeSide(sw, 'A wall\'s size along x'), placeSide(sd, 'A wall\'s size along z'))
  const teeth = h >= DEFENDED ? Math.max(FEWEST_TEETH, Math.round(length / TOOTH)) : 0
  const span = length / Math.max(1, teeth)
  const offsets = Array.from({ length: teeth }, (_, index) => index)
    .filter((index) => index % 2 === 0)
    .map((index) => (index + 0.5) * span - length / 2)

  return { along, span, offsets }
}
