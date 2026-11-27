// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { climateOf, REGIONAL } from '../renderer/interiors/climate.js'
import {
  anglerOf, createBystanders, farmhandsOf, lightkeeperOf, millerOf, scarecrowOf,
} from '../renderer/bystanders.js'
import { harbourShore, lighthouseSite } from '../renderer/harbour-site.js'
import { hedgesAt } from '../renderer/hedge-rule.js'
import { abed, withinHours } from '../renderer/interiors/hours.js'
import { smallTalk } from '../renderer/interiors/small-talk.js'
import { millSite } from '../renderer/mill-site.js'
import { seaIceAt } from '../renderer/sea-ice.js'
import { TIDE_REACH, tideAt } from '../renderer/tide-height.js'
import { createWeather, WEATHER } from '../renderer/weather/weather.js'
import { SNOW_LINE_AT_EQUATOR, snowLineAboveSea, whereabouts } from '../renderer/whereabouts.js'

/**
 * Steps the weather to a kind and lets it settle.
 *
 * @param {keyof typeof WEATHER} kind - The kind of weather to reach.
 * @param {number} dry - How arid the country is, 0–1.
 * @returns {{ conditions: import('../renderer/weather/weather.js').Conditions,
 *   name: string }} The settled conditions and what the weather calls itself.
 */
function settle(kind, dry) {
  const weather = createWeather()
  const steps = Object.keys(WEATHER).indexOf(kind)

  for (let step = 0; step < steps; step++) {
    weather.next()
  }

  let conditions = weather.update(0, dry)

  for (let frame = 0; frame < 600; frame++) {
    conditions = weather.update(0.1, dry)
  }

  return { conditions: { ...conditions }, name: weather.name() }
}

test('a settlement takes the climate most of the country round it has', () => {
  assert.equal(climateOf(['desert', 'desert', 'savanna', 'grass', 'desert']), 'arid')
  assert.equal(climateOf(['snow', 'snow', 'snow', 'tundra', 'water']), 'cold')
  assert.equal(climateOf(['taiga', 'taiga', 'tundra', 'grass']), 'boreal')
  assert.equal(climateOf(['jungle', 'jungle', 'water']), 'tropic')
  assert.equal(climateOf(['grass', 'forest', 'hills', 'desert']), 'temperate')
  assert.equal(climateOf([]), 'temperate')

  // A port in the snow is a snow town however much sea it looks out on, and the fields
  // and roads round a settlement don't make it temperate.
  assert.equal(climateOf(['water', 'water', 'deep_water', 'water', 'water', 'snow', 'snow']), 'cold')
  assert.equal(climateOf(['farmland', 'farmland', 'road', 'farmland', 'tundra', 'taiga']), 'boreal')
  assert.equal(climateOf(['water', 'road', 'farmland']), 'temperate')
})

test('every climate but temperate has a complete building style', () => {
  for (const climate of ['arid', 'boreal', 'cold', 'tropic']) {
    const style = REGIONAL[climate]

    assert.ok(style, `no style for ${climate}`)
    assert.ok(style.walls.length > 0 && style.roofs.length > 0)
    assert.match(style.ground, /^#[0-9a-f]{6}$/)
  }

  assert.equal(REGIONAL.temperate, undefined)
})

test('weather settles on the values of its kind', () => {
  for (const kind of /** @type {(keyof typeof WEATHER)[]} */ (Object.keys(WEATHER))) {
    const { conditions, name } = settle(kind, 0)

    assert.equal(name, kind)

    for (const [key, value] of Object.entries(WEATHER[kind])) {
      const got = conditions[/** @type {keyof typeof conditions} */ (key)]

      assert.ok(Math.abs(got - value) < 0.02, `${kind} ${key}: ${got} against ${value}`)
    }
  }
})

test('dry country gets the wind of a storm but almost none of its rain', () => {
  const wet = settle('storm', 0)
  const dry = settle('storm', 1)

  assert.ok(wet.conditions.fall > 0.95)
  assert.ok(dry.conditions.fall < 0.15, `fall is ${dry.conditions.fall}`)
  assert.ok(dry.conditions.sun > 0.85, `sun is ${dry.conditions.sun}`)
  assert.ok(Math.abs(dry.conditions.wind - wet.conditions.wind) < 0.02)
  assert.equal(dry.name, 'dry wind')
  assert.equal(settle('clear', 1).name, 'clear')
})

test('people talk about the rain when it rains and the hour when it is late', () => {
  const air = (/** @type {number} */ fall, /** @type {number} */ day, /** @type {number} */ hour) =>
    /** @type {any} */ ({ conditions: { fall }, light: { day, hour } })
  const fair = smallTalk(3, air(0, 1, 12))

  assert.match(smallTalk(3, air(0.8, 1, 12)), /weather|rain/i)
  assert.match(smallTalk(3, air(0, 0.1, 23)), /late|fire|night/i)
  assert.equal(smallTalk(3, air(0, 1, 12)), fair, 'the same person repeats the same remark')
  assert.notEqual(smallTalk(4, air(0, 1, 12)), fair, 'the next person says something else')

  for (let who = -40; who < 40; who += 0.37) {
    assert.ok(smallTalk(who, air(0, 1, 6.5)).length > 5)
  }

  // Someone at a post talks about their work whatever the weather, and an unknown post
  // falls back to ordinary talk.
  assert.match(smallTalk(3, air(0.8, 1, 12), 'guard'), /peace|gates|roads|along/i)
  assert.match(smallTalk(1, air(0, 0.1, 23), 'innkeeper'), /fire|dark|ale/i)
  assert.equal(smallTalk(3, air(0, 1, 12), 'juggler'), fair)

  // Every post has something of its own to say, more than one thing, and says it whatever
  // the weather and the hour.
  const trades = [
    'guard', 'innkeeper', 'trader', 'traveller', 'farmhand', 'angler', 'lightkeeper', 'miller',
    'keeper', 'lord',
  ]

  for (const trade of trades) {
    const lines = new Set()

    for (let who = 0; who < 12; who++) {
      const line = smallTalk(who, air(0, 1, 12), trade)

      const inStorm = smallTalk(who, air(0.9, 0.1, 2), trade)

      assert.equal(inStorm, line, `${trade} changed with the weather`)
      lines.add(line)
    }

    assert.ok(lines.size >= 3, `${trade} has only ${lines.size} lines`)
    assert.ok(!lines.has(fair), `${trade} fell back to ordinary talk`)
  }
})

/**
 * A stretch of coast for tests: dry land west of x = 5, sloping into deep sea east of it.
 *
 * @type {any}
 */
const coast = {
  heightAt: (/** @type {number} */ x) => (x < 5 ? 0.2 : Math.max(-1, (5 - x) * 0.8)),
  blockedAt: () => 0,
}
const manifest = { seaLevel: 0, tileSizeMeters: 10 }

test('a village by the sea gets a pier running out into it, and one inland gets none', () => {
  const shore = harbourShore(manifest, coast, { kind: 'village', x: 3, y: 10 })

  assert.ok(shore, 'no shore found')
  assert.ok(shore.x > 4 && shore.x < 5.6, `pier root at x ${shore.x}`)
  assert.ok(Math.abs(Math.sin(shore.turn) - 1) < 0.1, 'the pier should run east, out to sea')
  assert.equal(harbourShore(manifest, coast, { kind: 'village', x: -20, y: 10 }), null)
  assert.equal(harbourShore(manifest, coast, { kind: 'shrine', x: 3, y: 10 }), null)
})

test('only a harbour town has a lighthouse, and it stands on dry ground', () => {
  const site = lighthouseSite(manifest, coast, { kind: 'town', x: 3, y: 10 })

  assert.ok(site, 'no lighthouse site')
  assert.ok(coast.heightAt(site.x, site.y) > 0, 'the lighthouse is in the water')
  assert.equal(lighthouseSite(manifest, coast, { kind: 'village', x: 3, y: 10 }), null)
  assert.equal(lighthouseSite(manifest, coast, { kind: 'town', x: -20, y: 10 }), null)
})

test('a village has a mill to its north unless the ground there is wet or closed', () => {
  const site = millSite(manifest, coast, { kind: 'village', x: 2, y: 10 })

  assert.ok(site, 'no mill site')
  assert.ok(Math.abs(site.y - 8.65) < 1e-9 && Math.abs(site.x - 2) <= 1.5)
  assert.equal(millSite(manifest, coast, { kind: 'town', x: 2, y: 10 }), null)
  assert.equal(millSite(manifest, coast, { kind: 'village', x: 9, y: 10 }), null)
  assert.equal(
    millSite(manifest, { ...coast, blockedAt: () => 1 }, { kind: 'village', x: 2, y: 10 }),
    null,
  )
})

test('hedges follow the lines between plots, with gates, and never border open country', () => {
  const everywhere = () => true
  const east = (/** @type {number} */ tx) => tx >= 10
  let edges = 0
  let hedged = 0

  for (let ty = 0; ty < 60; ty++) {
    for (let tx = 0; tx < 60; tx++) {
      const { west, north } = hedgesAt(everywhere, tx, ty)

      assert.ok(!west || tx % 2 === 0, 'a west hedge off the plot line')
      assert.ok(!north || ty % 2 === 0, 'a north hedge off the plot line')
      edges += (tx % 2 === 0 ? 1 : 0) + (ty % 2 === 0 ? 1 : 0)
      hedged += (west ? 1 : 0) + (north ? 1 : 0)
    }
  }

  // About one tile in three is left open as a gate.
  assert.ok(hedged / edges > 0.58 && hedged / edges < 0.75, `hedged share is ${hedged / edges}`)

  for (let ty = 0; ty < 40; ty++) {
    assert.equal(hedgesAt(east, 10, ty).west, false, 'a hedge between a field and open country')
    assert.deepEqual(hedgesAt(east, 9, ty), { west: false, north: false })
  }
})

test('sea ice lies only toward the poles, thickens poleward and is the same from both ends', () => {
  const width = 5120
  const depth = 5120
  const cover = (/** @type {number} */ z) => {
    let ice = 0

    for (let x = 0; x < 4000; x += 37) {
      ice += seaIceAt(x, z, width, depth) > 0.5 ? 1 : 0
    }

    return ice / Math.ceil(4000 / 37)
  }

  // Row 0 and row `depth` are the poles; the middle of the map is the equator.
  assert.equal(cover(depth / 2), 0)
  assert.equal(cover(depth * 0.25), 0)
  assert.equal(cover(depth * 0.1), 0, 'ice below its starting latitude')
  assert.ok(cover(depth * 0.04) > 0.03, `floes at the ice edge cover ${cover(depth * 0.04)}`)
  assert.ok(cover(depth * 0.04) < cover(depth * 0.005), 'ice should thicken toward the pole')
  assert.ok(cover(depth * 0.005) > 0.75, `pack ice covers ${cover(depth * 0.005)}`)

  // The map wraps, so a point is as icy one whole map further on.
  assert.equal(seaIceAt(300, 60, width, depth), seaIceAt(300, 60 + depth, width, depth))
  assert.equal(seaIceAt(300, 60, width, depth), seaIceAt(300, 60 - depth, width, depth))
})

test('a floe is the same floe a whole map further on, east or south', () => {
  // Maps of different sides, neither a whole number of the floes' wanted sizes.
  const width = 5120
  const depth = 3840
  // Adding a whole map to a coordinate rounds it, so the two answers differ in their
  // last places at a floe's soft edge and nowhere else.
  const sameWithin = 1e-6
  let edges = 0

  for (let x = 0; x < width; x += 13.7) {
    // Rows from the edge of the ice to the pole, at both ends of the map.
    for (const share of [0.012, 0.03, 0.04, 0.05, 0.955, 0.985]) {
      const z = share * depth
      const here = seaIceAt(x, z, width, depth)

      edges += here > 0 && here < 1 ? 1 : 0
      assert.ok(
        Math.abs(seaIceAt(x + width, z, width, depth) - here) < sameWithin,
        `ice at ${x}, ${z} is ${here} and a map east ${seaIceAt(x + width, z, width, depth)}`,
      )
      assert.ok(
        Math.abs(seaIceAt(x - 3 * width, z + 2 * depth, width, depth) - here) < sameWithin,
        `ice at ${x}, ${z} is not what it is three maps west and two south`,
      )
    }
  }

  assert.ok(edges > 40, `only ${edges} of the points looked at lie on a floe's edge`)
})

test('people keep their hours, including hours that run past midnight', () => {
  assert.equal(withinHours(12, [6.5, 18.5]), true)
  assert.equal(withinHours(6.5, [6.5, 18.5]), true)
  assert.equal(withinHours(18.5, [6.5, 18.5]), false)
  assert.equal(withinHours(3, [6.5, 18.5]), false)

  // An evening at the inn: in from five, home at one in the morning.
  assert.equal(withinHours(20, [17, 1]), true)
  assert.equal(withinHours(0.5, [17, 1]), true)
  assert.equal(withinHours(1, [17, 1]), false)
  assert.equal(withinHours(12, [17, 1]), false)

  // Someone with no hours given is always there.
  assert.equal(withinHours(4, undefined), true)
})

test('households are abed in the small hours and at no other time', () => {
  for (const hour of [6, 9, 12, 18, 22, 23.9, 0.2]) {
    assert.equal(abed(hour), 0, `abed at ${hour}`)
  }

  assert.equal(abed(2), 1)
  assert.equal(abed(4.4), 1)
  assert.ok(abed(1) > 0 && abed(1) < 1, 'going to bed takes the hour after half past midnight')
  assert.ok(abed(5) > 0 && abed(5) < 1, 'rising takes the hour before half past five')
})

test('the tide is high twice a day and low twice, and a day later is where it was', () => {
  assert.ok(Math.abs(tideAt(1.5) - TIDE_REACH) < 1e-9)
  assert.ok(Math.abs(tideAt(13.5) - TIDE_REACH) < 1e-9)
  assert.ok(Math.abs(tideAt(7.5) + TIDE_REACH) < 1e-9)
  assert.ok(Math.abs(tideAt(19.5) + TIDE_REACH) < 1e-9)
  assert.ok(Math.abs(tideAt(0) - tideAt(24)) < 1e-9)

  for (let hour = 0; hour <= 24; hour += 0.25) {
    assert.ok(Math.abs(tideAt(hour)) <= TIDE_REACH + 1e-9)
  }
})

test('it snows in cold country, near the poles and above the snow line, and nowhere else', () => {
  const world = {
    tileSizeMeters: 10,
    widthTiles: 512,
    heightTiles: 512,
    seaLevel: 0,
    terrains: [{ id: 'grass' }, { id: 'tundra' }],
  }
  const land = (/** @type {number} */ terrain) =>
    /** @type {any} */ ({ terrainAt: () => terrain, heightAt: () => 0.5 })
  const sea = /** @type {any} */ ({ terrainAt: () => 0, heightAt: () => -2 })

  // Row 256 is the equator of a 512-row map, rows 0 and 512 the poles.
  assert.equal(whereabouts(world, land(0), 100, 256, 5).freezing, false)
  assert.equal(whereabouts(world, land(0), 100, 256, 5).latitude, 0)
  assert.equal(whereabouts(world, land(1), 100, 256, 5).freezing, true, 'tundra is cold')
  assert.equal(whereabouts(world, land(0), 100, 256, SNOW_LINE_AT_EQUATOR + 3).freezing, true,
    'above the snow line')
  assert.equal(whereabouts(world, land(0), 100, 256, SNOW_LINE_AT_EQUATOR - 12).freezing, false,
    'below the snow line')
  assert.equal(whereabouts(world, land(0), 100, 500, 5).freezing, true, 'near the pole')

  // The snow line holds its height through the middle latitudes and is lower toward the
  // pole: a height under it at the equator is under it half way to the pole too, and
  // over it three quarters of the way.
  const underAtEquator = (snowLineAboveSea(0) + snowLineAboveSea(0.75)) / 2

  assert.equal(whereabouts(world, land(0), 100, 256, underAtEquator).freezing, false)
  assert.equal(whereabouts(world, land(0), 100, 256 + 128, underAtEquator).freezing, false)
  assert.equal(whereabouts(world, land(0), 100, 256 + 192, underAtEquator).freezing, true)

  // Open sea at the equator is water; frozen sea at the pole is snow underfoot.
  assert.equal(whereabouts(world, sea, 100, 256, -1).terrain, 'grass')
  assert.equal(whereabouts(world, sea, 100, 256, -1).onIce, false)
  assert.equal(whereabouts(world, land(0), 100, 500, 5).onIce, false, 'land is never sea ice')
  assert.equal(whereabouts(world, sea, 100, 256, -1).freezing, false)

  let icy = 0

  for (let x = 0; x < 400; x += 7) {
    icy += whereabouts(world, sea, x, 510, 0).terrain === 'snow' ? 1 : 0
  }

  assert.ok(icy > 30, `only ${icy} of 58 polar sea points were ice`)
})

test('a village sends a few hands to its fields and an angler to its pier', () => {
  // Fields lie between x = 12 and x = 14, and the sea east of that.
  const world = {
    widthTiles: 64,
    heightTiles: 64,
    tileSizeMeters: 10,
    seaLevel: 0,
    terrains: [{ id: 'grass' }, { id: 'farmland' }],
    landmarks: [{ kind: 'village', x: 10.5, y: 10.5 }],
  }
  const sampler = /** @type {any} */ ({
    terrainAt: (/** @type {number} */ x) => (x >= 12 && x < 14 ? 1 : 0),
    heightAt: (/** @type {number} */ x) => (x < 14 ? 0.2 : Math.max(-1, (14 - x) * 0.8)),
    blockedAt: () => 0,
  })
  const village = world.landmarks[0]
  const hands = farmhandsOf(world, sampler, village)

  assert.equal(hands.length, 3)

  for (const hand of hands) {
    assert.equal(sampler.terrainAt(hand.x), 1, 'a farmhand off the fields')
    assert.ok(Math.hypot(hand.x - village.x, hand.y - village.y) > 1.2, 'a farmhand in the houses')
  }

  assert.deepEqual(farmhandsOf(world, sampler, village), hands, 'the same hands each time')

  // The scarecrow has a field to itself.
  const crow = scarecrowOf(world, sampler, village)

  assert.ok(crow)
  assert.equal(sampler.terrainAt(crow.x), 1, 'the scarecrow is off the fields')
  assert.ok(hands.every((hand) => Math.hypot(hand.x - crow.x, hand.y - crow.y) > 0.5))
  assert.equal(scarecrowOf(world, sampler, { kind: 'town', x: 10.5, y: 10.5 }), null)
  assert.deepEqual(farmhandsOf(world, sampler, { kind: 'town', x: 10.5, y: 10.5 }), [])

  const angler = anglerOf(world, sampler, village)
  const shore = harbourShore(world, sampler, village)

  assert.ok(angler && shore)
  assert.ok(sampler.heightAt(angler.x) < 0, 'the angler should be out over the water')
  assert.ok(Math.abs(Math.hypot(angler.x - shore.x, angler.y - shore.y) * 10 - 15.11) < 0.05)

  // A harbour town's lighthouse has a keeper outside its door, on dry ground. A village
  // has no lighthouse and so no keeper.
  const keeper = lightkeeperOf(world, sampler, { kind: 'town', x: 10.5, y: 10.5 })

  assert.ok(keeper, 'no lighthouse keeper')
  assert.equal(keeper.trade, 'lightkeeper')
  assert.ok(sampler.heightAt(keeper.x) > 0, 'the keeper is standing in the sea')
  assert.equal(lightkeeperOf(world, sampler, village), null)

  // The miller stands in front of the village's mill, which is to its north.
  const miller = millerOf(world, sampler, village)
  const mill = millSite(world, sampler, village)

  assert.ok(miller && mill)
  assert.ok(Math.hypot(miller.x - mill.x, miller.y - mill.y) > 0.3, 'the miller is in the mill')
  assert.ok(Math.hypot(miller.x - mill.x, miller.y - mill.y) < 0.6)
  assert.equal(millerOf(world, sampler, { kind: 'town', x: 10.5, y: 10.5 }), null)

  // Speaking distance, and the hours each keeps.
  const near = createBystanders(world, sampler)

  assert.equal(near(hands[0].x + 0.1, hands[0].y, 1)?.trade, 'farmhand')
  assert.equal(near(hands[0].x + 0.1, hands[0].y, 0.5), undefined, 'farmhands go in before dusk')
  assert.equal(near(angler.x, angler.y + 0.1, 0.5)?.trade, 'angler')
  assert.equal(near(angler.x, angler.y + 0.1, 0.1), undefined, 'nobody fishes at night')
  assert.equal(near(village.x, village.y, 1), undefined, 'nobody stands in the village itself')
  assert.equal(near(40, 40, 1), undefined)
})

test('the two halves of the world are alike: latitude and cold mirror about the equator', () => {
  const world = {
    tileSizeMeters: 10, heightTiles: 512, seaLevel: 0, terrains: [{ id: 'grass' }],
  }
  const land = /** @type {any} */ ({ terrainAt: () => 0, heightAt: () => 0.5 })

  for (const offset of [0, 40, 120, 200, 250]) {
    const north = whereabouts(world, land, 50, 256 - offset, 30)
    const south = whereabouts(world, land, 50, 256 + offset, 30)

    assert.ok(Math.abs(north.latitude - south.latitude) < 1e-9, `rows ${offset} from the equator`)
    assert.equal(north.freezing, south.freezing)
  }

  // The map wraps, so a row one whole map further on is the same place.
  assert.equal(
    whereabouts(world, land, 50, 100, 30).latitude,
    whereabouts(world, land, 50, 100 + 512, 30).latitude,
  )
  assert.equal(whereabouts(world, land, 50, 0, 0).latitude, 1)
})

test('a stretch of hours and the rest of the day never overlap and leave no gap', () => {
  // Whatever the stretch, each quarter hour is either inside it or inside what is left
  // of the day, and never both.
  for (const [from, to] of [[6.5, 18.5], [17, 1], [9, 1], [0, 24], [22, 4]]) {
    let inside = 0

    for (let hour = 0; hour < 24; hour += 0.25) {
      const stretch = /** @type {[number, number]} */ ([from, to])
      const others = /** @type {[number, number]} */ ([to, from])
      const here = withinHours(hour, stretch)
      const rest = from === to ? !here : withinHours(hour, others)

      assert.notEqual(here, rest, `${hour} with ${from} to ${to}`)
      inside += here ? 0.25 : 0
    }

    assert.ok(Math.abs(inside - ((to - from + 24) % 24 || 24)) < 1e-9, `${from} to ${to}`)
  }
})
