// @ts-check

import { mulberry32 } from '../../shared/rng.mjs'
import { createRulesWorld, TERRAIN_IDS } from './rules-world.mjs'

/** Seed for the made-up materials and colours. */
const SEED = 841

/** Each vertex stores its four strongest terrains. Mirrors `shared/world-loader.mjs`. */
const MATERIALS_PER_VERTEX = 4

/** A vertex's four weights sum to this: the largest byte. */
const WEIGHT_SUM = 255

/** A colour channel has this many values. */
const CHANNEL_VALUES = 256

/**
 * Shares of the vertices that are of one terrain only and of two; the rest are of four.
 * Most of Meridian is of one terrain, with blends along the borders.
 */
const SHARE_PURE = 0.55
const SHARE_PAIR = 0.3

/**
 * Share of the vertices whose strongest terrain is swapped for one the made-up country
 * does not grow by itself, so that lava glows and mountains stand somewhere.
 */
const SHARE_SWAPPED = 0.08
const SWAPPED_IN = ['lava', 'mountains', 'river', 'bridge']

/**
 * Builds the world the ground-colour fixture is run over: the rules world's country,
 * with weights for four terrains at every vertex and a colour for every terrain, all
 * from a seeded generator.
 *
 * @returns {import('../../shared/world-loader.mjs').World} The made-up world.
 */
export function createGroundWorld() {
  const world = createRulesWorld()
  const random = mulberry32(SEED)
  const vertices = world.manifest.vertexWidth * world.manifest.vertexHeight
  const anyTerrain = () => Math.floor(random() * TERRAIN_IDS.length)
  const channel = () => Math.floor(random() * CHANNEL_VALUES).toString(16).padStart(2, '0')

  for (let vertex = 0; vertex < vertices; vertex++) {
    const at = vertex * MATERIALS_PER_VERTEX
    const kind = random()

    if (random() < SHARE_SWAPPED) {
      world.materialIds[at] =
        TERRAIN_IDS.indexOf(SWAPPED_IN[Math.floor(random() * SWAPPED_IN.length)])
    }

    if (kind < SHARE_PURE) {
      world.materialWeights[at] = WEIGHT_SUM
    }
    else if (kind < SHARE_PURE + SHARE_PAIR) {
      const strongest = Math.ceil(WEIGHT_SUM / 2) + Math.floor(random() * (WEIGHT_SUM / 2))

      world.materialIds[at + 1] = anyTerrain()
      world.materialWeights[at] = strongest
      world.materialWeights[at + 1] = WEIGHT_SUM - strongest
    }
    else {
      // Three cuts of the whole, sorted, give four weights, strongest first.
      const cuts = [random(), random(), random()].sort((a, b) => a - b)
      const shares = [cuts[0], cuts[1] - cuts[0], cuts[2] - cuts[1], 1 - cuts[2]]
        .sort((a, b) => b - a)
      const weights = shares.map((share) => Math.floor(share * WEIGHT_SUM))

      weights[0] += WEIGHT_SUM - weights.reduce((sum, weight) => sum + weight, 0)

      for (let slot = 0; slot < MATERIALS_PER_VERTEX; slot++) {
        world.materialIds[at + slot] = slot === 0 ? world.materialIds[at] : anyTerrain()
        world.materialWeights[at + slot] = weights[slot]
      }
    }
  }

  world.manifest.terrains = TERRAIN_IDS.map((id) => ({
    id,
    color: `#${channel()}${channel()}${channel()}`,
  }))

  return world
}
