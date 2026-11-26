// @ts-check

import { frameLength, frameStep } from '../../../renderer/frame-step.js'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { cross } from '../inputs.mjs'
import { table } from '../table.mjs'

/**
 * Times, in seconds: none, a frame at 120 and at 60 a second, on and either side of the
 * longest step, a long session, and a clock that ran backwards.
 */
const TIMES = [0, 1 / 120, 1 / 60, 0.0999, 0.1, 0.1001, 0.5, 3600, 86400.25, -0.016]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/frame-step.js',
  tracked: true,
  build() {
    return {
      groups: {
        frameLength: table(frameLength, [...TIMES, ...EDGE_NUMBERS].map((length) => [length])),
        frameStep: table(frameStep, [
          ...cross(TIMES, TIMES),
          ...cross(EDGE_NUMBERS, [0, 1]),
          ...cross([0, 1], EDGE_NUMBERS),
        ]),
      },
    }
  },
}
