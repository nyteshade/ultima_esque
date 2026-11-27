// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { LONGEST_STEP } from '../renderer/frame-step.js'
import { createHudText } from '../renderer/hud-text.js'
import { createVerminRun } from '../renderer/interiors/dungeon/vermin-run.js'
import { CLIMATES, REGIONAL } from '../renderer/interiors/climate.js'
import { createIndoorStep } from '../renderer/interiors/indoor-step.js'
import { readPlaceKey } from '../renderer/interiors/place-key.js'
import { LONGEST_SIDE, placeSide } from '../renderer/interiors/place-side.js'
import { createResidentDays } from '../renderer/interiors/resident-days.js'
import { beamRows, flagGrid, flagstone, windowRows } from '../renderer/interiors/room-sizes.js'
import { createTownsfolkWalks } from '../renderer/interiors/townsfolk-walks.js'
import { createYardFlock } from '../renderer/interiors/yard-flock.js'
import { merlons } from '../renderer/interiors/yard-sizes.js'
import {
  SNOW_LINE_AT_EQUATOR, SNOW_LINE_AT_SEA_FROM, SNOW_LINE_FALLS_FROM, snowLine, whereabouts,
} from '../renderer/whereabouts.js'
import { legSwing } from '../renderer/wildlife/grazer-gait.js'
import { mulberry32 } from '../shared/rng.mjs'
import { NO_LENGTHS } from '../tools/fixtures/frame-lengths.mjs'


/** A sky at noon on a dry day. */
const NOON = { light: { hour: 12, day: 1 }, conditions: { fall: 0 } }

/** Nothing stands anywhere. */
const open = () => false

/**
 * Everything a rule holds, copied so that a later frame can't change it.
 *
 * @template T
 * @param {T} state - What the rule holds.
 * @returns {T} A copy.
 */
const copy = (state) => structuredClone(state)

/**
 * The rules indoors that are told a frame's length, each as what it holds and how a frame
 * of a given length is passed to it. Each has been run for a while, so everything in it
 * is moving.
 *
 * @returns {{ name: string, state: () => unknown, frame: (dt: number) => void }[]} Them.
 */
function movers() {
  const step = createIndoorStep()
  const days = createResidentDays([{ x: 0, z: 0, turn: 0, girth: 0.25 }])
  const folk = createTownsfolkWalks(8, 40, 30, open, [{ x: 5, z: 5 }])
  const flockDraws = mulberry32(3)
  const flock = createYardFlock(35, 30, open, flockDraws)
  const vermin = createVerminRun(
    [{ x: 0, z: 0 }, { x: 9, z: 0 }, { x: 0, z: 9 }, { x: 9, z: 9 }], open, 3511, mulberry32(4),
  )
  const list = [
    {
      name: 'the avatar indoors',
      state: () => [step.position.x, step.position.z, step.heading(), step.speed()],
      frame: (/** @type {number} */ dt) => step.update(dt, { x: 1, y: 0.4 }, true, 0.3, open),
    },
    {
      name: 'residents',
      state: () => days.residents,
      frame: (/** @type {number} */ dt) => days.update(dt, NOON, { x: 2, z: 1 }),
    },
    {
      name: 'townsfolk',
      state: () => folk.people,
      frame: (/** @type {number} */ dt) => folk.update(dt, 1, { x: 900, z: 900 }),
    },
    {
      name: 'the yard flock',
      state: () => flock.animals,
      frame: (/** @type {number} */ dt) => flock.update(dt, 1),
    },
    {
      name: 'dungeon vermin',
      state: () => [vermin.bats, vermin.rats],
      frame: (/** @type {number} */ dt) => vermin.update(dt),
    },
  ]

  for (const mover of list) {
    for (let frame = 0; frame < 240; frame++) {
      mover.frame(1 / 60)
    }
  }

  return list
}

test('indoors, a frame whose length is not a finite number moves nothing and sticks in nothing', () => {
  for (const length of NO_LENGTHS) {
    // Two of each, drawn alike: one is given a frame of no length where the other is
    // given the bad one, and they must stay alike through the good frames after it.
    const bad = movers()
    const none = movers()

    bad.forEach((mover, index) => {
      mover.frame(length)
      none[index].frame(0)
      assert.deepEqual(mover.state(), none[index].state(), `${mover.name}, a frame of ${length} s`)

      for (let frame = 0; frame < 30; frame++) {
        mover.frame(1 / 60)
        none[index].frame(1 / 60)
      }

      // `JSON.stringify` calls the replacer for every value however deep.
      let unfinished = 0

      JSON.stringify(mover.state(), (_, value) => {
        unfinished += typeof value === 'number' && !Number.isFinite(value) ? 1 : 0

        return value
      })
      assert.equal(unfinished, 0, `${mover.name} holds what is not a finite number`)
      assert.deepEqual(mover.state(), none[index].state(), `${mover.name}, after ${length} s`)
    })
  }
})

test('indoors, a frame however long is taken to have lasted the longest step', () => {
  const long = movers()
  const longest = movers()

  long.forEach((mover, index) => {
    const before = copy(mover.state())

    mover.frame(600)
    longest[index].frame(LONGEST_STEP)
    assert.deepEqual(mover.state(), longest[index].state(), mover.name)
    assert.notDeepEqual(mover.state(), before, `${mover.name} did not move at all`)
  })
})

test('a sheep in a yard walks as every grazer does, never with three legs together', () => {
  const flock = createYardFlock(35, 30, open, mulberry32(3))
  let strides = 0

  for (let frame = 0; frame < 1200; frame++) {
    flock.update(1 / 60, 1)

    for (const sheep of flock.animals.filter((animal) => !animal.hen && animal.walking)) {
      const together = Math.max(...sheep.legs.map((leg) =>
        sheep.legs.filter((other) => Math.abs(other - leg) < 1e-9).length))

      // Every leg crosses the others' swings now and then; three at once never happens
      // in a walk except where the stride has not begun.
      if (sheep.stride > 0 && Math.abs(Math.sin(sheep.stride * 0.6)) > 0.05) {
        assert.ok(together < 3, `legs ${sheep.legs} at stride ${sheep.stride}`)
        strides++
      }

      assert.deepEqual(
        sheep.legs, sheep.legs.map((_, leg) => legSwing(sheep.stride * 0.6, leg, 0.4)),
      )
    }
  }

  assert.ok(strides > 500, `only ${strides} strides of a walking sheep were looked at`)
})

test('a key whose seed, level, style or climate is not one is refused, not built from no number', () => {
  const malformed = [
    'town@abc', 'town@', 'town@1.5', 'town@-1', 'town@+1', 'town@01', 'town@1e3', 'town@ 1',
    'town@4294967296', 'town@NaN', 'town@1@swamp', 'town@1@', 'town@1@arid@more',
    'dungeon', 'dungeon:cave', 'dungeon:cave:1', 'dungeon:cave:1:1:1', 'dungeon:mine:1:1',
    'dungeon:cave:x:1', 'dungeon:cave:1:x', 'dungeon:cave:1:0', 'dungeon:cave::1', 'dungeon:cave:1:', 'dungeon:cave:1:1.5',
    'dungeon:constructor:1:1',
  ]

  for (const key of malformed) {
    assert.throws(() => readPlaceKey(key), {
      name: 'Error',
      message: `The key "${key}" is not dungeon:<cave|crypt>:<seed>:<level> or `
        + '<place>[@<seed>[@<climate>]] with whole numbers',
    }, key)
  }

  // A name that is no place is still told so, whatever follows it.
  assert.throws(() => readPlaceKey('tavern@abc'), /^Error: No plan for a place called "tavern@abc"$/)
  assert.deepEqual(readPlaceKey('town@0@cold'), { plan: 'town', seed: 0, climate: 'cold' })
  assert.deepEqual(readPlaceKey('inn@4294967295'), { plan: 'inn', seed: 4294967295, climate: undefined })
  assert.deepEqual(readPlaceKey('sanctum'), { plan: 'sanctum', seed: 1, climate: undefined })
  assert.deepEqual(readPlaceKey('dungeon:crypt:0:3'), { dungeon: 'crypt', seed: 0, level: 3 })
  assert.deepEqual([...CLIMATES].sort(), ['temperate', ...Object.keys(REGIONAL)].sort())
})

test('what is counted along a side refuses a side that is no length instead of counting for ever', () => {
  const refused = (/** @type {string} */ what, /** @type {number} */ side) => ({
    name: 'RangeError',
    message: `${what} is ${side} m: it must be a finite number of meters, no more than 1000`,
  })

  for (const side of [Infinity, -Infinity, NaN, 1e300, LONGEST_SIDE + 0.001]) {
    assert.throws(() => windowRows(side), refused('A room\'s depth', side))
    assert.throws(() => beamRows(side), refused('A room\'s depth', side))
    assert.throws(() => flagGrid(side, 7), refused('A floor\'s width', side))
    assert.throws(() => flagGrid(7, side), refused('A floor\'s depth', side))
    assert.throws(() => flagstone(0, 0, 7, side), refused('A floor\'s depth', side))
    assert.throws(() => merlons(side, 1.2, 8), refused('A wall\'s size along x', side))
    assert.throws(() => merlons(1.2, side, 8), refused('A wall\'s size along z', side))
    assert.throws(() => placeSide(side, 'A side'), refused('A side', side))
  }

  // The longest side is counted along, and no further than its length allows.
  assert.equal(placeSide(LONGEST_SIDE, 'A side'), LONGEST_SIDE)
  assert.equal(windowRows(LONGEST_SIDE).length, 277)
  assert.equal(beamRows(LONGEST_SIDE).length, 333)
  assert.equal(merlons(LONGEST_SIDE, 1.2, 8).offsets.length, 455)
  // A side nothing fits along has nothing along it.
  assert.deepEqual([windowRows(-5), beamRows(0), merlons(0, 0, 8).offsets.length], [[], [], 1])
  // Each beam stands where its number puts it.
  assert.deepEqual(beamRows(13.3), [-5.15, -5.15 + 3, -5.15 + 6, -5.15 + 9])
})

test('the snow line stands above the sea, not above a height of nothing', () => {
  const sampler = /** @type {any} */ ({ terrainAt: () => 0, heightAt: () => 9 })
  const world = (/** @type {number} */ seaLevel) => ({
    tileSizeMeters: 10, widthTiles: 64, heightTiles: 64, seaLevel, terrains: [{ id: 'grass' }],
  })
  // On the equator (half way down the map) the line stands SNOW_LINE_AT_EQUATOR meters
  // above the sea; it holds there to SNOW_LINE_FALLS_FROM and comes down to the sea by
  // SNOW_LINE_AT_SEA_FROM, falling all the way between.
  const freezingAt = (/** @type {number} */ seaLevel, /** @type {number} */ altitude) =>
    whereabouts(world(seaLevel), sampler, 5, 32, altitude).freezing
  const line = SNOW_LINE_AT_EQUATOR

  const falling = Array.from({ length: 9 }, (_, step) => snowLine(SNOW_LINE_FALLS_FROM
    + (SNOW_LINE_AT_SEA_FROM - SNOW_LINE_FALLS_FROM) * (step + 1) / 10, 0))

  assert.ok(SNOW_LINE_AT_EQUATOR > 0 && SNOW_LINE_FALLS_FROM < SNOW_LINE_AT_SEA_FROM)
  assert.equal(snowLine(0, 0), line)
  assert.equal(snowLine(SNOW_LINE_FALLS_FROM, 0), line)
  assert.ok(falling.every((height, at) => height < (falling[at - 1] ?? line) && height > 0),
    `the line does not fall all the way: ${falling.join(', ')}`)
  assert.equal(snowLine(SNOW_LINE_AT_SEA_FROM, 0), 0)
  assert.equal(snowLine(1, 0), 0)
  assert.equal(snowLine(0, 30), line + 30)
  assert.deepEqual([freezingAt(0, line), freezingAt(0, line + 0.5)], [false, true])
  // A sea 3 tiles of 10 m higher carries the line 30 m higher with it.
  assert.deepEqual(
    [freezingAt(3, line + 0.5), freezingAt(3, line + 30), freezingAt(3, line + 30.5)],
    [false, false, true],
  )
  assert.deepEqual([freezingAt(-3, line - 30), freezingAt(-3, line - 29.5)], [false, true])
})

test('the avatar\'s speed indoors is the step it took over the time, however far from the middle', () => {
  // Out by the far wall of the largest place the step is a small part of where the
  // avatar stands: the speed must still be the walking speed to the last few places,
  // not what is left of two large numbers taken from each other.
  for (const start of [0, 64.3, 999.7]) {
    const step = createIndoorStep()

    step.moveTo(start, -start)
    step.update(1 / 120, { x: 1, y: 0 }, false, 0, open)
    assert.ok(Math.abs(step.speed() - 4) <= 4 * Number.EPSILON, `from ${start}: ${step.speed()}`)
  }
})

test('a frame length that is no measurement is left out of the readout\'s frame time', () => {
  const avatar = /** @type {any} */ ({
    x: 3, y: 4, speed: 0, flying: false, submerged: false, swimming: false, notice: '',
  })
  const scene = { prompt: '', indoors: '', weather: 'clear', hour: 12 }
  const hud = createHudText({ widthTiles: 64, heightTiles: 64, landmarks: [] }, 'webgpu', () => 'grass')

  hud.update(16, avatar, 11, scene)

  for (const frameMs of NO_LENGTHS) {
    assert.equal(hud.update(frameMs * 1000, avatar, 11, scene), null, `a frame of ${frameMs} s`)
    assert.equal(hud.frameMs(), 16)
  }

  // The readout is still written when its time comes, with a frame time that is a number.
  assert.match(String(hud.update(200, avatar, 11, scene)), /\nframe {4}25\.2 ms \(40 fps\)/)
  // A long frame is a true measurement and is not cut short, as a step of the world is.
  hud.update(5000, avatar, 11, scene)
  assert.ok(hud.frameMs() > 250)
})
