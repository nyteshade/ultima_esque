// @ts-check

import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { encodeValue } from '../encode.mjs'
import { placesOver } from '../rules-places.mjs'
import { table } from '../table.mjs'
import { createWalkWorld } from '../walk-world.mjs'

/** Seed for the drawn places. */
const SEED_PLACES = 872

/** Distance between lattice places, in tiles, and how many drawn places are added. */
const STEP = 2.3
const DRAWN = 48

/**
 * The made-up world the collision, walking and camera fixtures are run over, written
 * once so that each of them need not carry it, with a few lookups to show a reader has
 * rebuilt the same world.
 *
 * @type {import('../fixture-source.mjs').FixtureSource}
 */
export default {
  module: 'tools/fixtures/walk-world.mjs',
  tracked: true,
  build() {
    const world = createWalkWorld()
    const sampler = createWorldSampler(world)
    const { manifest } = world
    const places = placesOver(manifest.widthTiles, STEP, SEED_PLACES, DRAWN)

    return {
      world: encodeValue({
        widthTiles: manifest.widthTiles,
        heightTiles: manifest.heightTiles,
        tileSizeMeters: manifest.tileSizeMeters,
        seaLevel: manifest.seaLevel,
        vertexWidth: manifest.vertexWidth,
        vertexHeight: manifest.vertexHeight,
        verticesPerTile: manifest.verticesPerTile,
        chunkTiles: manifest.chunkTiles,
        terrains: manifest.terrains.map((/** @type {{ id: string }} */ terrain) => terrain.id),
        speedClasses: manifest.speedClasses,
        models: manifest.models,
        landmarks: manifest.landmarks,
        bridges: manifest.bridges,
        propChunks: manifest.propChunks,
        props: new Uint8Array(world.props),
        heights: world.heights,
        blocked: world.blocked,
        speed: world.speed,
        materialIds: world.materialIds,
      }),
      groups: {
        heightAt: table(sampler.heightAt, places),
        blockedAt: table(sampler.blockedAt, places),
        speedClassAt: table(sampler.speedClassAt, places),
      },
    }
  },
}
