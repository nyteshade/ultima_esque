// @ts-check

import { broadleaf } from './broadleaf.js'
import { cactus } from './cactus.js'
import { conifer } from './conifer.js'
import { branchCoral, domeCoral } from './coral.js'
import { deadTree } from './dead-tree.js'
import { fallenLog, stump, toadstools } from './deadwood.js'
import { fern } from './fern.js'
import { haystack } from './haystack.js'
import { kelp } from './kelp.js'
import { palm } from './palm.js'
import { rock } from './rock.js'
import { shrub } from './shrub.js'
import { tuft } from './tuft.js'
import { propKind } from './catalog.js'
import { own } from '/shared/own.mjs'

/**
 * Builders for every prop model ID the terrain catalog names. These are first-pass
 * procedural placeholders, meant to be swapped for authored models in the art pass.
 *
 * @type {Record<string, () => import('three').BufferGeometry | PropModel>}
 */
const BUILDERS = {
  conifer_a: () => conifer(7.5, 2.4, ['#2f5d3a', '#356a41', '#3f7a4a']),
  conifer_b: () => conifer(10.5, 2.2, ['#27503a', '#2e5f44', '#387050'], { tiers: 9 }),
  conifer_snow_a: () => conifer(8.5, 2.3, ['#2c5540', '#33614a'], { snow: '#e6eef0' }),
  broadleaf_a: () => broadleaf(7, [{ x: 0, z: 0, r: 2.6, color: '#5a9a42' }]),
  broadleaf_b: () => broadleaf(8, [
    { x: -0.9, z: 0.2, r: 2.1, color: '#63a049' },
    { x: 1.0, z: -0.4, r: 1.8, color: '#4f8a3c' },
  ]),
  jungle_a: () => broadleaf(13, [
    { x: 0, z: 0, r: 3.2, color: '#3f8a34', flat: 0.6 },
    { x: 1.6, z: 1.0, r: 2.0, color: '#4b9a3a', flat: 0.6 },
  ], { trunk: 0.7, bark: '#6a5a44' }),
  acacia_a: () => broadleaf(6.5, [
    { x: -1.2, z: 0, r: 2.6, color: '#7f9a45', flat: 0.3 },
    { x: 1.4, z: 0.5, r: 2.2, color: '#8aa34c', flat: 0.3 },
  ], { trunk: 0.55, bark: '#6b5a48' }),
  palm_a: () => palm(8, 10),
  fern_a: () => fern(1.3, 8),
  cactus_a: () => cactus(3.2),
  kelp_a: () => kelp(5, 6),
  coral_a: () => branchCoral('#e8697a', 6),
  coral_b: () => domeCoral('#b58ad6'),
  shrub_a: () => shrub([{ x: 0, z: 0, r: 0.8, color: '#62904a' }]),
  shrub_b: () => shrub([
    { x: -0.35, z: 0, r: 0.6, color: '#74944a' },
    { x: 0.35, z: 0.2, r: 0.5, color: '#628543' },
    { x: 0.05, z: -0.4, r: 0.45, color: '#80994e' },
  ]),
  rock_a: () => rock(0.6, 1, '#8d8a83'),
  rock_b: () => rock(0.7, 1, '#7c7a76', { sx: 1.3, sy: 0.55, ry: 0.6 }),
  boulder_a: () => rock(1.9, 2, '#857f76', { sx: 1.15, sy: 0.85 }),
  ember_rock_a: () => rock(0.9, 1, '#3a2c28', { glow: '#ff8a2e' }),
  tuft_a: () => tuft(6, 0.55, 0.35, ['#7fae4c', '#6c9a42']),
  tuft_b: () => tuft(8, 0.75, 0.45, ['#8bb556', '#9bbf5e', '#76a548']),
  drytuft_a: () => tuft(8, 0.8, 0.4, ['#c9b56a', '#b8a257', '#d6c47c']),
  reed_a: () => tuft(7, 1.5, 0.14, ['#8a9a4a', '#7c8c44'], '#6a4a2c'),
  wheat_a: () => tuft(9, 1.05, 0.1, ['#d2b455', '#c4a548', '#dcc066'], '#b88f36'),
  haystack_a: () => haystack(1.15),
  deadtree_a: () => deadTree(4.2),
  log_a: () => fallenLog(3.2),
  stump_a: () => stump(0.36),
  toadstool_a: () => toadstools('#b5483a'),
  toadstool_b: () => toadstools('#c9a86a'),
}

/**
 * @typedef {object} PropModel
 * @property {import('three').BufferGeometry} geometry - Solid parts: trunk, rock, stem.
 * @property {import('three').BufferGeometry | null} foliage - Leaf, needle or frond
 *   cards, drawn with the foliage material. `null` for models with none.
 */

/**
 * Builds each prop model in the world file.
 *
 * @param {string[]} ids - Model IDs from the manifest. A prop's model number is its index.
 * @returns {PropModel[]} One model per ID.
 */
export function buildPropModels(ids) {
  return ids.map((id) => {
    const build = own(BUILDERS, id)

    if (!build || !propKind(id)) {
      throw new Error(`No prop model for "${id}"`)
    }

    const built = /** @type {any} */ (build())

    return built.isBufferGeometry ? { geometry: built, foliage: null } : built
  })
}
