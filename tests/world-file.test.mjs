// @ts-check

import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFile } from 'node:fs/promises'
import path from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { bilinearGrid, bilinearWrapped } from '../shared/grid.mjs'
import { float32FromLittleEndian, float32ToLittleEndian } from '../shared/little-endian.mjs'
import { checkManifest } from '../shared/manifest-check.mjs'
import { PROP_RECORD_BYTES } from '../shared/prop-record.mjs'
import { loadWorld } from '../shared/world-loader.mjs'
import { createWorldSampler } from '../shared/world-sampler.mjs'
import { validateDocument } from '../tools/precompute/validate.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')

/** Heights of the made-up world, row-major: three across, two down. A float32 holds each. */
const HEIGHTS = [0.5, -1.25, 3, 1024, -8, 0.125]

/**
 * Builds a small world in memory: three vertices across and two down, one per tile, so
 * that across and down cannot be mistaken for each other.
 *
 * @param {Record<string, unknown>} [changes] - Manifest entries to replace.
 * @returns {{ manifest: any, files: Record<string, ArrayBuffer>,
 *   read: (file: string) => Promise<ArrayBuffer> }} The manifest, the binaries by file
 *   name, and a reader for `loadWorld` that serves both.
 */
function tinyWorld(changes = {}) {
  const vertices = HEIGHTS.length
  const heights = new DataView(new ArrayBuffer(vertices * 4))

  HEIGHTS.forEach((height, index) => heights.setFloat32(index * 4, height, true))

  /** @type {Record<string, ArrayBuffer>} */
  const files = {
    'heights.f32': heights.buffer,
    'materials.u8': Uint8Array.from({ length: vertices * 8 }, (_, index) => index).buffer,
    'walk.u8': Uint8Array.from(
      { length: vertices * 2 }, (_, index) => (index < vertices ? index * 20 : index - vertices),
    ).buffer,
    'props.bin': new Uint8Array(PROP_RECORD_BYTES).buffer,
  }
  const entry = (/** @type {string} */ file) => ({
    path: file,
    bytes: files[file].byteLength,
    sha256: createHash('sha256').update(new Uint8Array(files[file])).digest('hex'),
    format: '',
  })
  const sha = '0'.repeat(64)
  const manifest = {
    format: 'overland-world',
    version: 1,
    game: 'tiny',
    map: 'world',
    widthTiles: 3,
    heightTiles: 2,
    tileSizeMeters: 10,
    verticesPerTile: 1,
    vertexWidth: 3,
    vertexHeight: 2,
    seaLevel: 0,
    wrap: { x: true, y: true },
    chunkTiles: 1,
    terrains: Array.from({ length: vertices * 4 }, (_, index) => (
      { id: `terrain${index}`, material: 'grass', color: '#6f9a47' })),
    speedClasses: Array.from({ length: vertices }, (_, index) => (
      { id: `pace${index}`, multiplier: 1 })),
    models: [],
    landmarks: [],
    bridges: [],
    files: {
      heights: entry('heights.f32'),
      materials: entry('materials.u8'),
      walk: entry('walk.u8'),
      props: entry('props.bin'),
    },
    propChunks: [{ cx: 0, cy: 0, offset: 0, count: 1 }],
    propRecordBytes: PROP_RECORD_BYTES,
    inputs: {
      mapSha256: sha,
      tileTableSha256: sha,
      catalogSha256: sha,
      configSha256: sha,
      footprintsSha256: sha,
      source: {},
    },
    ...changes,
  }

  return {
    manifest,
    files,
    read: async (file) => (file === 'manifest.json'
      ? /** @type {ArrayBuffer} */ (Uint8Array.from(Buffer.from(JSON.stringify(manifest))).buffer)
      : files[file]),
  }
}

test('a small valid world loads, and its manifest passes the schema', async () => {
  const tiny = tinyWorld()
  const world = await loadWorld(tiny.read)

  assert.deepEqual(Array.from(world.heights), HEIGHTS)
  assert.equal(world.blocked[1], 20)
  assert.equal(world.speed[5], 5)
  assert.deepEqual(await validateDocument('manifest', tiny.manifest), [])
})

test('a binary with one changed byte is refused by its checksum', async () => {
  const tiny = tinyWorld()

  new Uint8Array(tiny.files['walk.u8'])[3] ^= 1

  await assert.rejects(
    loadWorld(tiny.read),
    new RegExp(`^Error: walk: SHA-256 is [0-9a-f]{64}, manifest says ${
      tiny.manifest.files.walk.sha256}$`),
  )
})

test('a binary the grid does not fit is refused, naming what was found', async () => {
  const tiny = tinyWorld({ widthTiles: 4, vertexWidth: 4 })

  await assert.rejects(
    loadWorld(tiny.read),
    /^Error: heights bytes: found 24, the manifest's sizes need 32$/,
  )
})

test('a grid that names a terrain or a pace the manifest does not list is refused', async () => {
  const fewTerrains = tinyWorld()
  const fewPaces = tinyWorld()

  fewTerrains.manifest.terrains.length = 20
  fewPaces.manifest.speedClasses.length = 3

  await assert.rejects(
    loadWorld(fewTerrains.read),
    /^Error: the grid names terrain 23, and the manifest lists only 20$/,
  )
  await assert.rejects(
    loadWorld(fewPaces.read),
    /^Error: the grid names speed class 5, and the manifest lists only 3$/,
  )
})

test('heights are read as little-endian whatever byte order the host has', () => {
  const bytes = new DataView(new ArrayBuffer(HEIGHTS.length * 4))

  HEIGHTS.forEach((height, index) => bytes.setFloat32(index * 4, height, true))

  // The second argument is the host's byte order: `false` takes the path a big-endian
  // host takes, which reads each value byte by byte and so is right on any host.
  assert.deepEqual(Array.from(float32FromLittleEndian(bytes.buffer, false)), HEIGHTS)
  assert.deepEqual(Array.from(float32FromLittleEndian(bytes.buffer, true)), HEIGHTS)

  for (const hostIsLittleEndian of [false, true]) {
    const written = float32ToLittleEndian(Float32Array.from(HEIGHTS), hostIsLittleEndian)

    assert.deepEqual(Array.from(written), Array.from(new Uint8Array(bytes.buffer)))
  }
})

test('a manifest no rule could work with is refused at load and by the schema', async () => {
  /** @type {[Record<string, unknown>, RegExp][]} */
  const refused = [
    [{ tileSizeMeters: 0 }, /tileSizeMeters is 0, expected a number above 0/],
    [{ tileSizeMeters: -10 }, /tileSizeMeters is -10, expected a number above 0/],
    [{ heightTiles: 0, vertexHeight: 0 }, /heightTiles is 0, expected a whole number of 1 or more/],
    [{ widthTiles: 0, vertexWidth: 0 }, /widthTiles is 0, expected a whole number of 1 or more/],
    [{ verticesPerTile: 0 }, /verticesPerTile is 0, expected a whole number of 1 or more/],
    [{ chunkTiles: 0 }, /chunkTiles is 0, expected a whole number of 1 or more/],
  ]

  for (const [changes, message] of refused) {
    const tiny = tinyWorld(changes)

    await assert.rejects(loadWorld(tiny.read), message, JSON.stringify(changes))
    assert.notDeepEqual(
      await validateDocument('manifest', tiny.manifest), [], JSON.stringify(changes),
    )
  }

  // What the schema cannot say, because it takes two entries to see it.
  assert.throws(
    () => checkManifest(tinyWorld({ vertexWidth: 5 }).manifest),
    /vertexWidth is 5, expected widthTiles times verticesPerTile, 3/,
  )
  assert.throws(
    () => checkManifest(tinyWorld({ chunkTiles: 2 }).manifest),
    /widthTiles is 3, expected a whole number of chunks of 2 tiles/,
  )
  assert.throws(
    () => checkManifest(tinyWorld({ wrap: { x: true } }).manifest),
    /wrap\.y is undefined, expected true or false/,
  )
  assert.throws(
    () => checkManifest(tinyWorld({ seaLevel: Infinity }).manifest),
    /seaLevel is Infinity, expected a finite number/,
  )
})

test('the built Meridian manifest passes the loader\'s own check', async () => {
  const file = path.join(ROOT, 'build/worlds/meridian/manifest.json')
  const text = await readFile(file, 'utf8').catch(() => null)

  if (text === null) {
    return
  }

  checkManifest(JSON.parse(text))
})

test('the sampler reads a grid that is wider than it is high, row by row', async () => {
  const sampler = createWorldSampler(await loadWorld(tinyWorld().read))

  // One vertex per tile, three across and two down.
  HEIGHTS.forEach((height, index) => {
    assert.equal(sampler.heightAt(index % 3, Math.floor(index / 3)), height)
  })
  assert.equal(sampler.speedClassAt(2, 1), 5)
  assert.equal(sampler.terrainAt(1, 1), 4 * 4)

  // Both axes wrap: one map across is three tiles, one map down is two.
  assert.equal(sampler.heightAt(3, 0), HEIGHTS[0])
  assert.equal(sampler.heightAt(0, 2), HEIGHTS[0])
  assert.equal(sampler.heightAt(-1, -1), HEIGHTS[5])
  assert.equal(sampler.heightAt(2.5, 0), (HEIGHTS[2] + HEIGHTS[0]) / 2)
})

test('an axis that does not wrap holds its edge value beyond the edge', async () => {
  const across = createWorldSampler(
    await loadWorld(tinyWorld({ wrap: { x: false, y: true } }).read),
  )
  const down = createWorldSampler(
    await loadWorld(tinyWorld({ wrap: { x: true, y: false } }).read),
  )

  // Past the east edge the last column holds; it does not blend back to the first.
  assert.equal(across.heightAt(2.5, 0), HEIGHTS[2])
  assert.equal(across.heightAt(3, 0), HEIGHTS[2])
  assert.equal(across.heightAt(-0.5, 1), HEIGHTS[3])
  assert.equal(across.heightAt(1e9, 1), HEIGHTS[5])
  assert.equal(across.heightAt(Infinity, 1), HEIGHTS[5])
  assert.equal(across.speedClassAt(40, 0), 2)
  assert.equal(across.terrainAt(-40, 1), 3 * 4)
  // The other axis of the same world still wraps.
  assert.equal(across.heightAt(1, 2), HEIGHTS[1])
  assert.equal(across.heightAt(1, 1.5), (HEIGHTS[4] + HEIGHTS[1]) / 2)

  assert.equal(down.heightAt(1, 1.5), HEIGHTS[4])
  assert.equal(down.heightAt(1, -7), HEIGHTS[1])
  assert.equal(down.heightAt(3, 0), HEIGHTS[0])
  assert.equal(down.blockedAt(0, 5), 3 * 20 / 256)
  assert.ok(Number.isNaN(down.heightAt(NaN, 0)))
  assert.equal(down.terrainAt(0, NaN), undefined)
})

test('the general grid lookup agrees with the square wrapping one', () => {
  const field = Float32Array.from({ length: 25 }, (_, index) => Math.sin(index) * 3)
  const axis = { size: 5, wraps: true }

  for (const [x, y] of [[0, 0], [4.5, 4.5], [-0.25, 7.75], [12.125, -3.5], [4.999, 0.001]]) {
    assert.equal(bilinearGrid(field, axis, axis, x, y), bilinearWrapped(field, 5, x, y))
  }
})

test('a sampler refuses a world whose grids do not fit its manifest', () => {
  const manifest = { vertexWidth: 3, vertexHeight: 2, verticesPerTile: 1 }
  const world = /** @type {any} */ ({
    manifest: { ...manifest, wrap: { x: true, y: true } },
    heights: new Float32Array(5),
    blocked: new Uint8Array(6),
    speed: new Uint8Array(6),
    materialIds: new Uint8Array(24),
  })

  assert.throws(() => createWorldSampler(world), /heights: found 5, the manifest's sizes need 6/)
  assert.throws(
    () => createWorldSampler({ ...world, manifest }),
    /wrap\.x is undefined, expected true or false/,
  )
})

test('a landmark must face one of eight ways, be turned to match, and cover some ground', async () => {
  const landmark = {
    kind: 'town',
    model: 'town',
    name: 'Testby',
    x: 1.5,
    y: 0.5,
    rotation: Math.PI / 2,
    facing: 'east',
    height: 0.2,
    widthTiles: 12.38,
    depthTiles: 10.38,
    footprintTiles: 12.38,
    riseTiles: 1.714,
    gate: { x: 2, y: 0.5, widthTiles: 0.3 },
    collisionRadiusTiles: 0,
    visibleFromTiles: 96,
    tiles: 1,
  }
  const good = tinyWorld({ landmarks: [landmark] })

  await loadWorld(good.read)
  assert.deepEqual(await validateDocument('manifest', good.manifest), [])

  for (const [changes, refusal] of /** @type {[object, RegExp][]} */ ([
    [{ facing: 'up' }, /landmarks\.facing is up, expected one of south, south-east/],
    [
      { rotation: 0 },
      /landmarks\.rotation is 0, expected the turn of its facing, 1\.5707963267948966/,
    ],
    [{ widthTiles: 0 }, /landmarks\.widthTiles is 0, expected a number above 0/],
    [{ depthTiles: undefined }, /landmarks\.depthTiles is undefined, expected a number above 0/],
    [
      { facing: 'south-east', rotation: Math.PI / 4 },
      /landmarks\.facing is south-east, expected south, east, north or west for a place with a/,
    ],
  ])) {
    const bad = tinyWorld({ landmarks: [{ ...landmark, ...changes }] })

    await assert.rejects(loadWorld(bad.read), refusal)
  }

  // A lone landmark has no gate, and may face any of the eight ways.
  const lone = Object.fromEntries(Object.entries(landmark).filter(([name]) => name !== 'gate'))
  const turned = tinyWorld({
    landmarks: [{ ...lone, facing: 'north-west', rotation: 5 * (Math.PI / 4) }],
  })

  await loadWorld(turned.read)
  assert.deepEqual(await validateDocument('manifest', turned.manifest), [])
  assert.notDeepEqual(
    await validateDocument('manifest', tinyWorld({ landmarks: [{ ...lone, facing: undefined }] }).manifest),
    [],
  )
})
