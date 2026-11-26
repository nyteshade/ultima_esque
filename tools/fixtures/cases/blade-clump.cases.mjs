// @ts-check

import {
  BLADE_HEIGHT, BLADE_SEED, BLADE_WIDTH, bladeClumpShape, BLADES, NUMBERS_PER_CORNER,
} from '../../../renderer/grass/blade-clump-shape.js'
import { table } from '../table.mjs'

/** Corners a blade is given as: three triangles, each once facing each way. */
const CORNERS_PER_BLADE = 18

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/grass/blade-clump-shape.js',
  tracked: true,
  build() {
    const shape = bladeClumpShape()

    if (shape.positions.length !== BLADES * CORNERS_PER_BLADE * NUMBERS_PER_CORNER) {
      throw new Error(`blade clump: ${shape.positions.length} numbers place its corners`)
    }

    return {
      constants: { BLADE_HEIGHT, BLADES, BLADE_WIDTH, BLADE_SEED, NUMBERS_PER_CORNER },
      groups: {
        // The clump takes nothing: the one case is every corner of every blade.
        bladeClumpShape: table(bladeClumpShape, [[]]),
      },
    }
  },
}
