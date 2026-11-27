// @ts-check

import assert from 'node:assert/strict'
import { readdir, readFile } from 'node:fs/promises'
import { test } from 'node:test'
import { easedToward, exponentialRamp, linearRamp } from '../renderer/audio/automation.js'
import {
  BURST_Q, burstPlan, fillNoise, LAYER_Q, layerPlan, noiseLength,
} from '../renderer/audio/noise-plan.js'
import { createSoundEvents, STEPS } from '../renderer/audio/soundscape-events.js'
import {
  gustSwing, gustTune, layerLevels, LAYERS, MASTER_LEVEL, meterLevel, MUTE_EASE_SECONDS,
  PATTER_LEVEL, seaSwell, SHELTERED_SHARE, weatherShare,
} from '../renderer/audio/soundscape-levels.js'
import { createSoundscape } from '../renderer/audio/soundscape.js'
import {
  THUNDER_ATTACK_SECONDS, THUNDER_END_LEVEL, THUNDER_FADE_SECONDS, THUNDER_FROM, THUNDER_TO,
  thunderLevel, thunderPlan,
} from '../renderer/audio/thunder-roll.js'
import {
  birdCallPlan, CRICKET_PULSES, cricketChirpPlan, frogCroakPlan,
} from '../renderer/audio/wildlife-calls.js'
import { LONGEST_STEP } from '../renderer/frame-step.js'
import { mulberry32 } from '../shared/rng.mjs'
import { createWorldSampler } from '../shared/world-sampler.mjs'
import { serveRootImports } from '../tools/fixtures/browser-root.mjs'
import { createRulesWorld } from '../tools/fixtures/rules-world.mjs'

// The listener imports `/shared/…` as the browser does; this lets Node resolve that, and
// must come before it is loaded.
serveRootImports()

const { listenIndoors, listenOutdoors } = await import('../renderer/audio/listener.js')

/** @typedef {import('../renderer/audio/soundscape.js').Scene} Scene */

/**
 * @param {Partial<Scene>} [parts] - What differs from a walk over a meadow at noon.
 * @returns {Scene} The scene.
 */
const scene = (parts = {}) => ({
  speed: 3, onFoot: true, surface: 'grass', rain: 0, wind: 0.2, surf: 0, underwater: false,
  sheltered: false, day: 1, life: 0.6, fire: 0, frogs: false, chorus: 0, ...parts,
})

/**
 * @param {ReturnType<typeof createSoundEvents>} events - The timing of the short sounds.
 * @param {number} frames - How many frames to play.
 * @param {number} dt - Each frame's length, in seconds.
 * @param {Scene} heard - What there is to hear in every one.
 * @returns {string[]} The kind of every sound that started, in order.
 */
const kindsOver = (events, frames, dt, heard) =>
  Array.from({ length: frames }, () => events.update(dt, heard)).flat()
    .map((sound) => sound.kind)

/**
 * A stand-in for Web Audio that accepts every call and remembers what its nodes were set
 * to and asked to do.
 *
 * @param {unknown[][]} log - Where each property set and each call is written.
 * @returns {any} The audio context.
 */
function fakeAudio(log) {
  const node = (/** @type {string} */ kind) => {
    /** @type {Record<string, any>} */
    const made = {}

    return new Proxy(made, {
      get(_, key) {
        if (typeof key === 'symbol') {
          return undefined
        }

        if (['gain', 'frequency', 'Q', 'playbackRate', 'pan'].includes(key)) {
          made[key] ??= node(`${kind}.${key}`)

          return made[key]
        }

        if (key === 'getChannelData') {
          return () => made.samples
        }

        return key in made ? made[key] : (/** @type {unknown[]} */ ...args) => {
          log.push([kind, key, ...args.filter((arg) => typeof arg !== 'object')])

          return args[0]
        }
      },
      set(_, key, value) {
        made[String(key)] = value
        log.push([kind, 'set', key, typeof value === 'object' ? '' : value])

        return true
      },
    })
  }

  return new Proxy({ state: 'running', currentTime: 0, sampleRate: 50, destination: {} }, {
    get(context, key) {
      if (key === 'createBuffer') {
        return (/** @type {number} */ _channels, /** @type {number} */ length) => {
          const buffer = node('buffer')

          buffer.samples = new Float32Array(length)

          return buffer
        }
      }

      return typeof key === 'string' && key.startsWith('create')
        ? () => node(key.slice('create'.length))
        : context[/** @type {'state'} */ (key)]
    },
  })
}

test('the loop of noise is the same samples for the same draws, one draw a sample', () => {
  const random = mulberry32(7)
  const samples = fillNoise(new Float32Array(400), random)
  const again = mulberry32(7)

  assert.equal(noiseLength(48000), 192000)
  assert.deepEqual(samples, fillNoise(new Float32Array(400), mulberry32(7)))
  assert.ok(samples.every((sample) => sample >= -1 && sample < 1))
  assert.ok(samples.some((sample) => sample < -0.9) && samples.some((sample) => sample > 0.9))
  assert.equal(samples[0], Math.fround(again() * 2 - 1))

  for (let draw = 1; draw < 400; draw++) {
    again()
  }

  assert.equal(random(), again(), 'filling 400 samples takes 400 draws')
})

test('a layer and a burst take their figures from their shape and two draws at most', () => {
  assert.deepEqual(layerPlan('lowpass', 380, undefined, () => 0),
    { type: 'lowpass', frequency: 380, q: LAYER_Q, rate: 0.8 })
  assert.ok(layerPlan('lowpass', 380, 0.4, () => 0.9999999999999999).rate <= 1.2)

  const draws = [0.5, 0.25]
  const burst = burstPlan({ type: 'bandpass', frequency: 1000, level: 0.2, seconds: 0.1 },
    () => /** @type {number} */ (draws.shift()))

  assert.deepEqual(burst, {
    type: 'bandpass', frequency: 1000, q: BURST_Q, level: 0.2, seconds: 0.1, offset: 0.75,
    duration: 0.12000000000000001,
  })
  assert.equal(draws.length, 0)
  assert.equal(burstPlan({ ...STEPS.wood }, () => 0).q, 3)
})

test('a level eases toward its target and the ramps run between their ends', () => {
  assert.equal(easedToward(0, 1, 0, 0.4), 0)
  assert.ok(Math.abs(easedToward(0, 1, 0.4, 0.4) - (1 - 1 / Math.E)) < 1e-15)
  assert.equal(easedToward(0.3, 0.7, 5, 0), 0.7)
  assert.ok(Math.abs(easedToward(easedToward(0, 1, 0.1, 0.4), 1, 0.2, 0.4)
    - easedToward(0, 1, 0.30000000000000004, 0.4)) < 1e-15, 'two steps come to the same place')
  assert.equal(linearRamp(0, 0.5, 0.5), 0.25)
  assert.equal(exponentialRamp(900, 90, 0), 900)
  assert.ok(Math.abs(exponentialRamp(900, 90, 0.5) - Math.sqrt(900 * 90)) < 1e-12)
  assert.equal(exponentialRamp(0, 1, 0.5), 0)
  assert.equal(exponentialRamp(-1, 1, 0.5), -1)
})

test('each animal calls in its own number of tones, and takes its draws in order', () => {
  for (const [draw, whistles] of [[0, 2], [0.24999999999999997, 2], [0.25, 3], [0.75, 5]]) {
    const draws = [0.5, draw, 0.5, ...Array.from({ length: 15 }, () => 0.5)]
    const call = birdCallPlan(0.1, () => /** @type {number} */ (draws.shift()))

    assert.equal(call.tones.length, whistles)
    assert.equal(draws.length, 15 - 3 * whistles, 'three draws a whistle after the first three')
    assert.equal(call.pan, 0)
    assert.equal(call.tones[0].start, 0)
    assert.ok(call.tones.every((tone) => tone.frequency >= 3400 * 0.9 && tone.slideTo))
  }

  const chirp = cricketChirpPlan(0.04, () => 0)

  assert.equal(chirp.tones.length, CRICKET_PULSES)
  assert.ok(chirp.tones.every((tone) => tone.frequency === 4200 && tone.slideTo === undefined))
  assert.equal(chirp.pan, -1)

  const croak = frogCroakPlan(0.07, () => 0.9999999999999999)

  assert.equal(croak.tones.length, 8)
  assert.ok(croak.tones[7].frequency > croak.tones[0].frequency, 'a croak rises')
})

test('a roof keeps the weather out and the sea drowns everything but its own rumble', () => {
  const storm = scene({ rain: 1, wind: 1, surf: 1, fire: 0.5 })
  const open = layerLevels(storm, 1, 1)
  const indoors = layerLevels({ ...storm, sheltered: true }, 1, 1)
  const under = layerLevels({ ...storm, underwater: true }, 1, 1)

  assert.deepEqual(Object.keys(open), Object.keys(LAYERS))
  assert.ok(indoors.wind < open.wind && indoors.rain < open.rain && indoors.surf < open.surf)
  assert.ok(indoors.patter > open.patter, 'rain drums on the roof')
  assert.deepEqual({ ...under, fire: 0 },
    { wind: 0, gust: 0, rain: 0, patter: 0, surf: 0, deep: 0.6, fire: 0 })
  assert.equal(open.deep, 0)
  assert.equal(gustTune(0), 500)
  assert.equal(gustTune(1), 1000)
  assert.equal(seaSwell(0), 0.6)
  assert.equal(gustSwing(0), 0.5)
  assert.equal(meterLevel(new Float32Array([0.5, -0.5, 0.5, -0.5])), 0.5)
  assert.ok(Number.isNaN(meterLevel(new Float32Array(0))))
})

test('thunder further off is fainter, and a roll takes one draw', () => {
  assert.equal(thunderLevel(0, 1), 0.5)
  assert.equal(thunderLevel(1, 1), 0.25)
  assert.deepEqual(thunderPlan(0.25, () => 0.5), { level: 0.25, offset: 1 })
})

test('a long frame gives one footstep, not a rattle of them in the frames after', () => {
  const events = createSoundEvents(mulberry32(3))
  const running = scene({ speed: 6, life: 0 })

  // Five seconds at 3.2 strides a second would be 32 steps' worth in one frame. It is
  // taken as the longest step, which is 0.64 of one step: no foot falls yet.
  assert.deepEqual(kindsOver(events, 1, 5, running), [])
  assert.equal(events.timers().stride, 3.2 * 2 * LONGEST_STEP)
  assert.deepEqual(kindsOver(events, 10, 0, running), [], 'no step is owed after it')
  assert.deepEqual(kindsOver(events, 1, 0.1, running), ['step'])
  assert.deepEqual(kindsOver(events, 1, 0.1, running), [], 'the walk goes on in step')
  assert.ok(events.timers().stride < 1)
})

test('footsteps keep time with the walk at any frame rate the game runs at', () => {
  for (const dt of [1 / 240, 1 / 60, 1 / 30, 0.1]) {
    const events = createSoundEvents(mulberry32(5))
    const steps = kindsOver(events, Math.round(10 / dt), dt, scene({ life: 0 }))

    // Three meters a second is two strides, four steps, a second.
    assert.ok(Math.abs(steps.length - 40) <= 1, `${steps.length} steps in 10 s at dt ${dt}`)
  }

  const events = createSoundEvents(mulberry32(5))

  assert.deepEqual(kindsOver(events, 600, 1 / 60, scene({ speed: 0.3, life: 0 })), [])
  assert.deepEqual(kindsOver(events, 600, 1 / 60, scene({ onFoot: false, life: 0 })), [])
})

test('birds call by day, crickets by night, frogs in the marsh and nothing under a roof', () => {
  const still = { speed: 0 }
  const over = (/** @type {Partial<Scene>} */ parts) =>
    new Set(kindsOver(
      createSoundEvents(mulberry32(11)), 3600, 1 / 60, scene({ ...still, ...parts })))

  assert.deepEqual(over({}), new Set(['bird']))
  assert.deepEqual(over({ day: 0 }), new Set(['cricket']))
  assert.deepEqual(over({ day: 0, frogs: true }), new Set(['frog', 'cricket']))
  assert.deepEqual(over({ day: 0.3, chorus: 1 }), new Set(['bird']), 'the chorus starts early')
  assert.deepEqual(over({ sheltered: true }), new Set())
  assert.deepEqual(over({ underwater: true }), new Set())
  assert.deepEqual(over({ life: 0.05 }), new Set())
  assert.deepEqual(over({ life: 0, fire: 0.5 }), new Set(['crackle']))
  assert.deepEqual(createSoundEvents().timers(), { stride: 0, nextCall: 2, nextCrackle: 0.3 })
})

test('the listener hears the sea from its shore and not from far inland', () => {
  const sampler = createWorldSampler(createRulesWorld())
  const air = /** @type {any} */ (
    { conditions: { fall: 0.5, wind: 0.3 }, light: { day: 1, hour: 6.5 } })
  /** @type {(x: number, y: number, terrain?: string, freezing?: boolean) => Scene} */
  const at = (x, y, terrain = 'grass', freezing = false) =>
    listenOutdoors({
      sampler, avatar: /** @type {any} */ ({ x, y, speed: 0.4, flying: false, swimming: false }),
      tileSize: 10, seaLevel: 0, terrain, freezing, underwater: false, air,
    })
  let shore = 0
  let inland = 0

  for (let y = 0.5; y < 24; y++) {
    for (let x = 0.5; x < 24; x++) {
      const wet = [[4, 0], [-4, 0], [0, 4], [0, -4], [3, 3], [-3, -3], [3, -3], [-3, 3]]
        .some(([dx, dy]) => sampler.heightAt(x + dx, y + dy) < 0)

      assert.equal(at(x, y).surf, wet ? 1 : 0)
      shore += wet ? 1 : 0
      inland += wet ? 0 : 1
    }
  }

  assert.ok(shore > 100 && inland > 20, `${shore} places by the sea and ${inland} inland`)
  assert.equal(at(3, 3).speed, 4)
  assert.equal(at(3, 3).chorus, 1)
  assert.equal(at(3, 3, 'constructor').surface, 'grass', 'only terrains the table lists')
  assert.equal(at(3, 3, 'constructor').life, 0.1)
  assert.equal(at(3, 3, 'swamp').frogs, true)
  assert.equal(at(3, 3, 'swamp', true).frogs, false)
  assert.equal(at(3, 3, 'snow', true).rain, 0, 'snow falls without a sound')
})

test('indoors a hearth burns, banked at night where the household sleeps', () => {
  const air = (/** @type {number} */ hour) =>
    /** @type {any} */ ({ conditions: { fall: 0.5, wind: 0.3 }, light: { day: 0, hour } })
  const room = (/** @type {string} */ title, outdoor = false) =>
    /** @type {any} */ ({ title, outdoor })

  assert.equal(listenIndoors(room('cottage'), 1, air(12), false, true).fire, 0.8)
  assert.ok(Math.abs(listenIndoors(room('cottage'), 1, air(3), false, true).fire - 0.32) < 1e-12)
  assert.equal(listenIndoors(room('tavern'), 1, air(3), false, true).fire, 0.8)
  assert.equal(listenIndoors(room('crypt'), 1, air(3), false, false).fire, 0.25)
  assert.equal(listenIndoors(room('crypt'), 1, air(3), false, false).surface, 'stone')
  assert.deepEqual(
    (({ fire, sheltered, wind, life, surface }) => ({ fire, sheltered, wind, life, surface }))(
      listenIndoors(room('yard', true), 1, air(3), false, false)),
    { fire: 0, sheltered: false, wind: 0.3, life: 0.4, surface: 'dirt' })
})

test('a roofed room whose plan has no hearth is heard with no fire', () => {
  const air = /** @type {any} */ ({ conditions: { fall: 0, wind: 0 }, light: { day: 1, hour: 12 } })
  const room = /** @type {any} */ ({ title: 'smithy', outdoor: false })

  assert.equal(listenIndoors(room, 1, air, false, false).fire, 0)
  assert.equal(listenIndoors(room, 1, air, false, true).fire, 0.8)
  assert.equal(listenIndoors(room, 1, air, false, false).sheltered, true)
})

test('the soundscape draws every chance from the source it is given', () => {
  const log = /** @type {unknown[][]} */ ([])
  const context = fakeAudio(log)
  const random = mulberry32(21)
  const twin = mulberry32(21)
  const mathRandom = Math.random
  const globals = /** @type {any} */ (globalThis)

  globals.AudioContext = function AudioContext() {
    return context
  }
  Math.random = () => {
    throw new Error('the soundscape drew from Math.random')
  }

  try {
    const sound = createSoundscape(false, random)

    sound.wake()

    // The loop of noise takes a draw a sample, then each of the seven layers one.
    const noise = fillNoise(new Float32Array(200), twin)
    const rates = Object.keys(LAYERS).map(() => layerPlan('lowpass', 0, 0, twin).rate)

    assert.deepEqual(
      log.filter(([kind, , key]) => kind === 'BufferSource.playbackRate' && key === 'value')
        .map(([, , , rate]) => rate),
      rates)
    assert.equal(noise.length, noiseLength(50))
    assert.deepEqual(
      log.filter(([kind, what, key]) => kind === 'BiquadFilter' && what === 'set' && key === 'type')
        .map(([, , , type]) => type),
      Object.values(LAYERS).map((layer) => layer.type))

    // From here on the device is handed exactly the sounds the rule works out.
    const events = createSoundEvents(twin)
    const walk = scene({ speed: 5, fire: 0.6 })
    let expected = 0

    log.length = 0

    for (let frame = 0; frame < 900; frame++) {
      context.currentTime += 1 / 60
      sound.update(1 / 60, walk)
      expected += events.update(1 / 60, walk).length
    }

    sound.thunder(1)
    assert.equal(thunderPlan(thunderLevel(1, 1), twin).offset,
      /** @type {unknown[]} */ (log.findLast(([kind, what]) =>
        kind === 'BufferSource' && what === 'start'))[3])
    assert.ok(expected > 60, `${expected} sounds in fifteen seconds`)
    assert.equal(log.filter(([kind, what]) =>
      (kind === 'StereoPanner' && what === 'connect')
      || (kind === 'BufferSource' && what === 'start')).length, expected + 1)
    assert.equal(random(), twin(), 'the device and the rule took the same number of draws')
  }
  finally {
    Math.random = mathRandom
    delete globals.AudioContext
  }
})

test('the sea is ground below the world\'s sea level, wherever that level stands', () => {
  const sampler = createWorldSampler(createRulesWorld())
  const air = /** @type {any} */ (
    { conditions: { fall: 0, wind: 0.3 }, light: { day: 1, hour: 12 } })
  /** @type {(x: number, y: number, seaLevel: number) => number} */
  const surf = (x, y, seaLevel) =>
    listenOutdoors({
      sampler, avatar: /** @type {any} */ ({ x, y, speed: 0, flying: false, swimming: false }),
      tileSize: 10, seaLevel, terrain: 'grass', freezing: false, underwater: false, air,
    }).surf
  let drained = 0
  let flooded = 0

  for (let y = 0.5; y < 24; y++) {
    for (let x = 0.5; x < 24; x++) {
      // A world whose sea stands a tile lower has its shores further out, and one whose
      // sea stands a tile higher has them further in.
      for (const seaLevel of [-1, 0.25, 1]) {
        const wet = [[4, 0], [-4, 0], [0, 4], [0, -4], [3, 3], [-3, -3], [3, -3], [-3, 3]]
          .some(([dx, dy]) => sampler.heightAt(x + dx, y + dy) < seaLevel)

        assert.equal(surf(x, y, seaLevel), wet ? 1 : 0, `at ${x}, ${y} with the sea at ${seaLevel}`)
      }

      drained += surf(x, y, 0) - surf(x, y, -1)
      flooded += surf(x, y, 1) - surf(x, y, 0)
    }
  }

  assert.ok(drained > 10 && flooded > 10, `${drained} shores lost and ${flooded} gained`)
  assert.equal(surf(3, 3, NaN), 0, 'a level that is not a number is no sea')
})

test('land creatures do not call over the open sea', () => {
  const sampler = createWorldSampler(createRulesWorld())
  const air = /** @type {any} */ (
    { conditions: { fall: 0, wind: 0.3 }, light: { day: 1, hour: 12 } })
  const over = (/** @type {string} */ terrain) =>
    listenOutdoors({
      sampler, avatar: /** @type {any} */ ({ x: 3, y: 3, speed: 0, flying: true, swimming: false }),
      tileSize: 10, seaLevel: 0, terrain, freezing: false, underwater: false, air,
    })

  for (const terrain of ['water', 'deep_water']) {
    const heard = over(terrain)

    assert.equal(heard.life, 0, `no birdsong over ${terrain}`)
    assert.deepEqual(
      kindsOver(createSoundEvents(mulberry32(11)), 3600, 1 / 60, { ...heard, speed: 0 }), [])
    assert.deepEqual(
      kindsOver(createSoundEvents(mulberry32(11)), 3600, 1 / 60, { ...heard, speed: 0, day: 0 }),
      [], 'nor crickets by night')
  }

  // In the shallows and on a river the land is a few steps off, and is heard.
  assert.equal(over('shallows').life, 0.1)
  assert.equal(over('river').life, 0.1)
})

test('snow is silent on a roof, a frozen yard has no crickets, and no rain is heard below ground', () => {
  const air = (/** @type {number} */ day) =>
    /** @type {any} */ ({ conditions: { fall: 0.5, wind: 0.3 }, light: { day, hour: 3 } })
  const room = (/** @type {string} */ title, outdoor = false) =>
    /** @type {any} */ ({ title, outdoor })
  const snowed = listenIndoors(room('cottage'), 1, air(0), true, true)

  assert.equal(listenIndoors(room('cottage'), 1, air(0), false, true).rain, 0.5)
  assert.equal(snowed.rain, 0, 'snow makes no sound on the roof')
  assert.equal(layerLevels(snowed, 1, 1).patter, 0)
  assert.equal(layerLevels(snowed, 1, 1).rain, 0)
  assert.ok(layerLevels(listenIndoors(room('cottage'), 1, air(0), false), 1, 1).patter
    > PATTER_LEVEL * 0.5, 'rain drums on it')

  assert.equal(listenIndoors(room('yard', true), 1, air(0), true).life, 0, 'no crickets in the frost')
  assert.equal(listenIndoors(room('yard', true), 1, air(0), true).rain, 0)
  assert.equal(listenIndoors(room('yard', true), 1, air(1), true).life, 0.4, 'birds by day')
  assert.equal(listenIndoors(room('yard', true), 1, air(0), false).life, 0.4)

  for (const title of ['cavern', 'crypt of kings']) {
    assert.equal(listenIndoors(room(title), 1, air(0), false).rain, 0, `no rain in a ${title}`)
  }
})

test('thunder is muffled by a roof and drowned by the sea, as the rest of the weather is', () => {
  assert.equal(weatherShare(scene()), 1)
  assert.equal(weatherShare(scene({ sheltered: true })), SHELTERED_SHARE)
  assert.equal(weatherShare(scene({ underwater: true })), 0)
  assert.equal(weatherShare(scene({ underwater: true, sheltered: true })), 0)
  assert.equal(thunderLevel(1, weatherShare(scene({ sheltered: true }))), 0.25 * SHELTERED_SHARE)
  assert.equal(thunderLevel(1, weatherShare(scene({ underwater: true }))), 0)

  // The same share is what the wind and the rain are heard at.
  const storm = scene({ rain: 1, wind: 1 })
  const open = layerLevels(storm, 1, 1)
  const indoors = layerLevels({ ...storm, sheltered: true }, 1, 1)

  assert.ok(Math.abs(indoors.rain - open.rain * SHELTERED_SHARE) < 1e-15)
  assert.ok(Math.abs(indoors.wind - open.wind * SHELTERED_SHARE) < 1e-15)

  // The device is handed the muffled roll, and none at all under the sea.
  const log = /** @type {unknown[][]} */ ([])
  const context = fakeAudio(log)
  const globals = /** @type {any} */ (globalThis)

  globals.AudioContext = function AudioContext() {
    return context
  }

  try {
    const sound = createSoundscape(false, mulberry32(2))
    const peak = () =>
      log.filter(([kind, what]) => kind === 'Gain.gain' && what === 'linearRampToValueAtTime')
        .map(([, , level]) => level)

    sound.wake()
    sound.thunder(1)
    assert.deepEqual(peak(), [0.25], 'nothing is heard yet, so nothing muffles it')
    sound.update(1 / 60, scene({ sheltered: true }))
    sound.thunder(1)
    assert.deepEqual(peak(), [0.25, 0.25 * SHELTERED_SHARE])
    sound.update(1 / 60, scene({ underwater: true }))
    sound.thunder(1)
    assert.equal(peak().length, 2, 'no roll is started under the sea')
  }
  finally {
    delete globals.AudioContext
  }
})

test('a frame of no finite length starts no sound and moves no timer', () => {
  const walk = scene({ speed: 5, fire: 0.6 })

  for (const dt of [NaN, Infinity, -Infinity, -0.5]) {
    const events = createSoundEvents(mulberry32(8))
    const twin = createSoundEvents(mulberry32(8))

    kindsOver(events, 30, 1 / 60, walk)
    kindsOver(twin, 30, 1 / 60, walk)

    const before = events.timers()

    assert.deepEqual(kindsOver(events, 1, dt, walk), [], `a frame of ${dt} s`)
    assert.deepEqual(events.timers(), before)
    assert.deepEqual(kindsOver(events, 600, 1 / 60, walk), kindsOver(twin, 600, 1 / 60, walk))
  }
})

test('the curves a program with no Web Audio is to run reach the figures the rules name', async () => {
  // `automation.js` is for the native mixer, which has no Web Audio to run these curves:
  // the mute, a layer's level and a roll of thunder are each named as one of them.
  assert.ok(Math.abs(easedToward(0, MASTER_LEVEL, MUTE_EASE_SECONDS * 5, MUTE_EASE_SECONDS)
    - MASTER_LEVEL) < MASTER_LEVEL * 0.01, 'five time constants is within a hundredth')
  assert.equal(linearRamp(0, 0.25, THUNDER_ATTACK_SECONDS / THUNDER_ATTACK_SECONDS), 0.25)
  assert.ok(Math.abs(exponentialRamp(0.25, THUNDER_END_LEVEL, 1) - THUNDER_END_LEVEL) < 1e-15)
  assert.ok(Math.abs(exponentialRamp(THUNDER_FROM, THUNDER_TO, 1) - THUNDER_TO) < 1e-12)
  assert.ok(THUNDER_FADE_SECONDS > THUNDER_ATTACK_SECONDS)

  // In the browser Web Audio runs them, so nothing there calls the file. If that changes,
  // the note at its top is to change with it.
  const audio = new URL('../renderer/audio/', import.meta.url)

  for (const file of await readdir(audio)) {
    if (file !== 'automation.js') {
      assert.doesNotMatch(await readFile(new URL(file, audio), 'utf8'), /from '.\/automation\.js'/)
    }
  }
})
