// @ts-check

import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { millSite } from '../../../renderer/mill-site.js'
import { covering } from '../coverage.mjs'
import { cross } from '../inputs.mjs'
import { ODD_PLACES, placesOver } from '../rules-places.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn places. */
const SEED_PLACES = 971

/** Distance between lattice places, in tiles, and how many drawn places are added. */
const STEP = 1
const DRAWN = 128

/**
 * Heights of the sea, in tiles: Meridian's, and ones that move the line a mill must
 * stand above (`seaLevel + 0.04`) up and down through the made-up hills.
 */
const SEA_LEVELS = [0, 0.3, -0.3, 0.8, NaN]

/** Kinds of landmark that have no mill. */
const NOT_VILLAGES = ['town', 'Village', '', 'castle']

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/mill-site.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const { manifest } = world
    const places = [...ODD_PLACES, ...placesOver(manifest.widthTiles, STEP, SEED_PLACES, DRAWN)]
    const few = places.filter((_, index) => index % 5 === 0)
    const open = (/** @type {number} */ x, /** @type {number} */ y) =>
      sampler.blockedAt(x + Math.cos(x * 7.3) * 1.5, y - 1.35) < 0.5

    return {
      groups: {
        millSite: covering('millSite', table(
          (seaLevel, kind, x, y) => millSite({ seaLevel }, sampler, { kind, x, y }),
          [
            ...places.map(([x, y]) => [0, 'village', x, y]),
            ...cross(SEA_LEVELS.slice(1), few).map(([seaLevel, place]) =>
              [seaLevel, 'village', .../** @type {number[]} */ (place)]),
            ...cross(NOT_VILLAGES, places.slice(0, 40)).map(([kind, place]) =>
              [0, kind, .../** @type {number[]} */ (place)]),
          ],
        ), {
          'a mill stands': [100, (site) => site !== null],
          'the ground is open but too low': [40, (site, [, kind, x, y]) =>
            site === null && kind === 'str:village' && open(x, y)],
          'the ground is dry but blocked': [40, (site, [seaLevel, kind, x, y]) =>
            site === null && kind === 'str:village' && typeof x === 'number' && !open(x, y)
            && sampler.heightAt(x + Math.cos(x * 7.3) * 1.5, y - 1.35) > seaLevel + 0.04],
        }),
      },
    }
  },
}
