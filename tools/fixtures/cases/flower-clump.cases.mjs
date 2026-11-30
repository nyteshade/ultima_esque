// @ts-check

import { NUMBERS_PER_CORNER } from '../../../renderer/grass/blade-clump-shape.js'
import {
  FLOWER_SEED, flowerClumpShape, FLOWERS,
} from '../../../renderer/grass/flower-clump-shape.js'
import { table } from '../table.mjs'

/**
 * Corners a flower is given as: a stem and six petals of two triangles each, every triangle
 * once facing each way.
 */
const CORNERS_PER_FLOWER = 78

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/grass/flower-clump-shape.js',
  tracked: true,
  build() {
    const shape = flowerClumpShape()

    if (shape.positions.length !== FLOWERS * CORNERS_PER_FLOWER * NUMBERS_PER_CORNER) {
      throw new Error(`flower clump: ${shape.positions.length} numbers place its corners`)
    }

    return {
      constants: { FLOWERS, FLOWER_SEED },
      groups: {
        // The stand takes nothing: the one case is every corner of every flower.
        flowerClumpShape: table(flowerClumpShape, [[]]),
      },
    }
  },
}
