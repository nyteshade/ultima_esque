// @ts-check

import { readFileSync } from 'node:fs'
import { mkdir, writeFile } from 'node:fs/promises'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { footprintOf, loadFootprints } from '../sites/footprints.mjs'
import { surveyor } from './sites.mjs'
import { ploughFields } from './farms.mjs'
import { waysOver } from './passes.mjs'
import { carveRivers } from './rivers.mjs'
import { layRoads } from './roads.mjs'
import { paintTerrain } from './terrain.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..')

/**
 * The world config the map is generated for: it gives the size of the map and of a tile.
 */
export const CONFIG = 'metadata/config/world.meridian.json'

/**
 * Reads a world config.
 *
 * @param {string} [file] - Its path from the project root.
 * @returns {any} The parsed config.
 */
export function readConfig(file = CONFIG) {
  return JSON.parse(readFileSync(path.join(ROOT, file), 'utf8'))
}

/**
 * Reads what worldgen needs to know about sites: the size of a tile, each kind of
 * landmark's model and whether it is levelled as a yard, and each model's footprint.
 *
 * @returns {import('./sites.mjs').SiteRules} The rules sites are chosen by.
 */
function siteRules() {
  const config = readConfig()
  const { landmarks } = JSON.parse(readFileSync(path.join(ROOT, config.catalog), 'utf8'))
  const footprints = loadFootprints(ROOT)
  const spec = (/** @type {string} */ kind) => {
    if (!Object.hasOwn(landmarks, kind)) {
      throw new Error(`Landmark kind "${kind}" is missing from ${config.catalog}`)
    }

    return landmarks[kind]
  }

  return {
    footprintOf: (kind) => footprintOf(footprints, spec(kind).model),
    tileMeters: config.tileSizeMeters,
    gateKind: config.gateLandmark,
  }
}

/** Default seed of the committed meridian map. */
export const MERIDIAN_SEED = 20261124

/**
 * Generates the original meridian map: a wrapping tile grid plus named places.
 *
 * @param {number} [seed] - Generator seed.
 * @param {number} [size] - Map width and height, in tiles: by default `mapTiles` in the
 *   world config, the one place the size of the world is set.
 * @returns {{ name: string, seed: number, width: number, height: number, world: string,
 *   places: import('./sites.mjs').Place[], gates: number[][] }} The map document.
 */
export function generateWorldMap(seed = MERIDIAN_SEED, size = readConfig().mapTiles) {
  const rules = siteRules()
  const { grid, lie, moisture, ranges } = paintTerrain(size, seed)
  const survey = surveyor(grid, size, seed, rules)

  // The straits are bridged before the rivers are carved, so a strait's filled bank never
  // closes the mouth of a river.
  survey.bridge()
  carveRivers(grid, size, seed, rules.tileMeters, { lie, moisture })

  const settled = survey.settle()

  ploughFields(grid, size, settled.sites, settled.built, seed)
  layRoads(grid, size, settled.sites, settled.built, seed, rules.tileMeters,
    waysOver(ranges, size))

  const { places, gates } = survey.finish(settled)

  return {
    name: 'meridian',
    seed,
    width: size,
    height: size,
    world: Buffer.from(grid).toString('base64'),
    places,
    gates,
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const seed = process.argv[2] ? Number(process.argv[2]) : MERIDIAN_SEED
  const map = generateWorldMap(seed)
  // A second argument writes the map somewhere else, to try a change beside the
  // committed map.
  const out = path.resolve(ROOT, process.argv[3] ?? 'data/worlds/meridian.json')
  const counts = new Map()

  for (const tile of Buffer.from(map.world, 'base64')) {
    counts.set(tile, (counts.get(tile) ?? 0) + 1)
  }

  await mkdir(path.dirname(out), { recursive: true })
  await writeFile(out, `${JSON.stringify(map, null, 2)}\n`)

  console.log(`wrote ${path.relative(ROOT, out)} (seed ${seed})`)
  console.log('tile counts:', Object.fromEntries([...counts].sort((a, b) => a[0] - b[0])))
  console.log(`places: ${map.places.length}, gates: ${map.gates.length}`)

  console.log(Object.entries(Object.groupBy(map.places, (place) => place.kind))
    .map(([kind, list]) => `${kind} ${list?.length}`).join(', '))
}
