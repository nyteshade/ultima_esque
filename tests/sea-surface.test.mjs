// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { createBubbleStream } from '../renderer/bubble-stream.js'
import {
  createRippleRings, RING_COUNT, RING_LIFE, RING_LIFT, RING_SIDES,
} from '../renderer/ripple-rings.js'
import { seaIceAt } from '../renderer/sea-ice.js'
import { createSea } from '../renderer/sea.js'
import {
  createSwimmerRings, isWading, STROKES_MOVING, STROKES_TREADING,
} from '../renderer/swimmer-rings.js'
import {
  FOAM_BREAKS, FOAM_EDGE, FOAM_HEIGHTS, foamAt, LAP,
} from '../renderer/terrain/shore.js'
import { TIDE_REACH } from '../renderer/tide-height.js'
import {
  seaRiseAt, seaSurfaceAt, SWELL, SWELL_HEIGHT, SWELL_MOST, swellWaves, waterGrid,
} from '../renderer/water-surface.js'
import { createWorldSampler } from '../shared/world-sampler.mjs'
import { serveRootImports } from '../tools/fixtures/browser-root.mjs'
import { createWalkWorld } from '../tools/fixtures/walk-world.mjs'

// The avatar and the collision import `/shared/…` as the browser does; this lets Node
// resolve that, and must come before they are loaded.
serveRootImports()

const { createAvatar } = await import('../renderer/avatar.js')
const { createCollision } = await import('../renderer/collision.js')

/** Length of a frame at 60 frames a second, in seconds. */
const FRAME = 1 / 60

/** How far below the surface a swimmer's feet are, in meters: `FLOAT_DEPTH` in avatar.js. */
const FLOAT_DEPTH = 0.55

/** How far a floe's top stands above the surface, in tiles: `ICE_TOP` in collision.js. */
const ICE_TOP = 0.003

/**
 * How near a floating thing must keep to the surface, in meters: a millimeter, far inside
 * what the eye can see and far outside what rounding gives.
 */
const NEAR = 0.001

const world = createWalkWorld()
const sampler = createWorldSampler(world)
const { tileSizeMeters: ts, seaLevel, widthTiles, heightTiles } = world.manifest
const [widthOfMap, depthOfMap] = [widthTiles * ts, heightTiles * ts]

/** How far the map runs before it repeats, east and south, in meters. */
const MAP = { width: widthOfMap, depth: depthOfMap }

/** High water, low water and mean level, in meters. */
const TIDES = [TIDE_REACH, -TIDE_REACH, 0]

test('the drawn surface meets the swell at the corners of its grid and runs straight between', () => {
  const grid = waterGrid(5120, 5120)
  const at = (/** @type {number} */ i, /** @type {number} */ j) =>
    /** @type {[number, number, number, number, number, number]} */ (
      [i * grid.across, j * grid.along, 421.5, TIDE_REACH, 5120, 5120])
  let apart = 0

  for (const [i, j] of [[0, 0], [37, 61], [-3, 12]]) {
    assert.equal(seaSurfaceAt(...at(i, j)), seaRiseAt(...at(i, j)), `corner ${i},${j}`)

    const cut = (seaRiseAt(...at(i, j + 1)) + seaRiseAt(...at(i + 1, j))) / 2

    assert.ok(Math.abs(seaSurfaceAt(...at(i + 0.5, j + 0.5)) - cut) < 1e-12, `cut ${i},${j}`)
    apart = Math.max(
      apart,
      Math.abs(seaSurfaceAt(...at(i + 0.5, j + 0.5)) - seaRiseAt(...at(i + 0.5, j + 0.5))),
    )
  }

  // Between corners the mesh and the swell part company by more than a centimeter, which
  // is why what floats asks where the surface is drawn.
  assert.ok(apart > 0.01, `the drawn surface is only ${apart} m off the swell`)
})

test('a swimmer floats in the surface at any tide and rides the swell', () => {
  for (const tide of TIDES) {
    const sea = Object.assign(createSea(world.manifest), { tide })
    const collision = createCollision(world, sampler, sea)
    const avatar = createAvatar(world, sampler, collision, { x: 5.2, y: 6.5 }, sea)
    const feet = () => seaLevel * ts + sea.riseAt(avatar.state.x * ts, avatar.state.y * ts)
      - FLOAT_DEPTH
    /** @type {number[]} */
    const heights = []

    // Two seconds to float up from the bed, then fifteen of treading water: the swell's
    // slowest wave turns once in fifteen.
    for (let frame = 0; frame < 17 * 60; frame++) {
      sea.seconds += FRAME
      avatar.update(FRAME, { x: 0, y: 0 }, false, 0)

      if (frame >= 2 * 60) {
        assert.ok(avatar.state.swimming, `tide ${tide}: not afloat at frame ${frame}`)
        assert.ok(
          Math.abs(avatar.state.altitude - feet()) < NEAR,
          `tide ${tide}, frame ${frame}: feet at ${avatar.state.altitude}, the surface `
          + `wants them at ${feet()}`,
        )
        heights.push(avatar.state.altitude)
      }
    }

    // It went up and down with the water, about the tide's own level.
    assert.ok(Math.max(...heights) - Math.min(...heights) > 0.1, `tide ${tide}: it lay still`)
    assert.ok(
      Math.abs((Math.max(...heights) + Math.min(...heights)) / 2 - (tide - FLOAT_DEPTH)) < 0.1,
      `tide ${tide}: it floats about ${(Math.max(...heights) + Math.min(...heights)) / 2}`,
    )
  }
})

test('a floe is stood on where it is drawn: in the surface, at any tide', () => {
  // The thinnest ice that bears weight: toward the open sea, where the tide and the swell
  // are least died away and a floe moves most.
  /** @type {{ x: number, y: number } | null} */
  let floe = null

  for (let row = 0; row < 480 && !floe; row++) {
    for (let column = 0; column < 480 && !floe; column++) {
      const [x, y] = [column * 0.05, 4 - row * 0.008]

      if (sampler.heightAt(x, y) < seaLevel - 0.05
        && seaIceAt(x * ts, y * ts, widthOfMap, depthOfMap) > 0.5) {
        floe = { x, y }
      }
    }
  }

  assert.ok(floe, 'the made-up world has no floe over deep water')

  /** @type {number[]} */
  const tops = []

  for (const tide of TIDES) {
    const sea = Object.assign(createSea(world.manifest), { tide, seconds: 12.5 })
    const collision = createCollision(world, sampler, sea)
    const footing = collision.footingAt(floe.x, floe.y)
    const drawn = seaLevel + sea.riseAt(floe.x * ts, floe.y * ts) / ts

    assert.equal(footing.surface, 'ice')
    assert.ok(Math.abs(footing.height - drawn - ICE_TOP) < 1e-12, `tide ${tide}`)
    tops.push(footing.height * ts)

    // Someone standing on it is carried with it.
    const avatar = createAvatar(world, sampler, collision, floe, sea)

    for (let frame = 0; frame < 600; frame++) {
      sea.seconds += FRAME
      avatar.update(FRAME, { x: 0, y: 0 }, false, 0)
      assert.ok(!avatar.state.swimming)
      assert.ok(
        Math.abs(avatar.state.altitude - collision.groundAt(floe.x, floe.y) * ts) < NEAR,
        `tide ${tide}, frame ${frame}: the feet have left the floe`,
      )
    }
  }

  assert.ok(tops[0] - tops[1] > 0.05, `the floe rose only ${tops[0] - tops[1]} m with the tide`)
})

test('a bubble is gone where the surface is, not at mean sea level', () => {
  const south = depthOfMap / 2

  for (const tide of TIDES) {
    const sea = Object.assign(createSea(world.manifest), { tide })
    const stream = createBubbleStream(seaLevel * ts, sea.riseAt, () => 0.5, MAP)
    let highest = -Infinity

    for (let frame = 0; frame < 600; frame++) {
      sea.seconds += FRAME

      for (const bubble of stream(FRAME, 60, seaLevel * ts - 2, south, frame < 5)) {
        if (bubble.radius > 0) {
          const surface = seaLevel * ts + sea.riseAt(bubble.x, bubble.z)

          assert.ok(bubble.y < surface, `tide ${tide}: a bubble above the water at ${bubble.y}`)
          highest = Math.max(highest, bubble.y - surface)
        }
      }
    }

    // It got to within a frame's rise of the surface before it went.
    assert.ok(highest > -0.1, `tide ${tide}: bubbles went ${-highest} m short of the surface`)
  }
})

test('wading is judged against the surface where the avatar is', () => {
  const standing = { speed: 0, flying: false, swimming: false, submerged: false }

  // Ground 20 cm under mean sea level: under water at high tide, dry at low.
  assert.equal(isWading(standing, -0.2, -0.2, TIDE_REACH), true)
  assert.equal(isWading(standing, -0.2, -0.2, -TIDE_REACH), false)
})

test('a ring is lifted just clear of the folds of the surface it lies on', () => {
  const steepest = swellWaves(widthOfMap, depthOfMap)
    .reduce((sum, wave) => sum + wave.weight * Math.hypot(wave.east, wave.south), 0) * SWELL_HEIGHT
  // The largest ring is a ship's wake, 9 m across.
  const side = 9 * Math.sin(Math.PI / RING_SIDES)

  assert.ok(RING_LIFT >= side / 2 * steepest, `a side cuts ${side / 2 * steepest} m under a fold`)
  assert.ok(RING_LIFT <= 0.02, 'a ring hangs visibly over the water')
})

test('foam starts at the water\'s edge and thins to nothing where the lap has run to', () => {
  const grain = FOAM_BREAKS.mean

  for (const lap of [LAP.mean - LAP.reach, LAP.mean, LAP.mean + LAP.reach]) {
    assert.ok(lap > 0, 'the lap always runs above the surface')
    // No dry sand between the water and its foam.
    assert.equal(foamAt(0, lap, grain), 1)
    assert.ok(foamAt(lap * 0.6, lap, grain) > 0 && foamAt(lap * 0.6, lap, grain) < 1)
    assert.equal(foamAt(lap, lap, grain), 0)
    assert.equal(foamAt(-FOAM_EDGE[1], lap, grain), 0)
    // The grain tears it into patches on the way up.
    assert.equal(foamAt(lap * 0.5, lap, 0.72), 0)
    assert.ok(foamAt(lap * 0.5, lap, 1) > 0.9)
  }
})

test('the heights foam is looked for between hold every place the surface can put it', () => {
  assert.equal(SWELL_MOST, SWELL_HEIGHT * SWELL.reduce((sum, wave) => sum + wave.weight, 0))

  for (let draw = 0; draw < 2000; draw++) {
    const [x, z, seconds] = [draw * 37.1, draw * 91.7, draw * 3.3]

    for (const tide of TIDES) {
      const rise = seaSurfaceAt(x, z, seconds, tide, 5120, 5120)

      assert.ok(rise - FOAM_EDGE[1] >= FOAM_HEIGHTS[0])
      assert.ok(rise + LAP.mean + LAP.reach <= FOAM_HEIGHTS[1])
    }
  }
})

/** Frame lengths that are not lengths: a clock that gave no answer or ran backwards. */
const BROKEN_CLOCK = [NaN, Infinity, -Infinity, -0.25]

test('a frame that is not a length moves no ring, bubble or stroke, and nothing sticks', () => {
  const rings = createRippleRings(MAP)
  const stream = createBubbleStream(0, () => 0, () => 0.5, MAP)
  const strokes = createSwimmerRings()
  const swimmer = { speed: 1, flying: false, swimming: true, submerged: false }
  const copy = (/** @type {unknown} */ value) => JSON.parse(JSON.stringify(value))

  rings.emit(10, 20, 3)

  for (let frame = 0; frame < 30; frame++) {
    rings.update(FRAME, 10, 20)
    stream(FRAME, 10, -6, 20, true)
    strokes(FRAME, swimmer, true)
  }

  const spread = copy(rings.update(0, 10, 20))
  const risen = copy(stream(0, 10, -6, 20, false))

  for (const broken of BROKEN_CLOCK) {
    assert.deepEqual(copy(rings.update(broken, 10, 20)), spread, `rings after ${broken}`)
    assert.deepEqual(copy(stream(broken, 10, -6, 20, false)), risen, `bubbles after ${broken}`)
    assert.deepEqual(strokes(broken, swimmer, true), [], `a stroke after ${broken}`)
  }

  // The next good frames go on: the ring spreads, the bubbles rise, the strokes come.
  assert.ok(rings.update(FRAME, 10, 20)[0].radius > spread[0].radius)
  assert.ok(stream(FRAME, 10, -6, 20, false)[0].y > risen[0].y)

  let made = 0

  for (let frame = 0; frame < 60; frame++) {
    made += strokes(FRAME, swimmer, true).length
  }

  assert.ok(made === 2 || made === 3, `${made} strokes in a second after a broken clock`)
})

test('a swimmer strokes and a diver breathes at the same rate whatever the frame rate', () => {
  for (const rate of [10, 30, 60, 120]) {
    const seconds = 40

    for (const [speed, each] of [[1, STROKES_MOVING], [0, STROKES_TREADING]]) {
      const strokes = createSwimmerRings()
      const swimmer = { speed, flying: false, swimming: true, submerged: false }
      let made = -3

      for (let frame = 0; frame < seconds * rate; frame++) {
        made += strokes(1 / rate, swimmer, true).length
      }

      // Less the three rings of the splash on the first frame, and with the stroke that
      // is ready as the swimmer enters the water.
      assert.ok(Math.abs(made - 1 - seconds * each) <= 1,
        `${made} strokes in ${seconds} s at ${rate} fps, at speed ${speed}`)
    }

    // Bursts of five bubbles 0.09 s apart with a pause of 1.6 s and a draw of 0.5 more:
    // a burst every 4 * 0.09 + 2.1 = 2.46 s. At 10 fps a frame is longer than the time
    // between two bubbles of a burst, and one bubble leaves a frame: 4 * 0.1 + 2.1.
    const stream = createBubbleStream(0, () => 0, () => 0.5, MAP)
    const burst = rate === 10 ? 2.5 : 2.46
    let breathed = 0
    let before = stream(0, 0, -50, 0, false).map((bubble) => bubble.y)

    for (let frame = 0; frame < seconds * rate; frame++) {
      const now = stream(1 / rate, 0, -50, 0, true).map((bubble) => bubble.y)

      breathed += now.filter((y, index) => y < before[index]).length
      before = now
    }

    assert.ok(Math.abs(breathed - 5 * seconds / burst) <= 5,
      `${breathed} bubbles in ${seconds} s at ${rate} fps`)
  }
})

test('rings and bubbles follow an avatar handed over wrapped across the seam', () => {
  for (const axis of ['east', 'south']) {
    const at = (/** @type {number} */ along) =>
      /** @type {[number, number]} */ (axis === 'east' ? [along, 900] : [900, along])
    const rings = createRippleRings(MAP)
    const stream = createBubbleStream(0, () => 0, () => 0.5, MAP)
    const period = axis === 'east' ? MAP.width : MAP.depth

    // A swimmer two meters short of the seam, then two meters past it and wrapped.
    rings.emit(...at(period - 2), 3)
    rings.update(FRAME, ...at(period - 2))
    stream(FRAME, at(period - 2)[0], -6, at(period - 2)[1], true)

    const [ring] = rings.update(FRAME, ...at(2))
    const [bubble] = stream(FRAME, at(2)[0], -6, at(2)[1], true)

    for (const [name, thing] of /** @type {const} */ ([['ring', ring], ['bubble', bubble]])) {
      const along = axis === 'east' ? thing.x : thing.z

      assert.ok(Math.abs(along + 2) < 0.2, `${axis}: the ${name} is at ${along}, not -2`)
    }
  }

  assert.equal(createRippleRings(MAP).update(0, 0, 0).length, RING_COUNT)
  assert.ok(RING_LIFE > 0)
})
