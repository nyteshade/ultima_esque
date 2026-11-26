// @ts-check

import { PROP_KINDS, propKind } from '../../../renderer/models/props/catalog.js'
import { table } from '../table.mjs'

/** IDs no builder knows: near misses, the empty name and names every object has. */
const UNKNOWN = ['conifer_c', 'Conifer_a', 'conifer', '', 'toString', 'constructor', '__proto__']

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/models/props/catalog.js',
  tracked: true,
  build() {
    return {
      groups: {
        propKind: table(
          (id) => propKind(id) ?? null,
          [...Object.keys(PROP_KINDS), ...UNKNOWN].map((id) => [id]),
        ),
      },
    }
  },
}
