// @ts-check

import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'

// A spine is the line a long feature of the land is drawn along: the backbone of a
// continent, the crest of a mountain range. It is a bent line of points, each with the
// half-width the feature has there, and the land is measured by how far each tile lies
// from it and how far along it the nearest point is. Points are kept unwrapped, so a
// spine that crosses a seam of the map runs on past the edge, and every distance is taken
// the nearest way round the map: nothing is torn at a seam.

/**
 * @typedef {object} Spine
 * @property {{ x: number, y: number }[]} points - Its points in order, in tiles,
 *   unwrapped: the line runs on past an edge of the map.
 * @property {number[]} halfWidths - How far the feature reaches each side of each point,
 *   in tiles.
 * @property {number[]} along - How far along the line each point is, in tiles from the
 *   first.
 */

/**
 * @typedef {object} SpineReach
 * @property {Float32Array} value - The greatest value any segment gives each tile;
 *   `-Infinity` beyond the reach.
 * @property {Float32Array} along - How far along the line the point that gave it is, in
 *   tiles from its first point.
 */

/**
 * Bends a line from a middle point: it sets off one way and turns a little at each point,
 * now one way, now the other, as a coast or a range winds.
 *
 * @param {() => number} rng - Random numbers in `[0, 1)`.
 * @param {object} shape
 * @param {number} shape.x - Its middle, in tiles.
 * @param {number} shape.y - Its middle, in tiles.
 * @param {number} shape.length - How long it is, in tiles.
 * @param {number} shape.turn - Which way it sets off, in radians.
 * @param {number} shape.bend - The most it turns at a point, in radians either way.
 * @param {number} shape.points - How many points it has, two or more.
 * @param {(at: number) => number} shape.halfWidth - Its half-width at a share of the way
 *   along it, 0 to 1, in tiles.
 * @returns {Spine} The line, its middle at the point given.
 */
export function bendSpine(rng, { x, y, length, turn, bend, points, halfWidth }) {
  const step = length / (points - 1)
  /** @type {{ x: number, y: number }[]} */
  const line = [{ x: 0, y: 0 }]
  let heading = turn

  for (let at = 1; at < points; at++) {
    const last = line[at - 1]

    line.push({ x: last.x + Math.cos(heading) * step, y: last.y + Math.sin(heading) * step })
    heading += (rng() * 2 - 1) * bend
  }

  // Moved so that the point half way along it is at the middle given.
  const middle = pointAlong({ points: line, halfWidths: [], along: alongOf(line) }, length / 2)

  return withAlong(
    line.map((point) => ({ x: point.x - middle.x + x, y: point.y - middle.y + y })),
    line.map((_, at) => halfWidth(at / (points - 1))),
  )
}

/**
 * @param {{ x: number, y: number }[]} points - A line's points, unwrapped.
 * @returns {number[]} How far along the line each point is, in tiles.
 */
function alongOf(points) {
  const along = [0]

  for (let at = 1; at < points.length; at++) {
    along.push(along[at - 1]
      + Math.hypot(points[at].x - points[at - 1].x, points[at].y - points[at - 1].y))
  }

  return along
}

/**
 * @param {{ x: number, y: number }[]} points - A line's points, unwrapped.
 * @param {number[]} halfWidths - Its half-width at each, in tiles.
 * @returns {Spine} The spine.
 */
export function withAlong(points, halfWidths) {
  return { points, halfWidths, along: alongOf(points) }
}

/**
 * @param {Spine} spine - A spine.
 * @returns {number} Its length, in tiles.
 */
export function spineLength(spine) {
  return spine.along[spine.along.length - 1]
}

/**
 * Finds the segment of a spine a distance along it falls in, and how far into it.
 *
 * @param {Spine} spine - A spine.
 * @param {number} s - Distance along it, in tiles; held to its ends.
 * @returns {{ at: number, share: number }} The segment's first point and the share of
 *   the way from it to the next.
 */
function segmentAt(spine, s) {
  const { along } = spine
  const held = Math.min(Math.max(s, 0), along[along.length - 1])
  let at = 0

  while (at < along.length - 2 && along[at + 1] < held) {
    at++
  }

  const span = along[at + 1] - along[at]

  return { at, share: span > 0 ? (held - along[at]) / span : 0 }
}

/**
 * @param {Spine} spine - A spine.
 * @param {number} s - Distance along it, in tiles.
 * @returns {{ x: number, y: number }} The point there, unwrapped.
 */
export function pointAlong(spine, s) {
  const { at, share } = segmentAt(spine, s)
  const a = spine.points[at]
  const b = spine.points[at + 1]

  return { x: a.x + (b.x - a.x) * share, y: a.y + (b.y - a.y) * share }
}

/**
 * @param {Spine} spine - A spine.
 * @param {number} s - Distance along it, in tiles.
 * @returns {{ x: number, y: number }} The way it runs there, a unit vector.
 */
export function headingAlong(spine, s) {
  const { at } = segmentAt(spine, s)
  const a = spine.points[at]
  const b = spine.points[at + 1]
  const length = Math.hypot(b.x - a.x, b.y - a.y) || 1

  return { x: (b.x - a.x) / length, y: (b.y - a.y) / length }
}

/**
 * @param {Spine} spine - A spine.
 * @param {number} s - Distance along it, in tiles.
 * @returns {number} Its half-width there, in tiles, between the points' own.
 */
export function halfWidthAlong(spine, s) {
  const { at, share } = segmentAt(spine, s)

  return spine.halfWidths[at] + (spine.halfWidths[at + 1] - spine.halfWidths[at]) * share
}

/**
 * Measures every tile within a reach of a spine by a value of how far it is from the line
 * and how far along the line the nearest point is: a continent's lift, say, which falls
 * with the distance over the half-width there. Each segment is laid over the tiles round
 * it, the nearest way round the map, and a tile keeps the greatest value any segment
 * gives it. Keeping the greatest value, not the nearest segment's, leaves no seam where
 * two segments meet at a bend: on the inside of a bend the nearest point jumps from one
 * segment to the other, and with it the half-width, but the greatest of two smooth values
 * does not jump.
 *
 * @param {Spine} spine - The spine.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} reach - How far from the line to measure, in tiles.
 * @param {(distance: number, along: number) => number} valueOf - The value at a distance
 *   from the line, in tiles, by the point that far along it, in tiles.
 * @returns {SpineReach} The measures.
 */
export function measureSpine(spine, size, reach, valueOf) {
  const value = new Float32Array(size * size).fill(-Infinity)
  const along = new Float32Array(size * size)

  for (let at = 0; at < spine.points.length - 1; at++) {
    const a = spine.points[at]
    const b = spine.points[at + 1]
    const abx = b.x - a.x
    const aby = b.y - a.y
    const span = abx * abx + aby * aby || 1
    const x0 = Math.floor(Math.min(a.x, b.x) - reach)
    const x1 = Math.ceil(Math.max(a.x, b.x) + reach)
    const y0 = Math.floor(Math.min(a.y, b.y) - reach)
    const y1 = Math.ceil(Math.max(a.y, b.y) + reach)

    for (let ty = y0; ty <= y1; ty++) {
      for (let tx = x0; tx <= x1; tx++) {
        const i = wrapIndex(ty, size) * size + wrapIndex(tx, size)
        // The tile's middle from the segment's first point, the nearest way round.
        const px = nearestWrappedDelta(tx + 0.5, a.x, size)
        const py = nearestWrappedDelta(ty + 0.5, a.y, size)
        const share = Math.min(1, Math.max(0, (px * abx + py * aby) / span))
        const far = Math.hypot(px - abx * share, py - aby * share)

        if (far > reach) {
          continue
        }

        const s = spine.along[at] + Math.sqrt(span) * share
        const here = valueOf(far, s)

        if (here > value[i]) {
          value[i] = here
          along[i] = s
        }
      }
    }
  }

  return { value, along }
}
