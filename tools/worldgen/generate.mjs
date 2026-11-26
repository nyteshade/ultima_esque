// @ts-check

import { mkdir, writeFile } from 'node:fs/promises'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { placeSites } from './sites.mjs'
import { ploughFields } from './farms.mjs'
import { carveRivers } from './rivers.mjs'
import { layRoads } from './roads.mjs'
import { paintTerrain } from './terrain.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..')

/** Default seed of the committed meridian map. */
export const MERIDIAN_SEED = 20261124

/**
 * Generates the original meridian map: a wrapping tile grid plus named places.
 *
 * @param {number} [seed] - Generator seed.
 * @param {number} [size] - Map width and height, in tiles.
 * @returns {{ name: string, seed: number, width: number, height: number, world: string,
 *   places: import('./sites.mjs').Place[], gates: number[][] }} The map document.
 */
export function generateWorldMap(seed = MERIDIAN_SEED, size = 512) {
  const grid = paintTerrain(size, seed)

  carveRivers(grid, size, seed)

  const { places, gates } = placeSites(grid, size, seed)

  ploughFields(grid, size, places, seed)
  layRoads(grid, size, places, seed)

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
  const out = path.join(ROOT, 'data/worlds/meridian.json')
  const counts = new Map()

  for (const tile of Buffer.from(map.world, 'base64')) {
    counts.set(tile, (counts.get(tile) ?? 0) + 1)
  }

  await mkdir(path.dirname(out), { recursive: true })
  await writeFile(out, `${JSON.stringify(map, null, 2)}\n`)

  console.log(`wrote ${path.relative(ROOT, out)} (seed ${seed})`)
  console.log('tile counts:', Object.fromEntries([...counts].sort((a, b) => a[0] - b[0])))
  console.log(`places: ${map.places.length}, gates: ${map.gates.length}`)
}
