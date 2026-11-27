// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { LUNAR_DAYS } from '../renderer/moon.js'
import { facingStep, facingTurn, toMap } from '../tools/sites/facing.mjs'
import { footprintOf, loadFootprints } from '../tools/sites/footprints.mjs'
import {
  APRON_METERS, HILL_KEEP_OFF_METERS, WATER_KEEP_OFF_METERS,
} from '../tools/sites/ground-rules.mjs'
import {
  BY_ITS_KEEP, CITADELS, LONE_APART, LONE_FROM_ROAD, LONE_OFF_WALLS, LONE_PER_KM2,
  LONE_SAME_KIND_APART, RING_SERVES, SETTLEMENTS_PER_KM2, STONE_FROM_ROAD, STONE_OFF_WALLS,
  STONE_SERVES, STONES_APART, WAYSTONES, leastApart,
} from '../tools/worldgen/spacing.mjs'
import { TILE } from '../tools/worldgen/tiles.mjs'
import {
  SETTLED, TILE_METERS, apart, at, halves, landKm2, loneLandmarks, map, settlements, toRoad,
  wallGap,
} from './support/generated-map.mjs'

/** How many of a kind the land's area gives, as the survey rounds it. */
const share = (/** @type {number} */ perKm2) => Math.max(1, Math.round(perKm2 * landKm2))

test('the land holds as many settlements as the spacing rules give its area', () => {
  /** @type {Record<string, number>} */
  const counts = {}

  for (const place of settlements) {
    counts[place.kind] = (counts[place.kind] ?? 0) + 1
  }

  assert.deepEqual(counts, {
    citadel: CITADELS,
    town: share(SETTLEMENTS_PER_KM2.town),
    castle: share(SETTLEMENTS_PER_KM2.castle),
    village: share(SETTLEMENTS_PER_KM2.village),
  })
})

test('every settlement is given the ground its model covers, as the table of footprints has it', () => {
  const footprints = loadFootprints(new URL('..', import.meta.url).pathname)
  const model = { town: 'town', village: 'village', castle: 'keep', citadel: 'citadel' }

  for (const place of settlements) {
    const footprint = footprintOf(footprints, model[/** @type {keyof typeof model} */ (place.kind)])

    assert.deepEqual(place.footprint, {
      widthMeters: 2 * footprint.halfWidth,
      depthMeters: 2 * footprint.halfDepth,
    }, place.name)
    assert.ok(['south', 'east', 'north', 'west'].includes(/** @type {string} */ (place.facing)))
  }
})

test('a settlement stands on open ground, clear of water and hills', () => {
  const open = new Set([TILE.MEADOW, TILE.HEATH, TILE.SAVANNA, TILE.TUNDRA, TILE.DESERT,
    TILE.FARMLAND, TILE.ROAD])
  const wet = new Set([TILE.OPEN_SEA, TILE.COASTAL_WATER, TILE.SHALLOWS, TILE.RIVER, TILE.FEN])
  const within = (/** @type {any} */ place, /** @type {number} */ beyond,
    /** @type {(tile: number, x: number, y: number) => void} */ visit) => {
    const { halfX, halfY } = halves(place)
    const firstY = Math.floor(place.y + 0.5 - halfY - beyond)
    const firstX = Math.floor(place.x + 0.5 - halfX - beyond)

    for (let y = firstY; y <= Math.ceil(place.y + 0.5 + halfY + beyond) - 1; y++) {
      for (let x = firstX; x <= Math.ceil(place.x + 0.5 + halfX + beyond) - 1; x++) {
        visit(at(x, y), x, y)
      }
    }
  }

  for (const place of settlements) {
    within(place, 0, (tile, x, y) => {
      assert.ok(
        open.has(tile) || SETTLED.has(tile),
        `${place.name}: tile ${tile} at (${x}, ${y}) is under its footprint`,
      )
    })
    within(place, WATER_KEEP_OFF_METERS / TILE_METERS, (tile, x, y) => {
      assert.ok(!wet.has(tile), `${place.name}: water or marsh at (${x}, ${y}) is too near`)
    })
    within(place, HILL_KEEP_OFF_METERS / TILE_METERS, (tile, x, y) => {
      assert.ok(
        tile !== TILE.DOWNS && tile !== TILE.CRAGS,
        `${place.name}: a hill at (${x}, ${y}) is too near`,
      )
    })
  }
})

test('no two settlements stand nearer than the spacing rules allow, but a keep and its village', () => {
  const keeps = settlements.filter((place) => place.kind === 'castle')
  let least = Infinity

  for (const place of settlements) {
    for (const other of settlements) {
      if (other === place) {
        continue
      }

      const gap = wallGap(place, other)
      const paired = place.lord === other.n || other.lord === place.n

      if (paired) {
        assert.ok(gap >= BY_ITS_KEEP.least && gap <= BY_ITS_KEEP.most,
          `${place.name} stands ${gap.toFixed(0)} m from its keep ${other.name}`)
        continue
      }

      least = Math.min(least, gap)
      assert.ok(gap >= leastApart(place.kind, other.kind),
        `${place.name} and ${other.name} stand ${gap.toFixed(0)} m apart, under `
        + `${leastApart(place.kind, other.kind)} m`)
      // Never nearer than both aprons, whatever the rules say.
      assert.ok(gap >= 2 * APRON_METERS)
    }
  }

  // Each keep has its village, and only a village stands by a keep.
  for (const keep of keeps) {
    const villages = settlements.filter((place) => place.lord === keep.n)

    assert.equal(villages.length, 1, `${keep.name} has ${villages.length} villages by it`)
    assert.equal(villages[0].kind, 'village')
  }

  assert.ok(least >= leastApart('village', 'village'), `the nearest two stand ${least} m apart`)
})

test('a road begins before the gate of every settlement', () => {
  const footprints = loadFootprints(new URL('..', import.meta.url).pathname)
  const model = { town: 'town', village: 'village', castle: 'keep', citadel: 'citadel' }
  const roadless = settlements.filter((place) => {
    const facing = /** @type {string} */ (place.facing)
    const footprint = footprintOf(footprints, model[/** @type {keyof typeof model} */ (place.kind)])
    const step = facingStep(facing)
    // The first tile wholly outside the footprint, in front of the gateway.
    const out = Math.ceil(footprint.halfDepth / TILE_METERS + 0.5)
    const aside = toMap(facingTurn(facing), (footprint.gate?.at ?? 0) / TILE_METERS, 0)

    const gateX = place.x + step.x * out + Math.round(aside.x)
    const gateY = place.y + step.y * out + Math.round(aside.y)

    return at(gateX, gateY) !== TILE.ROAD
  })

  assert.deepEqual(roadless.map((place) => place.name), [])
})

test('the lone landmarks are as many as the land holds, out of the fields and near a road', () => {
  for (const [kind, perKm2] of Object.entries(LONE_PER_KM2)) {
    assert.equal(loneLandmarks.filter((place) => place.kind === kind).length, share(perKm2), kind)
  }

  for (const place of loneLandmarks) {
    for (const settlement of settlements) {
      assert.ok(wallGap(place, settlement) >= LONE_OFF_WALLS,
        `${place.name} stands ${wallGap(place, settlement).toFixed(0)} m from ${settlement.name}`)
    }

    for (const other of loneLandmarks) {
      const least = other.kind === place.kind ? LONE_SAME_KIND_APART : LONE_APART

      assert.ok(other === place || apart([place.x, place.y], [other.x, other.y]) >= least,
        `${place.name} and ${other.name} stand under ${least} m apart`)
    }

    assert.ok(toRoad(place.x, place.y, LONE_FROM_ROAD) <= LONE_FROM_ROAD,
      `${place.name} is more than ${LONE_FROM_ROAD} m from a road`)
  }
})

test('the sixteen waystones make two rings of a moon\'s month, near the roads and near every settlement', () => {
  const stones = map.gates

  assert.equal(stones.length, WAYSTONES)
  assert.equal(WAYSTONES % LUNAR_DAYS, 0)

  stones.forEach(([x, y], at1) => {
    assert.ok(toRoad(x, y, STONE_FROM_ROAD) <= STONE_FROM_ROAD,
      `the waystone at (${x}, ${y}) is more than ${STONE_FROM_ROAD} m from a road`)
    assert.ok(at(x, y) !== TILE.ROAD && at(x, y) !== TILE.FARMLAND)

    stones.forEach((other, at2) => {
      assert.ok(at1 === at2 || apart([x, y], other) >= STONES_APART,
        `two waystones stand under ${STONES_APART} m apart`)
    })

    for (const settlement of settlements) {
      const stone = { x, y, footprint: { widthMeters: 0, depthMeters: 0 } }

      assert.ok(wallGap(/** @type {any} */ (stone), settlement) >= STONE_OFF_WALLS,
        `the waystone at (${x}, ${y}) is within ${STONE_OFF_WALLS} m of ${settlement.name}`)
    }
  })

  for (const settlement of settlements) {
    const nearest = (/** @type {number[][]} */ ring) =>
      Math.min(...ring.map((stone) => apart(stone, [settlement.x, settlement.y])))

    assert.ok(nearest(stones) <= STONE_SERVES,
      `${settlement.name} is ${nearest(stones).toFixed(0)} m from the nearest waystone`)

    for (let ring = 0; ring < WAYSTONES / LUNAR_DAYS; ring++) {
      const own = stones.slice(ring * LUNAR_DAYS, (ring + 1) * LUNAR_DAYS)

      assert.ok(nearest(own) <= RING_SERVES,
        `${settlement.name} is ${nearest(own).toFixed(0)} m from ring ${ring + 1}`)
    }
  }
})
