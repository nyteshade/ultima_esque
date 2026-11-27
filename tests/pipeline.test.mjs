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
import { FULL_RIVER_TILES, riverAbove } from '../tools/precompute/channels.mjs'
import { BLOCKED } from '../tools/precompute/classify.mjs'
import { inSiteFrame, outsideRect } from '../tools/precompute/sites.mjs'
import { toMap } from '../tools/sites/facing.mjs'
import {
  APRON_METERS, CLEARING_METERS, DRY_FREEBOARD, MONUMENT_SLOPE, MOST_CUT_OR_FILL, YARD_SLOPE,
} from '../tools/sites/ground-rules.mjs'
import { buildWorld } from '../tools/precompute/pipeline.mjs'
import { standsOf } from '../tools/precompute/stands.mjs'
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
const tileTable = JSON.parse(await readFile(path.join(ROOT, built.config.tileTable), 'utf8'))
const mapSource = tileTable.maps.find((/** @type {any} */ entry) => entry.id === built.config.map)
/** The map document the world was built from: its places and waystones. */
const mapDocument = JSON.parse(await readFile(path.join(ROOT, mapSource.source.path), 'utf8'))
/** How many walled settlements the map document places. */
const WALLED_COUNT = mapDocument.places.filter((/** @type {any} */ place) => place.facing).length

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
  // A settlement's wall is built into the walk grid across tiles that are open by
  // their own kind; the tests of walls below hold those. Here every tile clear of a
  // walled footprint is held to its kind.
  const walled = (/** @type {number} */ tx, /** @type {number} */ ty) =>
    built.sites.some((site) => {
      const own = inSiteFrame(site, size, tx + 0.5, ty + 0.5)

      return site.footprint.wall
        && outsideRect(own.x, own.z, site.halfWidth + 1, site.halfDepth + 1) === 0
    })

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      if (walled(x, y)) {
        continue
      }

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

    assert.ok(Math.abs(center - landmark.height) < 1e-3, `${landmark.name} is not at ground level`)
  }

  /** @type {Record<string, number>} */
  const placed = { [built.config.gateLandmark]: mapDocument.gates.length }

  for (const place of mapDocument.places) {
    placed[place.kind] = (placed[place.kind] ?? 0) + 1
  }

  assert.deepEqual(counts, placed)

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

    // A prop that grows in a stand is as thick as its range only in the stand's body:
    // the next test measures it there.
    if (banded || spec.stand || tileCounts[terrainIds.indexOf(row.terrain)] < 200) {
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

/**
 * @param {import('../tools/precompute/sites.mjs').Site} site - A site.
 * @param {number} x - A point in its own frame, in meters across its front.
 * @param {number} z - The point, in meters out through its front.
 * @returns {number[]} The point on the vertex grid, `[vx, vy]`.
 */
function vertexAt(site, x, z) {
  const ts = built.manifest.tileSizeMeters
  const off = toMap(site.turn, x / ts, z / ts)

  return [(site.x + off.x) * vpt, (site.y + off.y) * vpt]
}

test('the ground under every footprint is one gentle plane, dry, and close to what was there', () => {
  const ts = built.manifest.tileSizeMeters
  const settlements = built.sites.filter((site) => site.ground === 'yard')

  assert.equal(settlements.length, WALLED_COUNT)

  built.sites.forEach((site, at) => {
    const grade = built.grades[at]
    const mostSlope = site.ground === 'yard' ? YARD_SLOPE : MONUMENT_SLOPE
    // A footprint's edge falls between two vertices, the outer of them already on the
    // apron, so the plane is looked for a step of the grid inside the edge.
    const halfWidth = Math.max(0, site.halfWidth * ts - ts / vpt)
    const halfDepth = Math.max(0, site.halfDepth * ts - ts / vpt)
    let worst = 0
    let lowest = Infinity

    assert.ok(grade.slope <= mostSlope + 1e-12, `${site.name} slopes ${grade.slope}`)

    // The stored ground is the plane itself: from corner to corner no point of it is
    // farther from the plane through its middle than the grid's rounding.
    for (let z = -halfDepth; z <= halfDepth; z += halfDepth / 8 + 1e-9) {
      for (let x = -halfWidth; x <= halfWidth; x += halfWidth / 8 + 1e-9) {
        const [vx, vy] = vertexAt(site, x, z)
        const height = bilinearWrapped(built.heights, n, vx, vy) * ts
        const fall = Math.abs(height - grade.height * ts)

        worst = Math.max(worst, fall - mostSlope * Math.hypot(x, z))
        lowest = Math.min(lowest, height)
      }
    }

    assert.ok(worst < 0.01, `${site.name}: its ground leaves the plane by ${worst.toFixed(3)} m`)

    if (site.ground === 'yard') {
      assert.ok(
        lowest >= (built.manifest.seaLevel * ts) + DRY_FREEBOARD - 0.2,
        `${site.name}: its ground comes down to ${lowest.toFixed(2)} m above the sea`,
      )
      assert.ok(
        grade.cutOrFill <= MOST_CUT_OR_FILL,
        `${site.name} is cut or filled ${grade.cutOrFill} m`,
      )
      assert.equal(grade.wet, 0, `${site.name}: levelling reached ground under water`)
    }
  })
})

test('no settlement stands in or beside water, and its apron meets the natural ground', () => {
  const ts = built.manifest.tileSizeMeters

  for (const site of built.sites.filter((candidate) => candidate.ground === 'yard')) {
    const halfWidth = site.halfWidth * ts + APRON_METERS
    const halfDepth = site.halfDepth * ts + APRON_METERS

    for (let z = -halfDepth; z <= halfDepth; z += 2.5) {
      for (let x = -halfWidth; x <= halfWidth; x += 2.5) {
        const [vx, vy] = vertexAt(site, x, z)

        assert.ok(
          bilinearWrapped(built.heights, n, vx, vy) > built.manifest.seaLevel,
          `${site.name}: the ground at (${x}, ${z}) m of it is under water`,
        )
      }
    }
  }
})

test('a settlement is walled in the walk grid and open at its gate', () => {
  const ts = built.manifest.tileSizeMeters
  const closed = (/** @type {import('../tools/precompute/sites.mjs').Site} */ site,
    /** @type {number} */ x, /** @type {number} */ z) => {
    const [vx, vy] = vertexAt(site, x, z)

    return bilinearWrapped(built.blocked, n, vx, vy) >= BLOCKED_THRESHOLD
  }
  let walled = 0

  for (const site of built.sites) {
    const { plan, wall, gate } = site.footprint

    if (site.ground !== 'yard' || !plan || !wall || !gate) {
      continue
    }

    walled++

    const lineX = plan.width / 2 - wall.thickness / 2
    const lineZ = plan.depth / 2 - wall.thickness / 2

    // Straight in through the gate, from the road to the yard.
    for (let z = lineZ + 10; z >= lineZ - 10; z -= 0.25) {
      assert.ok(!closed(site, gate.at, z), `${site.name}: its gateway is closed at z = ${z}`)
    }

    // Round the wall's own line, but for the gateway.
    for (let along = -lineX; along <= lineX; along += 0.5) {
      assert.ok(closed(site, along, -lineZ), `${site.name}: its back wall is open at x = ${along}`)

      if (Math.abs(along - gate.at) > 6) {
        assert.ok(
          closed(site, along, lineZ),
          `${site.name}: its front wall is open at x = ${along}`,
        )
      }
    }

    for (let along = -lineZ; along <= lineZ; along += 0.5) {
      assert.ok(closed(site, -lineX, along), `${site.name}: its west wall is open at z = ${along}`)
      assert.ok(closed(site, lineX, along), `${site.name}: its east wall is open at z = ${along}`)
    }

    // The yard itself is open: its middle, and a pace inside the wall all round.
    assert.ok(!closed(site, 0, 0), `${site.name}: its middle is closed`)
    assert.ok(!closed(site, lineX - 5, lineZ - 5) && !closed(site, -lineX + 5, -lineZ + 5))

    const landmark = built.manifest.landmarks.find((/** @type {any} */ l) => l.name === site.name)
    const [gx, gy] = vertexAt(site, gate.at, plan.depth / 2)

    assert.equal(landmark.collisionRadiusTiles, 0)
    assert.ok(Math.abs(landmark.gate.x * vpt - gx) < 1e-6)
    assert.ok(Math.abs(landmark.gate.y * vpt - gy) < 1e-6)
    assert.equal(landmark.gate.widthTiles, gate.width / ts)
  }

  assert.equal(walled, WALLED_COUNT)
})

test('a settlement\'s ground is packed earth inside its wall, with a trodden way out of its gate', () => {
  const ts = built.manifest.tileSizeMeters
  const yard = built.classified.terrainIds.indexOf('yard')
  const road = built.classified.terrainIds.indexOf('road')
  const strongest = (/** @type {import('../tools/precompute/sites.mjs').Site} */ site,
    /** @type {number} */ x, /** @type {number} */ z) => {
    const [vx, vy] = vertexAt(site, x, z)
    const i = (Math.round(vy) % n) * n + (Math.round(vx) % n)

    return built.materialIds[i * 4]
  }

  for (const site of built.sites) {
    const { plan, gate } = site.footprint

    if (site.ground !== 'yard' || !plan || !gate) {
      continue
    }

    for (let z = -plan.depth / 2 + 2; z <= plan.depth / 2 - 2; z += 5) {
      for (let x = -plan.width / 2 + 2; x <= plan.width / 2 - 2; x += 5) {
        assert.equal(strongest(site, x, z), yard, `${site.name}: no packed earth at (${x}, ${z}) m`)
      }
    }

    // Outside the wall and its skirt the country begins again.
    assert.notEqual(strongest(site, plan.width / 2 + 8, 0), yard)
    assert.notEqual(strongest(site, 0, -plan.depth / 2 - 8), yard)

    // From the gate out to where the road begins.
    for (let z = plan.depth / 2 + 5; z <= site.halfDepth * ts + 5; z += 2.5) {
      assert.equal(
        strongest(site, gate.at, z), road, `${site.name}: no way out of its gate at z = ${z}`,
      )
    }
  }
})

test('no tree or rock of the world stands on a settlement or within a crown of its footprint', () => {
  const ts = built.manifest.tileSizeMeters
  const yards = built.sites.filter((site) => site.ground === 'yard')

  for (const prop of allProps()) {
    for (const site of yards) {
      const own = inSiteFrame(site, size, prop.x, prop.y)

      if (Math.abs(own.x) < 12 && Math.abs(own.z) < 12) {
        assert.ok(
          outsideRect(own.x, own.z, site.halfWidth, site.halfDepth) * ts >= CLEARING_METERS - 0.5,
          `a prop stands ${prop.x}, ${prop.y}, on or beside ${site.name}`,
        )
      }
    }
  }
})

test('every landmark says which way it faces, and a settlement faces square to the map', () => {
  for (const landmark of built.manifest.landmarks) {
    const walled = ['town', 'village', 'castle', 'citadel'].includes(landmark.kind)

    assert.equal(Boolean(landmark.gate), walled, landmark.name)
    assert.equal(landmark.footprintTiles, Math.max(landmark.widthTiles, landmark.depthTiles))

    if (walled) {
      assert.ok(['south', 'east', 'north', 'west'].includes(landmark.facing), landmark.name)
      assert.ok(
        landmark.widthTiles >= 6 && landmark.depthTiles >= 5,
        `${landmark.name} is not at true scale`,
      )
    }
  }
})

test('a forest is as thick as its catalog says in its body, opener at its edge, and clear of the roads', async () => {
  const catalog = JSON.parse(await readFile(path.join(ROOT, built.config.catalog), 'utf8'))
  const { terrainIds, terrainIndex } = built.classified
  const stands = standsOf(built.classified, catalog, built.config)
  const road = terrainIds.indexOf('road')
  // The road's share of the ground at the vertex nearest a point, from the four stored.
  const roadAt = (/** @type {number} */ px, /** @type {number} */ py) => {
    const i = (Math.round(py * vpt) % n) * n + (Math.round(px * vpt) % n)
    let share = 0

    for (let slot = 0; slot < 4; slot++) {
      share += built.materialIds[i * 4 + slot] === road
        ? built.materialWeights[i * 4 + slot] / 255
        : 0
    }

    return share
  }
  // Nothing grows where the road has more than this share of the ground (props.mjs), and
  // the nearest vertex's share can be a little over that of the point itself.
  const ROAD_SHARE = 0.5
  const props = allProps()
  const tileArea = built.manifest.tileSizeMeters ** 2
  /** Square meters in a hectare. */
  const HECTARE = 10000

  for (const [t, id] of terrainIds.entries()) {
    const spec = (catalog.terrains[id].props ?? []).find((/** @type {any} */ prop) => prop.stand === 'forest')

    if (!spec) {
      continue
    }

    const models = new Set(spec.models.map((/** @type {string} */ model) =>
      built.manifest.models.indexOf(model)))
    const perTile = new Uint16Array(size * size)
    const whole = (/** @type {number} */ x, /** @type {number} */ y) => [-1, 0, 1].every((dy) =>
      [-1, 0, 1].every((dx) =>
        terrainIndex[((y + dy + size) % size) * size + (x + dx + size) % size] === t))

    for (const prop of props) {
      const x = Math.floor(prop.x) % size
      const y = Math.floor(prop.y) % size

      if (models.has(prop.model) && terrainIndex[y * size + x] === t) {
        perTile[y * size + x]++
        assert.ok(roadAt(prop.x, prop.y) <= ROAD_SHARE,
          `a tree stands in the road at (${prop.x}, ${prop.y})`)
      }
    }

    let closed = 0
    let closedTrees = 0
    let edge = 0
    let edgeTrees = 0

    for (let y = 0; y < size; y++) {
      for (let x = 0; x < size; x++) {
        const thick = stands('forest', x + 0.5, y + 0.5)

        if (terrainIndex[y * size + x] === t && thick >= 0.99 && whole(x, y)) {
          closed++
          closedTrees += perTile[y * size + x]
        }
        else if (terrainIndex[y * size + x] === t && thick <= 0.5) {
          edge++
          edgeTrees += perTile[y * size + x]
        }
      }
    }

    const per100m2 = closedTrees / (closed * tileArea / 100)

    assert.ok(closed > 100, `${id}: only ${closed} tiles of closed forest`)
    assert.ok(
      per100m2 >= spec.densityPer100m2[0] * 0.9 && per100m2 <= spec.densityPer100m2[1] * 1.1,
      `${id}: ${(per100m2 * HECTARE / 100).toFixed(0)} trees a hectare in the closed forest, `
      + `the catalog's range is ${spec.densityPer100m2.map((/** @type {number} */ d) => d * HECTARE / 100).join(' to ')}`,
    )
    assert.ok(edgeTrees / edge < 0.6 * closedTrees / closed,
      `${id}: the forest's edge is as thick as its body`)
  }
})

test('a river is water from its brook to its mouth, and deepens and widens downstream', async () => {
  const catalog = JSON.parse(await readFile(path.join(ROOT, built.config.catalog), 'utf8'))
  const { terrainIds, terrainIndex } = built.classified
  const river = terrainIds.indexOf('river')
  const above = riverAbove(built.classified, (t) => t === river || terrainIds[t] === 'bridge')
  const brooks = []
  const rivers = []

  assert.ok(catalog.terrains.river.height.channel)

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      if (terrainIndex[y * size + x] !== river) {
        continue
      }

      const height = built.heights[(y * vpt + vpt / 2) * n + x * vpt + vpt / 2]

      assert.ok(height < built.manifest.seaLevel, `the river at (${x}, ${y}) is dry`)
      ;(above[y * size + x] <= 3 ? brooks : above[y * size + x] >= FULL_RIVER_TILES ? rivers : [])
        .push(height)
    }
  }

  const median = (/** @type {number[]} */ list) => list.sort((a, b) => a - b)[list.length >> 1]

  assert.ok(brooks.length > 10 && rivers.length > 10)
  assert.ok(median(brooks) > median(rivers),
    `a brook's bed (${median(brooks)}) is no shallower than a river's (${median(rivers)})`)
})
