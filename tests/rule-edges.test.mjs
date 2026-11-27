// @ts-check

import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import * as THREE from 'three'
import {
  anglerOf, createBystanders, farmhandsOf, lightkeeperOf, millerOf,
} from '../renderer/bystanders.js'
import { harbourShore, lighthouseSite, PIER_LENGTH } from '../renderer/harbour-site.js'
import { climateAround, climateOf } from '../renderer/interiors/climate.js'
import { smallTalk } from '../renderer/interiors/small-talk.js'
import { ICE_FROM } from '../renderer/sea-ice.js'
import { terrainIdAt } from '../renderer/terrain-id-at.js'
import { SNOW_LINE_AT_EQUATOR, whereabouts } from '../renderer/whereabouts.js'
import { requireDrawableWorld } from '../renderer/world-shape.js'
import { own } from '../shared/own.mjs'
import { createWorldSampler } from '../shared/world-sampler.mjs'
import { settlements } from '../tools/fixtures/bystander-meetings.mjs'
import { serveRootImports } from '../tools/fixtures/browser-root.mjs'
import { createGroundWorld } from '../tools/fixtures/ground-world.mjs'
import { createRulesWorld } from '../tools/fixtures/rules-world.mjs'

// The ground's colour imports `/shared/…` as the browser does; this lets Node resolve
// that, and must come before it is loaded.
serveRootImports()

const { createGroundPalette, groundColor } = await import('../renderer/terrain/ground-color.js')

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')

/** The names every JavaScript object carries, which no table of data lists. */
const INHERITED = [
  'constructor', 'toString', 'valueOf', 'toLocaleString', 'hasOwnProperty', 'isPrototypeOf',
  'propertyIsEnumerable', '__proto__', '__defineGetter__', '__defineSetter__',
  '__lookupGetter__', '__lookupSetter__',
]

const world = createRulesWorld()
const sampler = createWorldSampler(world)
const { manifest } = world

/**
 * A coast for the harbour rules: land west of `shoreAt`, a shelf of shallows `shelf`
 * tiles wide, then deep water. Only x matters, so a pier can only run due east.
 *
 * @param {number} shoreAt - Where the land ends, in tiles.
 * @param {number} shelf - How wide the shallows are, in tiles.
 * @returns {any} A sampler with that ground.
 */
const coast = (shoreAt, shelf) => ({
  heightAt: (/** @type {number} */ x) => (x < shoreAt ? 0.5 : x < shoreAt + shelf ? -0.1 : -1),
})

test('a table of data lists only what it lists, not what every object inherits', () => {
  const air = /** @type {any} */ ({ conditions: { fall: 0 }, light: { day: 1, hour: 12 } })

  for (const name of INHERITED) {
    assert.equal(own({ guard: 1 }, name), undefined, name)
    assert.equal(smallTalk(3, air, name), smallTalk(3, air), `a ${name} talks as anyone does`)
    assert.equal(climateOf([name, name, 'desert']), 'temperate', `country called ${name}`)
  }

  assert.equal(own({ guard: 1 }, 'guard'), 1)
  assert.equal(own({ guard: 1 }, undefined), undefined)
  assert.equal(smallTalk(3, air, 'guard'), 'Move along, traveller.')
})

test('a place with no terrain to read is refused by name, not by a TypeError', () => {
  const nowhere = /no terrain at \(NaN, 3\.5\): both coordinates must be finite numbers/
  const unlisted = /the grid names terrain \d+, and the manifest lists only 0 terrains/
  const bare = { ...manifest, terrains: [] }

  assert.throws(() => whereabouts(manifest, sampler, NaN, 3.5, 0), RangeError)
  assert.throws(() => whereabouts(manifest, sampler, NaN, 3.5, 0), nowhere)
  assert.throws(() => whereabouts(bare, sampler, 3.5, 3.5, 0), unlisted)
  assert.throws(() => climateAround(manifest, sampler, 3.5, Infinity), RangeError)
  assert.throws(() => climateAround(bare, sampler, 3.5, 3.5), unlisted)
  assert.throws(() => terrainIdAt(manifest, sampler, NaN, 3.5), nowhere)
  assert.equal(typeof terrainIdAt(manifest, sampler, 3.5, 3.5), 'string')
})

test('ground with no materials to read is refused by name, not by a TypeError', () => {
  const ground = createGroundWorld()
  const palette = createGroundPalette(ground.manifest)
  const held = ground.manifest.vertexWidth * ground.manifest.vertexHeight
  const paint = (
    /** @type {any} */ world, /** @type {any} */ colours, /** @type {number} */ vertex,
  ) => groundColor(new THREE.Color(), world, colours, vertex, 1, 1, [0, 0, 0, 0])

  // Past the end, before the start, between two vertices and not a number at all: each
  // is named with how many vertices there are to ask about.
  for (const vertex of [held, held + 7, 1e12, -1, 0.25, 96.5, NaN, Infinity, -Infinity]) {
    assert.throws(() => paint(ground, palette, vertex), RangeError, `vertex ${vertex}`)
    assert.throws(() => paint(ground, palette, vertex), {
      message: `no materials at vertex ${vertex}, expected a whole number below ${held}`,
    })
  }

  // A grid cut short holds fewer vertices, whichever of its two halves is the short one.
  for (const short of ['materialIds', 'materialWeights']) {
    const cut = { ...ground, [short]: ground[short].slice(0, 4 * 10 + 3) }

    assert.throws(() => paint(cut, palette, 10), {
      name: 'RangeError', message: 'no materials at vertex 10, expected a whole number below 10',
    })
    paint(cut, palette, 9)
  }

  // A terrain the palette has no colour for, or does not say what its ground is made of,
  // is named with how many terrains it has.
  const beyond = /** @type {number} */ (Array.from({ length: held }, (_, vertex) => vertex)
    .find((vertex) => ground.materialIds[vertex * 4] > 0))

  for (const [short, listed] of [['terrain', 1], ['surface', palette.terrain.length]]) {
    const few = { ...palette, [short]: palette[short].slice(0, 1) }

    assert.throws(() => paint(ground, few, beyond), {
      name: 'RangeError',
      message: `the grid names terrain ${ground.materialIds[beyond * 4]}, `
        + `and the manifest lists only ${listed} terrains`,
    })
  }

  // The first and the last vertex are on the grid, and so is the first written as -0.
  paint(ground, palette, 0)
  paint(ground, palette, -0)
  paint(ground, palette, held - 1)
})

test('the search for a shore reaches the six tiles it says it does', () => {
  // The only shore is exactly six tiles east: the last ring of the search.
  const shore = harbourShore(manifest, coast(6.2, 0), { kind: 'village', x: 0, y: 0 })

  assert.ok(shore, 'no shore was found six tiles out')
  assert.ok(Math.abs(shore.x - 6) < 1e-9, `the shore is at ${shore.x}`)
  assert.ok(Math.abs(shore.turn - Math.PI / 2) < 1e-9)
  // And no further: a shore at 6.4 tiles is beyond the search.
  assert.equal(harbourShore(manifest, coast(6.6, 0), { kind: 'village', x: 0, y: 0 }), null)
})

test('a pier is sixteen meters long whatever the size of a tile', () => {
  // Shallows one tile wide: deep water starts a tile out from the shore.
  const shelved = coast(3, 1)
  const village = { kind: 'village', x: 0, y: 0 }
  const sized = (/** @type {number} */ tileSizeMeters) => ({ ...manifest, tileSizeMeters })

  assert.equal(PIER_LENGTH, 16)
  // On 10 m tiles the pier's end is 1.6 tiles out, over deep water.
  assert.ok(harbourShore(sized(10), shelved, village))
  // On 20 m tiles the same pier reaches 0.8 tiles: still over the shallows, no mooring.
  assert.equal(harbourShore(sized(20), shelved, village), null)
  // On 5 m tiles it reaches 3.2 tiles.
  assert.ok(harbourShore(sized(5), shelved, village))
})

test('a lighthouse stands thirteen meters along the shore whatever the size of a tile', () => {
  const town = { kind: 'town', x: 0, y: 0 }
  // Land everywhere north of the pier's line as well, so the tower has ground to stand on.
  const shelved = coast(3, 0)

  for (const tileSizeMeters of [10, 20]) {
    const sized = { ...manifest, tileSizeMeters }
    const shore = harbourShore(sized, shelved, town)
    const site = lighthouseSite(sized, shelved, town)

    assert.ok(shore && site, `no lighthouse on ${tileSizeMeters} m tiles`)

    // The pier runs east, so "along the shore" is -y and "back from the water" is -x.
    assert.ok(Math.abs((shore.y - site.y) * tileSizeMeters - 13) < 1e-9)
    assert.ok(Math.abs((shore.x - site.x) * tileSizeMeters - 5) < 1e-9)
    assert.ok(lightkeeperOf(sized, shelved, town))
  }
})

test('someone standing just across the map\'s seam is met', () => {
  const landmarks = settlements(manifest, sampler)
  const near = createBystanders({ ...manifest, landmarks }, sampler)
  const tiles = manifest.widthTiles
  const people = landmarks.flatMap((landmark) => [
    ...farmhandsOf(manifest, sampler, landmark),
    anglerOf(manifest, sampler, landmark),
    millerOf(manifest, sampler, landmark),
  ]).flatMap((person) => (person ? [person] : []))

  assert.ok(people.length >= 4, `only ${people.length} people stand about the made-up world`)

  for (const person of people) {
    const here = near(person.x, person.y, 1)

    assert.ok(here, `nobody is met where the ${person.trade} stands`)

    for (const [mapsAcross, mapsDown] of [[1, 0], [0, 1], [-1, -1], [3, -2]]) {
      const there = near(person.x + mapsAcross * tiles, person.y + mapsDown * tiles, 1)

      assert.equal(there?.key, here.key, `${person.trade} ${mapsAcross},${mapsDown} maps away`)
    }
  }

  // A village on the seam itself: its fields lie on both sides of it, and the hands in
  // those west of the seam stand at negative coordinates. The avatar, whose position is
  // kept inside the map, comes to them from the east edge.
  const farm = manifest.terrains.findIndex((/** @type {any} */ t) => t.id === 'farmland')
  const fields = /** @type {any} */ ({
    heightAt: () => 1, blockedAt: () => 0, terrainAt: () => farm,
  })
  let west = 0

  for (let row = 0; row < tiles; row++) {
    const village = { kind: 'village', x: 0.2, y: row + 0.5 }
    const onTheSeam = createBystanders({ ...manifest, landmarks: [village] }, fields)

    for (const hand of farmhandsOf(manifest, fields, village).filter((one) => one.x < 0)) {
      assert.equal(onTheSeam(hand.x + tiles, hand.y, 1)?.key, hand.key)
      west++
    }
  }

  assert.ok(west > 0, 'no farmhand of any village on the seam works west of it')
})

test('where the polar cold begins is one figure, kept in one place', () => {
  const read = (/** @type {string} */ file) => readFileSync(path.join(ROOT, file), 'utf8')

  assert.equal(ICE_FROM, 0.86)
  assert.doesNotMatch(read('renderer/whereabouts.js'), /0\.86/)
  assert.match(read('renderer/whereabouts.js'), /import \{[^}]*ICE_FROM[^}]*\} from '\.\/sea-ice\.js'/)
  // The snow line the weather freezes above is the one the ground is painted white above.
  assert.doesNotMatch(read('renderer/terrain/ground-color.js'), /92 - 68/)
  assert.match(read('renderer/terrain/ground-color.js'), /SNOW_LINE_AT_EQUATOR - SNOW_LINE_DROP/)

  for (const altitude of [SNOW_LINE_AT_EQUATOR - 0.1, SNOW_LINE_AT_EQUATOR + 0.1]) {
    assert.equal(whereabouts(manifest, sampler, 3.5, 12, altitude).freezing,
      altitude > SNOW_LINE_AT_EQUATOR)
  }
})

test('a world this renderer cannot draw is refused before anything is built', () => {
  const drawable = { wrap: { x: true, y: true }, vertexWidth: 64, vertexHeight: 64 }

  requireDrawableWorld(drawable)
  assert.throws(
    () => requireDrawableWorld({ ...drawable, wrap: { x: true, y: false } }),
    /repeats on both axes; this one has wrap x true, y false/,
  )
  assert.throws(
    () => requireDrawableWorld({ ...drawable, vertexHeight: 32 }),
    /square map; this one is 64 by 32 vertices/,
  )
})

test('the shore, the seabed, the snow and the bare beach are where the sea is, not at height 0', () => {
  const ground = createGroundWorld()
  const ts = ground.manifest.tileSizeMeters
  const paint = (
    /** @type {any} */ world, /** @type {number} */ vertex, /** @type {number} */ height,
  ) => {
    const color = new THREE.Color()
    const surface = [0, 0, 0, 0]

    // Level ground, so no band of rock, which goes by the height itself.
    groundColor(color, world, createGroundPalette(world.manifest), vertex, height, 1, surface)

    return [color.r, color.g, color.b, ...surface]
  }

  for (const seaLevel of [0.3, -0.45, 2]) {
    const raised = { ...ground, manifest: { ...ground.manifest, seaLevel } }

    for (const vertex of [0, 97, 1500, 4000]) {
      // Seabed, the waterline, the beach, dry land and the snow line, each as far above
      // this world's sea as it is above the made-up world's, whose sea is at 0.
      for (const above of [-14, -0.5, -0.02, 0.03, 0.25, 0.5, 8, 104, 118]) {
        const here = paint(raised, vertex, above + seaLevel * ts)
        const there = paint(ground, vertex, above)

        here.forEach((value, index) => assert.ok(Math.abs(value - there[index]) < 1e-9,
          `sea level ${seaLevel}, vertex ${vertex}, ${above} m above the sea: ${here}`))
      }
    }
  }
})
