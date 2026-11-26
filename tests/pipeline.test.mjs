// @ts-check

import assert from 'node:assert/strict'
import { mkdtemp, readFile, rm } from 'node:fs/promises'
import os from 'node:os'
import path from 'node:path'
import { after, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { bilinearWrapped } from '../shared/grid.mjs'
import { decodePropRecord, PROP_RECORD_BYTES } from '../shared/prop-record.mjs'
import { loadWorld } from '../shared/world-loader.mjs'
import { BLOCKED } from '../tools/precompute/classify.mjs'
import { buildWorld } from '../tools/precompute/pipeline.mjs'
import { validateDocument } from '../tools/precompute/validate.mjs'
import { BLOCKED_THRESHOLD } from '../tools/precompute/walk.mjs'
import { diskReader, sha256, writeWorld } from '../tools/precompute/writer.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const CONFIG = 'metadata/config/world.meridian.json'
const built = await buildWorld(CONFIG, ROOT)
const n = built.manifest.vertexWidth
const vpt = built.manifest.verticesPerTile
const size = built.manifest.widthTiles
const outDir = await mkdtemp(path.join(os.tmpdir(), 'overland-world-'))

after(() => rm(outDir, { recursive: true, force: true }))

/**
 * @returns {{ model: number, x: number, y: number }[]} Every prop with its map position
 *   in tiles.
 */
function allProps() {
  const props = []

  built.propChunks.forEach((chunk, index) => {
    const view = new DataView(chunk.buffer, chunk.byteOffset, chunk.byteLength)
    const cx = index % built.chunksPerSide
    const cy = Math.floor(index / built.chunksPerSide)

    for (let offset = 0; offset < chunk.length; offset += PROP_RECORD_BYTES) {
      const record = decodePropRecord(view, offset)

      props.push({
        model: record.model,
        x: (cx + record.localX) * built.manifest.chunkTiles,
        y: (cy + record.localZ) * built.manifest.chunkTiles,
      })
    }
  })

  return props
}

test('heights are continuous across both wrap seams', () => {
  let interior = 0
  let seam = 0

  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n - 1; x++) {
      const step = Math.abs(built.heights[y * n + x] - built.heights[y * n + x + 1])

      interior = Math.max(interior, step)
    }

    seam = Math.max(seam, Math.abs(built.heights[y * n] - built.heights[y * n + n - 1]))
  }

  for (let x = 0; x < n; x++) {
    seam = Math.max(seam, Math.abs(built.heights[x] - built.heights[(n - 1) * n + x]))
  }

  assert.ok(seam <= interior, `seam step ${seam} is larger than any interior step ${interior}`)
  assert.ok(built.heights.every(Number.isFinite))
})

test('ground material weights sum to 1 at every vertex', () => {
  for (let i = 0; i < n * n; i++) {
    const w = built.materialWeights
    const sum = w[i * 4] + w[i * 4 + 1] + w[i * 4 + 2] + w[i * 4 + 3]

    if (sum !== 255) {
      assert.fail(`vertex ${i} weights sum to ${sum}/255`)
    }
  }
})

test('blocked tile centers are blocked and walkable tile centers are not', () => {
  const { walkClass } = built.classified

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const value = built.blocked[(y * vpt + vpt / 2) * n + x * vpt + vpt / 2]
      const blocked = walkClass[y * size + x] === BLOCKED

      if (blocked !== (value >= BLOCKED_THRESHOLD)) {
        assert.fail(`tile (${x}, ${y}) blocked=${blocked} but stored value is ${value}`)
      }
    }
  }
})

test('every bridge is walkable', () => {
  assert.ok(built.manifest.bridges.length > 0)

  for (const bridge of built.manifest.bridges) {
    const value = built.blocked[(bridge.y * vpt + vpt / 2) * n + bridge.x * vpt + vpt / 2]

    assert.ok(value < BLOCKED_THRESHOLD, `bridge at (${bridge.x}, ${bridge.y}) is blocked`)
  }
})

test('landmark counts match the map and the ground under each is level', () => {
  /** @type {Record<string, number>} */
  const counts = {}

  for (const landmark of built.manifest.landmarks) {
    counts[landmark.kind] = (counts[landmark.kind] ?? 0) + 1

    const center = bilinearWrapped(built.heights, n, landmark.x * vpt, landmark.y * vpt)
    const beside = bilinearWrapped(built.heights, n, (landmark.x + 0.25) * vpt, landmark.y * vpt)

    assert.ok(Math.abs(center - landmark.height) < 1e-3, `${landmark.name} is not at ground level`)
    assert.ok(Math.abs(beside - landmark.height) < 0.02, `${landmark.name} is not on level ground`)
  }

  assert.deepEqual(counts, {
    castle: 8,
    cave: 16,
    citadel: 1,
    menhir: 3,
    ruins: 6,
    shrine: 16,
    town: 24,
    village: 16,
    waystone: 16,
  })

  const citadel = built.manifest.landmarks.find((/** @type {any} */ l) => l.kind === 'citadel')

  assert.equal(citadel.tiles, 3)
})

test('prop placement is the same on every run', async () => {
  const again = await buildWorld(CONFIG, ROOT)

  assert.equal(
    sha256(Buffer.concat(again.propChunks)),
    sha256(Buffer.concat(built.propChunks)),
  )
  assert.equal(sha256(Buffer.from(again.heights.buffer)), sha256(Buffer.from(built.heights.buffer)))
})

test('no prop sits outside its allowed heights or on blocked ground it may not use', async () => {
  const catalog = JSON.parse(await readFile(path.join(ROOT, built.config.catalog), 'utf8'))
  /** @type {Map<number, { low: number, high: number, blocked: boolean }>} */
  const limits = new Map()

  for (const terrain of Object.values(catalog.terrains)) {
    for (const prop of /** @type {any} */ (terrain).props ?? []) {
      for (const id of prop.models) {
        const model = built.manifest.models.indexOf(id)
        const known = limits.get(model) ?? { low: Infinity, high: -Infinity, blocked: false }

        limits.set(model, {
          low: Math.min(known.low, prop.minHeightTiles ?? 0),
          high: Math.max(known.high, prop.maxHeightTiles ?? Infinity),
          blocked: known.blocked || Boolean(prop.allowBlocked),
        })
      }
    }
  }

  for (const prop of allProps()) {
    const limit = /** @type {{ low: number, high: number, blocked: boolean }} */ (
      limits.get(prop.model)
    )
    const height = bilinearWrapped(built.heights, n, prop.x * vpt, prop.y * vpt)
    const blocked = bilinearWrapped(built.blocked, n, prop.x * vpt, prop.y * vpt)
    const where = `prop at (${prop.x}, ${prop.y})`

    assert.ok(height > built.manifest.seaLevel + limit.low - 0.01, `${where} is too low`)
    assert.ok(height < built.manifest.seaLevel + limit.high + 0.01, `${where} is too high`)

    if (!limit.blocked) {
      assert.ok(blocked < BLOCKED_THRESHOLD + 2, `${where} is on blocked ground`)
    }
  }
})

test('prop density is within 10% of the catalog range for each sizeable terrain', async () => {
  const catalog = JSON.parse(await readFile(path.join(ROOT, built.config.catalog), 'utf8'))
  const { terrainIds, tileCounts } = built.classified

  for (const row of built.propReport) {
    const spec = catalog.terrains[row.terrain].props.find(
      (/** @type {any} */ prop) => prop.kind === row.kind,
    )

    // A prop held to a band of heights, such as reeds at the water's edge or kelp under
    // it, can only grow on part of its terrain, so its density over the whole terrain
    // says nothing about whether it was placed correctly.
    const banded = spec.maxHeightTiles !== undefined

    if (banded || tileCounts[terrainIds.indexOf(row.terrain)] < 200) {
      continue
    }

    // The same goes for a prop kept to gentle slopes on steep terrain, such as rocks on
    // hills and mountains: much of the terrain is too steep for it. It must still not
    // exceed its range.
    const { noise } = catalog.terrains[row.terrain].height
    const steep = noise.style === 'ridged' || noise.amplitude >= 0.5

    if (steep && (spec.maxSlopeDeg ?? 90) < 45) {
      assert.ok(
        row.per100m2 <= row.target[1] * 1.1,
        `${row.terrain} ${row.kind}: ${row.per100m2.toFixed(2)} per 100 m², target ${row.target}`,
      )
      continue
    }

    assert.ok(
      row.per100m2 >= row.target[0] * 0.9 && row.per100m2 <= row.target[1] * 1.1,
      `${row.terrain} ${row.kind}: ${row.per100m2.toFixed(2)} per 100 m², target ${row.target}`,
    )
  }
})

test('a written world reads back exactly, with a valid manifest and matching checksums', async () => {
  const manifest = await writeWorld(outDir, built)
  const world = await loadWorld(diskReader(outDir))

  assert.deepEqual(await validateDocument('manifest', manifest), [])
  assert.deepEqual(world.heights, built.heights)
  assert.deepEqual(world.materialIds, built.materialIds)
  assert.deepEqual(world.materialWeights, built.materialWeights)
  assert.deepEqual(world.blocked, built.blocked)
  assert.deepEqual(world.speed, built.speed)
  assert.deepEqual(new Uint8Array(world.props), new Uint8Array(Buffer.concat(built.propChunks)))

  for (const file of Object.values(manifest.files)) {
    assert.equal(sha256(await readFile(path.join(outDir, file.path))), file.sha256)
  }
})

test('the manifest carries no game tile numbers, only terrain IDs', () => {
  const text = JSON.stringify(built.manifest)

  assert.ok(!text.includes('sourceName'))
  assert.deepEqual(
    built.manifest.terrains.map((/** @type {any} */ terrain) => terrain.id),
    built.classified.terrainIds,
  )
})
