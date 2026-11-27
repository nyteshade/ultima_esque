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

/**
 * Footprints of a village, in tiles across its front and from front to back: the true
 * one (`metadata/site-footprints.json`), one of no depth, and a larger one. Each is
 * faced every way a village's gate can look, and one way it cannot (taken as south).
 */
const FOOTPRINTS = [[7, 6], [7, 0], [12.38, 10.38]]
const FACINGS = ['south', 'east', 'north', 'west', 'south-east']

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
        // A village at true scale: the mill stands behind its footprint, away from its
        // gate, whichever way that looks.
        millSiteOfFootprint: covering('millSiteOfFootprint', table(
          (widthTiles, depthTiles, facing, x, y) => millSite(
            { seaLevel: 0 }, sampler, { kind: 'village', x, y, widthTiles, depthTiles, facing },
          ),
          cross(cross(FOOTPRINTS, FACINGS), few).map(([[footprint, facing], place]) => [
            .../** @type {number[]} */ (footprint), facing, .../** @type {number[]} */ (place),
          ]),
        ), {
          'a mill stands': [100, (site) => site !== null],
          'a mill stands outside the footprint, behind it': [
            100, (site, [widthTiles, depthTiles, facing, x, y]) => {
              if (site === null) {
                return false
              }

              const step = /** @type {Record<string, number[]>} */ ({
                'str:south': [0, 1], 'str:east': [1, 0], 'str:north': [0, -1], 'str:west': [-1, 0],
              })[facing] ?? [0, 1]
              const out = (site.x - x) * step[0] + (site.y - y) * step[1]
              const aside = Math.abs((site.x - x) * step[1] + (site.y - y) * step[0])

              return out < -depthTiles / 2 - 1 && aside <= widthTiles / 2 + 1.5 + 1e-9
            }],
          'there is nowhere for it': [40, (site) => site === null],
        }),
      },
    }
  },
}
