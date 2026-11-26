// @ts-check

import {
  ARRIVE_AWAY, ARRIVE_RINGS, ARRIVE_STEP, ARRIVE_WAYS, arrivalGround, arrivalSpot,
  createGateCrossing, FADE_IN_SECONDS, FADE_OUT_SECONDS, GATE_RADIUS,
} from '../../../renderer/gate-crossing.js'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { cross } from '../inputs.mjs'
import { ODD_PLACES, placesOver } from '../rules-places.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn places. */
const SEED_PLACES = 5171

/** Distance between lattice places, in tiles, and how many drawn places are added. */
const STEP = 1.3
const DRAWN = 60

/** Heights of the sea, in tiles, that move the line dry ground must be above. */
const SEA_LEVELS = [0, 0.2, -0.2]

/** Sides of a tile, in meters: Meridian's, a smaller one and a much smaller one. */
const TILE_SIZES = [10, 4, 1]

/** Ways a traveller may face, in radians: each quarter, between them, backwards and odd. */
const HEADINGS = [0, Math.PI / 2, Math.PI, -Math.PI / 2, 0.4, 2.2, -1.3, 7.5]

/**
 * What stands round a stone, as lists of `[x, y, radius]` in tiles measured from the
 * stone: nothing; a wall of trees across the way ahead; and a ring of them all round at
 * the first distance, which sends the traveller farther out.
 */
const SOLIDS = [
  [],
  [[0, 0.36, 0.2], [0.2, 0.3, 0.2], [-0.2, 0.3, 0.2]],
  Array.from({ length: 16 }, (_, way) =>
    [Math.sin(way / 16 * Math.PI * 2) * 0.36, Math.cos(way / 16 * Math.PI * 2) * 0.36, 0.08]),
]

/**
 * A frame of a length whose sums are exact, a little under 1/120 s: the fade out then
 * takes exactly 64 frames, so each walk below is at the far stone in the frame after the
 * one in which it crosses, as a traveller is.
 */
const FRAME = 1 / 128
const FADE_OUT_FRAMES = 64

/**
 * Crossings, each a list of frames `[dt, stone, meters, open, destination, afoot]`:
 * walking up to an open gate and through it, then standing inside the gate arrived at
 * long after the view has cleared, which does not take them, and stepping out of it and
 * back in, which does; coming to a gate that is opening, shut, with nowhere to
 * lead, or from the air; long frames, frames of no length and frames of no number; and
 * walking out of the gate's radius while the view fades.
 */
const CROSSINGS = (() => {
  const repeat = (/** @type {number} */ times, /** @type {unknown[]} */ frame) =>
    Array.from({ length: times }, () => frame)

  return [
    [
      ...repeat(5, [FRAME, 3, 9, 1, 11, true]), ...repeat(3, [FRAME, 3, 2.4, 1, 11, true]),
      ...repeat(FADE_OUT_FRAMES + 1, [FRAME, 3, 2.39, 1, 11, true]),
      ...repeat(130, [FRAME, 11, 1, 1, 3, true]), ...repeat(4, [FRAME, 11, 2.5, 1, 3, true]),
      ...repeat(FADE_OUT_FRAMES + 1, [FRAME, 11, 1, 1, 3, true]),
      ...repeat(100, [FRAME, 3, 3.6, 1, 11, true]),
    ],
    [
      ...repeat(4, [FRAME, 5, 1, 0.999999, 13, true]), ...repeat(4, [FRAME, 5, 1, 0, 13, true]),
      ...repeat(4, [FRAME, 5, 1, 1, -1, true]), ...repeat(4, [FRAME, 5, 1, 1, 13, false]),
      ...repeat(4, [FRAME, -1, Infinity, 0, -1, true]), ...repeat(4, [FRAME, 5, NaN, 1, 13, true]),
      ...repeat(3, [FRAME, 5, 1, 1.5, 13, true]),
    ],
    [
      [0.1, 2, 1, 1, 9, true], [0.1, 2, 1, 1, 9, true], [0, 2, 1, 1, 9, true],
      [NaN, 2, 1, 1, 9, true], [-1, 2, 1, 1, 9, true], [0.25, 2, 1, 1, 9, true],
      [0.25, 2, 1, 1, 9, true], [5, 9, 3.6, 1, 2, true], [0.1, 9, 3.6, 1, 2, true],
    ],
    [
      [1 / 60, 7, 1, 1, 0, true], ...repeat(40, [1 / 60, 7, 30, 1, 0, true]),
      ...repeat(60, [1 / 60, 0, 1, 1, 8, true]), ...repeat(60, [1 / 60, 0, 1, 1, 8, true]),
    ],
    [[Infinity, 4, 1, 1, 12, true], [Infinity, 4, 1, 1, 12, true], [Infinity, 12, 1, 1, 4, true]],
    [],
  ]
})()

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/gate-crossing.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const { widthTiles } = world.manifest
    const places = [...ODD_PLACES, ...placesOver(widthTiles, STEP, SEED_PLACES, DRAWN)]
    // Places where the ground is blocked by exactly the half at which nothing can stand.
    const onTheLine = cross(
      Array.from({ length: world.manifest.vertexWidth }, (_, ix) => ix),
      Array.from({ length: world.manifest.vertexHeight }, (_, iy) => iy),
    ).map(([ix, iy]) => [
      /** @type {number} */ (ix) / world.manifest.verticesPerTile,
      /** @type {number} */ (iy) / world.manifest.verticesPerTile,
    ]).filter(([x, y]) => sampler.blockedAt(x, y) === 0.5).slice(0, 12)
    const stones = places.slice(ODD_PLACES.length).filter((_, index) => index % 17 === 0)

    return {
      solids: encodeValue(SOLIDS),
      groups: {
        arrivalGround: covering('arrivalGround', table(
          (seaLevel, x, y) => arrivalGround({ seaLevel }, sampler, x, y),
          cross(SEA_LEVELS, [...places.filter((_, index) => index % 2 === 0), ...onTheLine])
            .map(([seaLevel, place]) => [seaLevel, .../** @type {number[]} */ (place)]),
        ), {
          'the ground is blocked by exactly a half and dry': [2, (dry, [seaLevel, x, y]) =>
            !dry && sampler.blockedAt(x, y) === 0.5 && sampler.heightAt(x, y) > seaLevel + 0.02],
          'the ground can be arrived on': [100, (dry) => dry],
          'the ground is under the sea or blocked': [100, (dry) => !dry],
        }),
        // Somewhere to stand is dry, open ground clear of what stands round the stone.
        arrivalSpot: covering('arrivalSpot', table(
          (tileSizeMeters, solids, x, y, heading) => arrivalSpot(
            { tileSizeMeters }, { x, y }, heading,
            (px, py) => arrivalGround(world.manifest, sampler, px, py)
              && !SOLIDS[solids].some(([sx, sy, radius]) =>
                Math.hypot(px - x - sx, py - y - sy) < radius),
          ),
          cross(TILE_SIZES, [0, 1, 2], stones, HEADINGS).map(([size, solids, stone, heading]) =>
            [size, solids, .../** @type {number[]} */ (stone), heading]),
        ), {
          'the first spot will do': [200, (spot, [, , , , heading]) => spot?.heading === heading],
          'another spot at the first distance is taken': [100, (spot, [size, , x, y, heading]) =>
            spot && spot.heading !== heading
            && Math.hypot(spot.x - x, spot.y - y) * size < ARRIVE_AWAY + 0.01],
          'the traveller is set down farther out': [50, (spot, [size, , x, y]) =>
            spot && Math.hypot(spot.x - x, spot.y - y) * size > ARRIVE_AWAY + 1],
          'there is nowhere to stand': [20, (spot) => spot === null],
        }),
        // Each frame's answer is given with what the crossing carries to the next.
        crossing: table((frames) => {
          const crossing = createGateCrossing()

          return frames.map((/** @type {any[]} */ [dt, stone, meters, open, destination, afoot]) =>
            ({ ...crossing.update(dt, { stone, meters, open, destination, afoot }),
              ...crossing.state() }))
        }, CROSSINGS.map((frames) => [frames])),
        figures: table(() => ({
          gateRadius: GATE_RADIUS,
          arriveAway: ARRIVE_AWAY,
          arriveWays: ARRIVE_WAYS,
          arriveRings: ARRIVE_RINGS,
          arriveStep: ARRIVE_STEP,
          fadeOut: FADE_OUT_SECONDS,
          fadeIn: FADE_IN_SECONDS,
        }), [[]]),
      },
    }
  },
}
