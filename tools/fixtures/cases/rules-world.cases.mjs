// @ts-check

import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { encodeValue } from '../encode.mjs'
import { ODD_PLACES, placesOver } from '../rules-places.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn places. */
const SEED_PLACES = 820

/** Distance between lattice places, in tiles, and how many drawn places are added. */
const STEP = 1.5
const DRAWN = 64

/**
 * The made-up world the rule fixtures are run over, written once so that each of them
 * need not carry it, with a few lookups to show a reader has rebuilt the same world.
 *
 * @type {import('../fixture-source.mjs').FixtureSource}
 */
export default {
  module: 'tools/fixtures/rules-world.mjs',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const { manifest } = world
    const places = [...ODD_PLACES, ...placesOver(manifest.widthTiles, STEP, SEED_PLACES, DRAWN)]

    return {
      world: encodeValue({
        widthTiles: manifest.widthTiles,
        heightTiles: manifest.heightTiles,
        tileSizeMeters: manifest.tileSizeMeters,
        seaLevel: manifest.seaLevel,
        vertexWidth: manifest.vertexWidth,
        vertexHeight: manifest.vertexHeight,
        verticesPerTile: manifest.verticesPerTile,
        terrains: manifest.terrains.map((/** @type {{ id: string }} */ terrain) => terrain.id),
        heights: world.heights,
        blocked: world.blocked,
        speed: world.speed,
        materialIds: world.materialIds,
      }),
      groups: {
        heightAt: table(sampler.heightAt, places),
        blockedAt: table(sampler.blockedAt, places),
        terrainAt: table(sampler.terrainAt, places),
      },
    }
  },
}
