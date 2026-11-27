// @ts-check

import assert from 'node:assert/strict'
import { existsSync } from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import {
  ARRIVE_AWAY, arrivalGround, arrivalSpot, createGateCrossing, FADE_IN_SECONDS,
  FADE_OUT_SECONDS, GATE_RADIUS,
} from '../renderer/gate-crossing.js'
import {
  GATE_NOTICED_WITHIN, gateDestination, gateNotice, gateOpenness, gateRings, gateState, lunarNight,
  MOONRISE_HOUR, MOONSET_HOUR, nearestGate,
} from '../renderer/waystone-gates.js'
import { loadWorld } from '../shared/world-loader.mjs'
import { createWorldSampler } from '../shared/world-sampler.mjs'
import { serveRootImports } from '../tools/fixtures/browser-root.mjs'
import { diskReader } from '../tools/precompute/writer.mjs'

// The daylight, the moon and the collision import `/shared/…` as the browser does; this
// lets Node resolve that, and must come before they are loaded.
serveRootImports()

const THREE = await import('three')
const { createCollision } = await import('../renderer/collision.js')
const { createDaylight } = await import('../renderer/daylight.js')
const { LUNAR_DAYS } = await import('../renderer/moon.js')
const { createSea } = await import('../renderer/sea.js')

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const MERIDIAN = path.join(ROOT, 'build/worlds/meridian')

/**
 * @param {number} count - How many waystones the made-up world has.
 * @returns {any[]} Its landmarks: the stones, numbered from 1 and listed backwards, with
 *   a town among them.
 */
const stones = (count) => [
  ...Array.from({ length: count }, (_, index) => ({
    model: 'waystone', name: `Waystone ${count - index}`, x: (count - index) * 3 + 0.5, y: 4.5,
  })),
  { model: 'town', name: 'Town 3', x: 1.5, y: 1.5 },
]

/**
 * @param {number} hour - The hour of the day, 0–24.
 * @param {number} [days] - Whole days to let pass first.
 * @returns {{ sunHeight: number, moonHeight: number, moonPhase: number }} The sky then,
 *   as the daylight rule has it.
 */
const skyAt = (hour, days = 0) => {
  const daylight = createDaylight(new THREE.Vector3())

  // The daylight starts at 10 in the morning; `days` counts the midnights since. An hour
  // before 10 on that first day is taken on the day after.
  const since = 24 * days + hour - 10

  daylight.skip(since < 0 ? since + 24 : since)

  const light = daylight.update(0)

  return { sunHeight: light.sun.y, moonHeight: light.moon.y, moonPhase: light.moonPhase }
}

/**
 * Lists every stone a traveller can have reached by the end of a month, starting at one
 * stone on one night and stepping through any gates they like each night.
 *
 * @param {import('../renderer/waystone-gates.js').GateRings} rings - The rings.
 * @param {number} from - The stone started at.
 * @param {number} firstNight - The night of the month they start on.
 * @returns {Set<number>} The stones reached.
 */
const reachedInAMonth = (rings, from, firstNight) => {
  const reached = new Set([from])

  for (let passed = 0; passed < rings.ringSize; passed++) {
    const night = (firstNight + passed) % rings.ringSize
    let grew = true

    while (grew) {
      grew = false

      for (const stone of [...reached]) {
        const to = gateDestination(rings, stone, night)

        if (to >= 0 && !reached.has(to)) {
          reached.add(to)
          grew = true
        }
      }
    }
  }

  return reached
}

test('the moon rises and sets at the hours the gates are told', () => {
  const [beforeRise, afterRise] = [skyAt(MOONRISE_HOUR - 0.01), skyAt(MOONRISE_HOUR + 0.01)]
  const [beforeSet, afterSet] = [skyAt(MOONSET_HOUR - 0.01), skyAt(MOONSET_HOUR + 0.01)]

  assert.ok(beforeRise.moonHeight < 0 && afterRise.moonHeight > 0)
  assert.ok(beforeSet.moonHeight > 0 && afterSet.moonHeight < 0)
  assert.ok(beforeRise.sunHeight > 0 && afterRise.sunHeight < 0)
})

test('a gate is shut by day, open by night, and never snaps between the two', () => {
  for (const hour of [6.01, 9, 12, 15, 17.99]) {
    const sky = skyAt(hour)

    assert.equal(gateOpenness(sky.sunHeight, sky.moonHeight), 0, `open at ${hour}`)
  }

  for (const hour of [19, 21, 0, 3, 5]) {
    const sky = skyAt(hour)

    assert.equal(gateOpenness(sky.sunHeight, sky.moonHeight), 1, `shut at ${hour}`)
  }

  let before = 0

  // Through dusk a minute of the day at a time: the gate opens by small steps.
  for (let minute = 0; minute <= 60; minute++) {
    const sky = skyAt(MOONRISE_HOUR + minute / 60)
    const open = gateOpenness(sky.sunHeight, sky.moonHeight)

    assert.ok(open >= before && open - before < 0.12, `a jump at minute ${minute}`)
    before = open
  }

  assert.equal(before, 1)
})

test('one night, from dusk to dawn, is one night of the month', () => {
  for (let days = 0; days < 2 * LUNAR_DAYS; days++) {
    const dusk = lunarNight(skyAt(18.5, days).moonPhase, LUNAR_DAYS)

    assert.equal(lunarNight(skyAt(23.9, days).moonPhase, LUNAR_DAYS), dusk)
    assert.equal(lunarNight(skyAt(0.1, days + 1).moonPhase, LUNAR_DAYS), dusk)
    assert.equal(lunarNight(skyAt(5.5, days + 1).moonPhase, LUNAR_DAYS), dusk)
    assert.equal(lunarNight(skyAt(18.5, days + 1).moonPhase, LUNAR_DAYS), (dusk + 1) % LUNAR_DAYS)
  }
})

test('every gate of a ring leads to the night\'s stone, and that stone leads across', () => {
  const rings = gateRings(stones(16), LUNAR_DAYS)

  assert.deepEqual([rings.ringCount, rings.ringSize], [2, 8])
  assert.deepEqual(rings.stones.map((stone) => stone.name).slice(0, 3),
    ['Waystone 1', 'Waystone 2', 'Waystone 3'])

  for (let night = 0; night < 8; night++) {
    for (let stone = 0; stone < 16; stone++) {
      const ring = Math.floor(stone / 8)
      const leads = gateDestination(rings, stone, night)

      assert.equal(leads, stone % 8 === night ? (1 - ring) * 8 + night : ring * 8 + night)
      assert.notEqual(leads, stone)
    }
  }
})

test('every stone can be reached from every other within one month', () => {
  for (const count of [16, 8, 24, 40]) {
    const rings = gateRings(stones(count), LUNAR_DAYS)

    for (let from = 0; from < count; from++) {
      for (let night = 0; night < LUNAR_DAYS; night++) {
        assert.equal(reachedInAMonth(rings, from, night).size, count,
          `${count} stones, from stone ${from} on night ${night}`)
      }
    }
  }
})

test('a world whose stones do not fill whole rings leaves the rest without a gate', () => {
  const rings = gateRings(stones(19), LUNAR_DAYS)
  const night = skyAt(22)

  assert.equal(rings.ringCount, 2)
  assert.deepEqual(rings.stones.slice(16).map((stone) => [stone.ring, stone.place]),
    [[-1, -1], [-1, -1], [-1, -1]])
  assert.equal(gateDestination(rings, 17, 3), -1)
  assert.equal(gateState(rings, 17, night).open, 0)
  assert.equal(gateState(rings, 2, night).open, 1)
  assert.equal(gateRings(stones(5), LUNAR_DAYS).ringCount, 0)
  assert.equal(gateRings(stones(16), 0).ringCount, 0)
  assert.equal(gateRings(stones(16), 2.5).ringCount, 0)

  // With one ring the night's own stone has nowhere to lead, and its gate stays shut.
  const one = gateRings(stones(8), LUNAR_DAYS)
  const tonight = lunarNight(night.moonPhase, LUNAR_DAYS)

  assert.equal(gateState(one, tonight, night).open, 0)
  assert.equal(gateState(one, (tonight + 1) % 8, night).destination, tonight)
})

test('the HUD says where an open gate leads and when a shut one opens', () => {
  const rings = gateRings(stones(16), LUNAR_DAYS)
  const at = { stone: 4, meters: 5 }
  const night = skyAt(22)
  const tonight = lunarNight(night.moonPhase, LUNAR_DAYS)
  const leads = rings.stones[gateDestination(rings, 4, tonight)].name

  assert.equal(gateNotice(rings, at, night, 22), `The gate leads to ${leads} tonight`)
  assert.equal(gateNotice(rings, at, skyAt(10), 10), 'The gate opens at moonrise, in 8 hours')
  assert.equal(gateNotice(rings, at, skyAt(17.5), 17.5), 'The gate opens at moonrise, within the hour')
  assert.equal(gateNotice(rings, at, skyAt(6.5), 6.5), 'The gate opens at moonrise, in 12 hours')
  assert.equal(gateNotice(rings, { stone: 4, meters: GATE_NOTICED_WITHIN }, night, 22), '')
  assert.equal(gateNotice(rings, { stone: -1, meters: Infinity }, night, 22), '')
  assert.equal(gateNotice(gateRings(stones(19), LUNAR_DAYS), { stone: 18, meters: 1 }, night, 22),
    'No gate stands at this waystone')
  assert.equal(
    gateNotice(gateRings(stones(8), LUNAR_DAYS), { stone: tonight, meters: 1 }, night, 22),
    'Every gate leads here tonight; this one is at rest',
  )
})

test('a traveller is taken only on foot at a fully open gate, and is not taken straight back', () => {
  const crossing = createGateCrossing()
  const at = { stone: 3, meters: 1, open: 1, destination: 11, afoot: true }
  const frame = 0.1

  assert.deepEqual(crossing.update(frame, { ...at, open: 0.99 }), { dark: 0, arrive: -1 })
  assert.deepEqual(crossing.update(frame, { ...at, afoot: false }), { dark: 0, arrive: -1 })
  assert.deepEqual(crossing.update(frame, { ...at, meters: GATE_RADIUS }), { dark: 0, arrive: -1 })
  assert.deepEqual(crossing.update(frame, { ...at, destination: -1 }), { dark: 0, arrive: -1 })
  assert.deepEqual(crossing.update(frame, at), { dark: 0, arrive: -1 })
  assert.equal(crossing.state().stage, 'leaving')

  let arrivals = 0
  let frames = 0

  // The view fades out by the frames' own time, and they cross once it is black.
  while (crossing.state().stage === 'leaving') {
    const step = crossing.update(frame, at)

    arrivals += step.arrive === 11 ? 1 : 0
    frames++
  }

  assert.equal(arrivals, 1)
  assert.equal(frames, Math.round(FADE_OUT_SECONDS / frame))
  assert.deepEqual(crossing.state(), { stage: 'arriving', dark: 1, bound: -1, held: 11 })

  // Standing inside the gate they arrived at, however long: it does not take them.
  const there = { stone: 11, meters: 1, open: 1, destination: 3, afoot: true }

  for (let waited = 0; waited < 60; waited++) {
    assert.equal(crossing.update(frame, there).arrive, -1)
  }

  assert.deepEqual(crossing.state(), { stage: 'free', dark: 0, bound: -1, held: 11 })

  // A frame of no length changes nothing; stepping out frees the gate to take them again.
  crossing.update(0, { ...there, meters: GATE_RADIUS + 0.1 })
  assert.equal(crossing.state().held, -1)
  crossing.update(frame, there)
  assert.equal(crossing.state().stage, 'leaving')
  assert.equal(crossing.update(0, there).dark, 0)
  assert.equal(crossing.update(NaN, there).dark, 0)
  assert.ok(FADE_IN_SECONDS > 0)
})

test('a traveller arrives beside the stone on the side they were walking toward', () => {
  const manifest = { tileSizeMeters: 10 }
  const stone = { x: 100.5, y: 40.5 }
  const open = arrivalSpot(manifest, stone, Math.PI / 2, () => true)

  assert.deepEqual(open, { x: 100.5 + ARRIVE_AWAY / 10, y: 40.5 + Math.cos(Math.PI / 2) * 0.36,
    heading: Math.PI / 2 })

  // With a wall to the east the nearest clear side is taken, facing away from the stone.
  const walled = arrivalSpot(manifest, stone, Math.PI / 2, (x) => x < 100.6)

  assert.ok(walled && walled.x < 100.6 && Math.abs(walled.heading - Math.PI / 2) <= Math.PI)
  assert.ok(Math.abs(Math.hypot(walled.x - stone.x, walled.y - stone.y) * 10 - ARRIVE_AWAY) < 1e-9)
  assert.equal(arrivalSpot(manifest, stone, 0, () => false), null)
})

test('every waystone of Meridian can be arrived at from every side', async (context) => {
  if (!existsSync(path.join(MERIDIAN, 'manifest.json'))) {
    context.skip('the Meridian world is not built: run "npm run build:world"')

    return
  }

  const world = await loadWorld(diskReader(MERIDIAN))
  const sampler = createWorldSampler(world)
  const { manifest } = world
  const collision = createCollision(world, sampler, createSea(manifest))
  const rings = gateRings(manifest.landmarks, LUNAR_DAYS)
  const standable = (/** @type {number} */ x, /** @type {number} */ y) =>
    arrivalGround(manifest, sampler, x, y) && !collision.blocked(x, y)
  let moved = 0

  assert.deepEqual([rings.stones.length, rings.ringCount, rings.ringSize], [16, 2, LUNAR_DAYS])
  assert.deepEqual(rings.stones.map((stone) => stone.name),
    Array.from({ length: 16 }, (_, index) => `Waystone ${index + 1}`))

  rings.stones.forEach((stone, index) => {
    // A whole map east and two whole maps north is the same stone.
    assert.equal(nearestGate(
      manifest, rings, stone.x + manifest.widthTiles, stone.y - 2 * manifest.heightTiles,
    ).stone, index)

    for (let side = 0; side < 32; side++) {
      const heading = side / 32 * Math.PI * 2
      const spot = arrivalSpot(manifest, stone, heading, standable)

      assert.ok(spot, `nowhere to stand at ${stone.name} walking ${heading}`)

      const meters = Math.hypot(spot.x - stone.x, spot.y - stone.y) * manifest.tileSizeMeters

      assert.ok(standable(spot.x, spot.y) && meters > GATE_RADIUS, `${stone.name} side ${side}`)
      assert.ok(sampler.heightAt(spot.x, spot.y) > manifest.seaLevel)
      moved += spot.heading === heading ? 0 : 1
    }
  })

  // Reported, not required: how many arrivals had to be moved off the first spot.
  context.diagnostic(
    `${moved} of ${rings.stones.length * 32} arrivals were moved off the first spot`,
  )
})
