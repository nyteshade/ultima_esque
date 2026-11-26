// @ts-check

import {
  LANDMARK_KINDS, landmarkKey, landmarkKind,
} from '../../../renderer/models/landmarks/catalog.js'
import { cross } from '../inputs.mjs'
import { table } from '../table.mjs'

/** IDs no builder knows: a kind that is not a model, the empty name and inherited names. */
const UNKNOWN = ['castle', 'Town', '', 'toString', 'constructor', '__proto__']

/** Climates a landmark may be built for; `undefined` is none given. */
const CLIMATES = [undefined, 'temperate', 'arid', 'boreal', 'cold', 'tropic']

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/models/landmarks/catalog.js',
  tracked: true,
  build() {
    const ids = Object.keys(LANDMARK_KINDS)

    return {
      groups: {
        landmarkKind: table(
          (id) => landmarkKind(id) ?? null,
          [...ids, ...UNKNOWN].map((id) => [id]),
        ),
        landmarkKey: table(landmarkKey, cross(ids, CLIMATES)),
      },
    }
  },
}
