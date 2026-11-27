// @ts-check

import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import path from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { classifyGrid } from '../tools/precompute/classify.mjs'
import { decodeGrid, loadMapGrid } from '../tools/precompute/decode.mjs'
import { checkReferences, validateDocument } from '../tools/precompute/validate.mjs'
import { generateWorldMap, readConfig } from '../tools/worldgen/generate.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const readJson = async (/** @type {string} */ file) =>
  JSON.parse(await readFile(path.join(ROOT, file), 'utf8'))
const catalog = await readJson('metadata/terrain-catalog.json')
const tileTable = await readJson('metadata/games/meridian.tiles.json')
/** The size of the world, set in its config and nowhere else. */
const MAP_TILES = readConfig().mapTiles

test('the committed map is what the generator produces', async () => {
  assert.deepEqual(await readJson('data/worlds/meridian.json'), generateWorldMap())
})

test('the grid decodes to the size the world config sets and rejects a wrong size', async () => {
  const { grid, size } = await loadMapGrid(tileTable, 'world', ROOT, MAP_TILES)

  assert.equal(size, MAP_TILES)
  assert.equal(grid.length, MAP_TILES * MAP_TILES)
  assert.throws(() => decodeGrid(Buffer.alloc(10).toString('base64'), 256, 256), /expected 65536/)
  await assert.rejects(
    loadMapGrid(tileTable, 'world', ROOT, MAP_TILES / 2),
    new RegExp(`is a map ${MAP_TILES} tiles in width; the world config's mapTiles is `
      + `${MAP_TILES / 2}`),
  )
})

test('catalog and tile table validate and their references resolve', async () => {
  assert.deepEqual(await validateDocument('catalog', catalog), [])
  assert.deepEqual(await validateDocument('tileTable', tileTable), [])
  assert.deepEqual(checkReferences(tileTable, catalog), [])
})

test('schemas reject unknown keys and missing required fields', async () => {
  const extra = structuredClone(tileTable)
  const missing = structuredClone(tileTable)

  extra.tiles['4'].colour = 'green'
  delete missing.tiles['4'].verified

  assert.notDeepEqual(await validateDocument('tileTable', extra), [])
  assert.notDeepEqual(await validateDocument('tileTable', missing), [])
})

test('every tile number in the grid is in the tile table', async () => {
  const { grid, size } = await loadMapGrid(tileTable, 'world', ROOT, MAP_TILES)
  const used = new Set(grid)

  for (const tile of used) {
    assert.ok(tileTable.tiles[String(tile)], `tile ${tile} is missing from the tile table`)
  }

  const { tileCounts } = classifyGrid(grid, size, tileTable, catalog)

  assert.equal(tileCounts.reduce((a, b) => a + b), MAP_TILES * MAP_TILES)
})

test('an unknown tile number stops the build instead of becoming grass', async () => {
  const { grid, size } = await loadMapGrid(tileTable, 'world', ROOT, MAP_TILES)
  const broken = grid.slice()

  broken[5 * size + 7] = 200

  assert.throws(
    () => classifyGrid(broken, size, tileTable, catalog),
    /Tile number 200 at \(7, 5\) is not in the meridian tile table/,
  )
})

test('the three citadel tiles are one landmark with three parts', async () => {
  const { grid, size } = await loadMapGrid(tileTable, 'world', ROOT, MAP_TILES)
  const parts = classifyGrid(grid, size, tileTable, catalog).landmarkTiles
    .filter((tile) => tile.kind === 'citadel')

  assert.deepEqual(parts.map((tile) => tile.part).sort(), ['east', 'gate', 'west'])
})
