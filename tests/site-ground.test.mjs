// @ts-check

import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import path from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { groundHalves } from '../shared/landmark-ground.mjs'
import { millSite } from '../renderer/mill-site.js'
import { harbourShore } from '../renderer/harbour-site.js'
import { climateAround } from '../renderer/interiors/climate.js'
import { AS_BUILT, fitToGround, stretchedAbout } from '../renderer/models/landmarks/true-scale.js'
import {
  FACINGS, facingStep, facingTurn, GATE_FACINGS, toMap, toOwn,
} from '../tools/sites/facing.mjs'
import { footprintOf, FOOTPRINTS_PATH, loadFootprints } from '../tools/sites/footprints.mjs'
import {
  APRON_METERS, APRON_SLOPE, MOST_CUT_OR_FILL, WATER_KEEP_OFF_METERS,
} from '../tools/sites/ground-rules.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const footprints = loadFootprints(ROOT)

test('the table of footprints has a row for every landmark model of the catalog', async () => {
  const catalog = JSON.parse(await readFile(path.join(ROOT, 'metadata/terrain-catalog.json'), 'utf8'))

  for (const [kind, spec] of Object.entries(catalog.landmarks)) {
    const footprint = footprintOf(footprints, /** @type {any} */ (spec).model)

    assert.ok(footprint.halfWidth > 0 && footprint.halfDepth > 0 && footprint.rise > 0, kind)
    // What is levelled as a yard is walled, and its gate is in its wall.
    assert.equal(Boolean(footprint.wall && footprint.gate && footprint.plan),
      /** @type {any} */ (spec).ground === 'yard', kind)

    if (footprint.plan && footprint.gate) {
      assert.ok(footprint.halfWidth >= footprint.plan.width / 2, kind)
      assert.ok(
        Math.abs(footprint.gate.at) + footprint.gate.width / 2 < footprint.plan.width / 2, kind,
      )
    }
  }

  assert.throws(() => footprintOf(footprints, 'pagoda'),
    new RegExp(`${FOOTPRINTS_PATH} has no row for the model "pagoda"`))
})

test('a town is at true scale: over a hundred meters across, not one tile', () => {
  const town = footprintOf(footprints, 'town')

  assert.ok(2 * town.halfWidth > 100 && 2 * town.halfDepth > 80)
  assert.ok(2 * footprintOf(footprints, 'village').halfWidth >= 60)
})

test('the eight facings turn an eighth at a time, and a frame turns with its landmark', () => {
  assert.equal(FACINGS.length, 8)
  assert.deepEqual(GATE_FACINGS.map(facingStep), [
    { x: 0, y: 1 }, { x: 1, y: 0 }, { x: 0, y: -1 }, { x: -1, y: 0 },
  ])
  assert.equal(facingTurn('east'), Math.PI / 2)
  assert.equal(facingTurn('south-west'), 7 * (Math.PI / 4))
  assert.throws(() => facingTurn('up'), /"up" is no facing/)

  // A gate at the front of a place that looks east is east of its middle.
  const gate = toMap(facingTurn('east'), 0, 5)

  assert.ok(Math.abs(gate.x - 5) < 1e-12 && Math.abs(gate.y) < 1e-12)

  for (const facing of FACINGS) {
    const there = toMap(facingTurn(facing), 3, -7)
    const back = toOwn(facingTurn(facing), there.x, there.y)

    assert.ok(Math.abs(back.x - 3) < 1e-12 && Math.abs(back.z + 7) < 1e-12, facing)
  }
})

test('a place that looks east or west lies with its depth along the map\'s x', () => {
  const town = { widthTiles: 12.38, depthTiles: 10.38 }

  assert.deepEqual(groundHalves({ ...town, facing: 'south' }), { halfX: 6.19, halfY: 5.19 })
  assert.deepEqual(groundHalves({ ...town, facing: 'west' }), { halfX: 5.19, halfY: 6.19 })
  assert.deepEqual(groundHalves({}), { halfX: 0, halfY: 0 })
})

test('the apron\'s figures hold together', () => {
  assert.equal(MOST_CUT_OR_FILL, APRON_METERS * APRON_SLOPE / 1.5)
  assert.ok(WATER_KEEP_OFF_METERS > APRON_METERS, 'water is kept beyond the apron')
})

test('a village\'s mill stands behind it, outside its wall, whichever way its gate looks', () => {
  const sampler = /** @type {any} */ ({ heightAt: () => 0.2, blockedAt: () => 0 })
  const village = { kind: 'village', x: 100.5, y: 50.5, widthTiles: 7, depthTiles: 6 }

  for (const [facing, behind] of /** @type {[string, number[]][]} */ ([
    ['south', [0, -1]], ['north', [0, 1]], ['east', [-1, 0]], ['west', [1, 0]],
  ])) {
    const mill = /** @type {{ x: number, y: number }} */ (
      millSite({ seaLevel: 0 }, sampler, { ...village, facing }))
    const { halfX, halfY } = groundHalves({ ...village, facing })
    const out = (mill.x - village.x) * behind[0] + (mill.y - village.y) * behind[1]

    assert.ok(
      out > (behind[0] === 0 ? halfY : halfX) + 1.3, `${facing}: the mill is ${out} tiles behind`,
    )
  }
})

test('a pier is looked for from the edge of a town\'s footprint, not its middle', () => {
  // Land west of x = 110, sea east of it, deepening.
  const sampler = /** @type {any} */ ({
    heightAt: (/** @type {number} */ x) => (x < 110 ? 0.15 : -0.5),
  })
  const manifest = { tileSizeMeters: 10 }
  const town = { kind: 'town', x: 100.5, y: 50.5 }

  // A one-tile town 9.5 tiles from the sea is too far for a pier (6 tiles).
  assert.equal(harbourShore(manifest, sampler, town), null)

  // The same town at true scale has its wall 6.19 tiles nearer the sea.
  const shore = /** @type {{ x: number, y: number }} */ (harbourShore(
    manifest, sampler, { ...town, widthTiles: 12.38, depthTiles: 10.38, facing: 'south' }))

  assert.ok(shore.x > town.x + 6.19 + 1.2 - 1e-9 && shore.x < 110, `the pier is at x = ${shore.x}`)
})

test('the climate round a settlement is read past its own yard', () => {
  const manifest = { terrains: [{ id: 'yard' }, { id: 'desert' }, { id: 'grass' }] }
  // A yard seven tiles each way, desert beyond.
  const desertTown = /** @type {any} */ ({
    terrainAt: (/** @type {number} */ x, /** @type {number} */ y) =>
      (Math.abs(x - 50) < 7 && Math.abs(y - 50) < 7 ? 0 : 1),
  })
  const endless = /** @type {any} */ ({ terrainAt: () => 0 })

  assert.equal(climateAround(manifest, desertTown, 50, 50), 'arid')
  // A yard with no end says nothing, and the answer is the default.
  assert.equal(climateAround(manifest, endless, 50, 50), 'temperate')
})

test('a settlement\'s small model is stretched to its ground; a lone landmark\'s is not', () => {
  const box = { min: { x: -4, y: -0.5, z: -3 }, max: { x: 4.2, y: 6, z: 3.5 } }
  const town = { widthTiles: 12.38, depthTiles: 10.38, riseTiles: 1.714, gate: {} }
  const fit = fitToGround(box, town, 10)

  assert.ok(Math.abs(fit.across * 2 * 4.2 - 123.8) < 1e-9)
  assert.ok(Math.abs(fit.deep * 2 * 3.5 - 103.8) < 1e-9)
  assert.ok(Math.abs(fit.up * 6 - 17.14) < 1e-9)
  assert.equal(fitToGround(box, { ...town, gate: undefined }, 10), AS_BUILT)
  assert.equal(fitToGround(box, { gate: {} }, 10), AS_BUILT)

  // A chimney 2 m east and 3 m south of the middle of a model turned a quarter turn.
  const place = { x: 10, y: 1, z: 20 }
  const top = stretchedAbout(
    place, { x: 12, y: 6, z: 23 }, Math.PI / 2, { across: 2, up: 3, deep: 5 },
  )

  // East on the map is the turned model's depth; south is its width, reversed.
  assert.ok(Math.abs(top.x - (10 + 2 * 5)) < 1e-9 && Math.abs(top.z - (20 + 3 * 2)) < 1e-9)
  assert.equal(top.y, 1 + 5 * 3)
})
