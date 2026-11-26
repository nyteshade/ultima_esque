// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { farmhandsOf } from '../renderer/bystanders.js'
import { chunkPlace, inChunk } from '../renderer/chunk-place.js'
import { farmhandLook, SMOCKS } from '../renderer/farmhand-work.js'
import { standInFor } from '../renderer/far-stand-ins.js'
import { frameLength, frameStep, LONGEST_STEP } from '../renderer/frame-step.js'
import { hedgesAt } from '../renderer/hedge-rule.js'
import { hedgeRuns } from '../renderer/hedge-runs.js'
import { FARMHANDS_UNTIL, outOfDoors, POSTS_UNTIL } from '../renderer/out-of-doors.js'
import {
  createTrail, doorAt, doorwayOf, pathOf, personAt, useOf,
} from '../renderer/place-rule.js'
import { isEvergreen, leafTint, propInstance } from '../renderer/prop-instances.js'
import { DRIVEN_IN } from '../renderer/weather/outlook.js'
import { createWorldSampler } from '../shared/world-sampler.mjs'
import { serveRootImports } from '../tools/fixtures/browser-root.mjs'
import { fakeDocument } from '../tools/fixtures/fake-canvas.mjs'
import { createRulesWorld } from '../tools/fixtures/rules-world.mjs'

// The model builders import `/shared/…` and paint a texture atlas as they load; these let
// Node do both, and must come before the builders are loaded.
serveRootImports()

const fake = fakeDocument()
const { LANDMARK_KINDS } = await import('../renderer/models/landmarks/catalog.js')
const { createLandmarkModels } = await import('../renderer/models/landmarks/index.js')
const { PROP_KINDS } = await import('../renderer/models/props/catalog.js')
const { buildPropModels } = await import('../renderer/models/props/index.js')

fake.remove()

const world = createRulesWorld()
const sampler = createWorldSampler(world)
const manifest = { ...world.manifest, chunkTiles: 8 }

test('the list of prop models says of each what its builder builds', () => {
  const ids = Object.keys(PROP_KINDS)
  const built = buildPropModels(ids)

  assert.equal(ids.length, 30)

  ids.forEach((id, index) => {
    assert.equal(built[index].foliage !== null, PROP_KINDS[id].leafy, `${id} foliage`)
  })

  assert.throws(() => buildPropModels(['conifer_z']), /No prop model for "conifer_z"/)
  assert.throws(() => buildPropModels(['toString']), /No prop model for "toString"/)
})

test('the list of landmark models says of each whether it has window panes', () => {
  const landmarkModel = createLandmarkModels()

  for (const [id, kind] of Object.entries(LANDMARK_KINDS)) {
    for (const climate of [undefined, 'temperate', 'arid', 'boreal', 'cold', 'tropic']) {
      assert.equal(landmarkModel(id, climate).glass !== null, kind.glass, `${id} ${climate}`)
    }
  }

  assert.equal(landmarkModel('town'), landmarkModel('town', 'temperate'))
  assert.notEqual(landmarkModel('town'), landmarkModel('town', 'arid'))
  assert.throws(() => landmarkModel('castle'), /No landmark model for "castle"/)
})

test('every farmhand wears a cloak of one of the smock colours, whatever their number', () => {
  // The upper half of the numbers a field tile can have are negative once shifted as
  // signed 32-bit numbers, which named no colour and left the cloak the default wine red.
  for (const key of [0, 7, 8, 2 ** 31 - 1, 2 ** 31, 2 ** 31 + 8, 2 ** 32 - 1, 3000000017]) {
    const look = farmhandLook(key)

    assert.ok(SMOCKS.includes(look.cloak), `cloak of farmhand ${key} is ${look.cloak}`)
    assert.ok(SMOCKS.includes(look.tunic), `smock of farmhand ${key} is ${look.tunic}`)
  }

  const keys = [0, 1, 2, 3, 4, 5].flatMap((x) => [0, 1, 2, 3, 4, 5].flatMap((y) =>
    farmhandsOf(manifest, sampler, { kind: 'village', x: x * 4 + 0.5, y: y * 4 + 0.5 })
      .map((hand) => hand.key)))

  assert.ok(keys.some((key) => key >= 2 ** 31), 'no farmhand of the made-up world has a high number')

  for (const key of keys) {
    assert.ok(SMOCKS.includes(farmhandLook(key).cloak))
  }
})

test('a chunk lists one stretch of hedge for each edge the hedge rule names', () => {
  const farm = manifest.terrains.findIndex((/** @type {any} */ terrain) => terrain.id === 'farmland')
  const tilled = (/** @type {number} */ tx, /** @type {number} */ ty) =>
    sampler.terrainAt(tx + 0.5, ty + 0.5) === farm
  let edges = 0
  let runs = 0

  for (let cy = 0; cy < 3; cy++) {
    for (let cx = 0; cx < 3; cx++) {
      runs += hedgeRuns(manifest, sampler, cx, cy).length

      for (let ty = cy * 8; ty < cy * 8 + 8; ty++) {
        for (let tx = cx * 8; tx < cx * 8 + 8; tx++) {
          const { west, north } = hedgesAt(tilled, tx, ty)

          edges += Number(west) + Number(north)
        }
      }
    }
  }

  assert.ok(runs > 10, `only ${runs} stretches of hedge in the made-up world`)
  assert.equal(runs, edges)
})

test('a prop stands where its record says, dimmer and bluer the deeper it lies', () => {
  const flat = (/** @type {number} */ height) => ({ heightAt: () => height, terrainAt: () => 3 })
  const record = { model: 0, localX: 0.25, localZ: 0.5, rotation: 0.5, scale: 2, tint: 1 }
  const dry = propInstance(manifest, flat(0.3), 16, 2, 1, record, false)
  const deep = propInstance(manifest, flat(-2), 16, 2, 1, record, false)
  const snowed = propInstance(manifest, flat(0.3), 3, 2, 1, record, false)
  const snowedTree = propInstance(manifest, flat(0.3), 3, 2, 1, record, true)

  assert.deepEqual(
    [dry.x, dry.y, dry.z, dry.turn, dry.scale],
    [0.25 * 80, 0.3 * 10 - 0.05, 0.5 * 80, Math.PI, 2],
  )
  assert.deepEqual([dry.red, dry.green, dry.blue], [1, 1.03, 1.07])
  assert.ok(deep.red < deep.green && deep.green < deep.blue && deep.blue < dry.blue)
  assert.equal(snowed.red, 1.75)
  assert.equal(snowedTree.red, 1)
})

test('a tree keeps its cast of leaf, and an evergreen never turns gold', () => {
  for (let turn = 0; turn < 256; turn++) {
    const record = { rotation: turn / 256, tint: 1 }
    const needles = leafTint(record, true)

    assert.deepEqual(leafTint(record, false), leafTint(record, false))
    assert.ok(needles[0] <= 1 && needles[2] >= 0.86, `needles of turn ${turn}`)
  }

  assert.ok(isEvergreen('conifer_snow_a') && isEvergreen('palm_a') && !isEvergreen('broadleaf_b'))
  assert.equal(standInFor('conifer_snow_a')?.color, '#55705f')
  assert.equal(standInFor('conifer_a')?.color, '#2c5238')
  assert.equal(standInFor('boulder_a'), undefined)
})

test('a frame is never taken to last less than nothing or longer than the longest step', () => {
  assert.equal(frameStep(5, 4.99), 5 - 4.99)
  assert.equal(frameStep(5, 5), 0)
  assert.equal(frameStep(4, 5), 0)
  assert.equal(frameStep(1000, 0), LONGEST_STEP)
})

test('a frame whose length is not a finite number has no length, so nothing sticks', () => {
  for (const length of [NaN, Infinity, -Infinity, -0.016, -0]) {
    assert.ok(Object.is(frameLength(length), 0), `a frame of ${length} s`)
  }

  assert.ok(Object.is(frameStep(NaN, 0), 0) && Object.is(frameStep(1, NaN), 0))
  assert.ok(Object.is(frameStep(Infinity, 0), 0) && Object.is(frameStep(0, -Infinity), 0))
  assert.equal(frameLength(1 / 60), 1 / 60)
  assert.equal(frameLength(LONGEST_STEP), LONGEST_STEP)
  assert.equal(frameLength(1e300), LONGEST_STEP)
})

test('people are out until the lamps are lit so far and the rain drives them in', () => {
  assert.ok(outOfDoors(0, 0, FARMHANDS_UNTIL))
  assert.ok(!outOfDoors(FARMHANDS_UNTIL, 0, FARMHANDS_UNTIL))
  assert.ok(outOfDoors(FARMHANDS_UNTIL, 0, POSTS_UNTIL))
  assert.ok(!outOfDoors(0, DRIVEN_IN, POSTS_UNTIL))
  assert.ok(!outOfDoors(NaN, 0, POSTS_UNTIL))
})

test('a place is in the chunk its tile is in, on either side of zero', () => {
  assert.ok(inChunk(manifest, 0, 0, 7.999, 0))
  assert.ok(!inChunk(manifest, 0, 0, 8, 0))
  assert.ok(inChunk(manifest, -1, -1, -0.001, -8))
  assert.deepEqual(chunkPlace(manifest, 1, 2, 9, 18, 0.5), { x: 10, y: 5, z: 20 })
})

test('an entrance is found the nearest way round the map, and never from the air', () => {
  const town = { x: 0.25, y: 23.75, collisionRadiusTiles: 0.3 }
  const map = { widthTiles: 24, heightTiles: 24, landmarks: [town] }

  assert.equal(doorwayOf(map, () => true, 23.75, 0.25, false), town)
  assert.equal(doorwayOf(map, () => true, -24.25, 48.25, false), town)
  assert.equal(doorwayOf(map, () => true, 23.75, 0.25, true), undefined)
  assert.equal(doorwayOf(map, () => null, 0.25, 23.75, false), undefined)
  assert.equal(doorwayOf(map, () => true, 2, 23.75, false), undefined)
})

test('E speaks to whoever is nearer than the door, and otherwise uses the door', () => {
  const doors = [{ x: 0, z: 0, r: 3, to: null }]
  const guard = { x: 2, z: 0 }

  assert.equal(personAt([guard], doors, 1.5, 0), guard)
  assert.equal(personAt([guard], doors, 0.5, 0), undefined)
  assert.equal(personAt([guard], doors, 1, 0), undefined)
  assert.equal(doorAt(doors, 0.5, 0), doors[0])
  assert.equal(doorAt(undefined, 0, 0), undefined)
  assert.equal(useOf(true, doors[0], guard, {}, undefined), 'speak')
  assert.equal(useOf(true, doors[0], guard, undefined, undefined), 'leave')
  assert.equal(useOf(true, { to: 'inn@1@temperate' }, undefined, {}, undefined), 'enter')
  assert.equal(useOf(true, undefined, undefined, {}, undefined), 'none')
  assert.equal(useOf(false, undefined, undefined, {}, {}), 'enter')
  assert.equal(useOf(false, undefined, undefined, {}, undefined), 'none')
})

test('the way back out leads through the same places to a step before each door', () => {
  /** @type {ReturnType<typeof createTrail<string>>} */
  const trail = createTrail()

  trail.enter(null, 5, 5)
  trail.enter('Town', 1, 2)
  trail.enter('Inn', 3, 4)
  assert.equal(pathOf(trail.places(), 'Cellar'), 'Town › Inn › Cellar')
  assert.deepEqual(trail.leave(), { place: 'Inn', x: 3, z: 4.6 })
  assert.deepEqual(trail.leave(), { place: 'Town', x: 1, z: 2.6 })
  assert.equal(trail.leave(), undefined)
  assert.equal(pathOf([], undefined), '')
})

test('hedges stop the avatar where they are drawn, however often it has walked round', async () => {
  const { createCollision } = await import('../renderer/collision.js')
  const { createSea } = await import('../renderer/sea.js')
  const { createWalkWorld } = await import('../tools/fixtures/walk-world.mjs')
  const walked = createWalkWorld()
  const lookups = createWorldSampler(walked)
  const collision = createCollision(walked, lookups, createSea(walked.manifest))
  const { widthTiles, heightTiles } = walked.manifest
  const differing = []
  let hedged = 0

  // Along every tile's west and north edges, where a hedge would run, on the map and on
  // copies of it a whole number of maps away: the same ground must stop the avatar.
  for (let ty = 0; ty < heightTiles; ty++) {
    for (let tx = 0; tx < widthTiles; tx++) {
      for (const [x, y] of [[tx + 0.01, ty + 0.5], [tx + 0.5, ty + 0.01]]) {
        const here = collision.blocked(x, y)

        hedged += here && lookups.blockedAt(x, y) < 0.5 ? 1 : 0

        for (const [across, down] of [[-1, 0], [0, 1], [2, -3]]) {
          if (collision.blocked(x + across * widthTiles, y + down * heightTiles) !== here) {
            differing.push([x, y, across, down])
          }
        }
      }
    }
  }

  assert.ok(hedged > 5, `only ${hedged} places are stopped by more than the ground`)
  assert.deepEqual(differing, [])
})
