// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import * as THREE from 'three'
import { createHudText } from '../renderer/hud-text.js'
import { createIndoorStep, WALK_SPEED } from '../renderer/interiors/indoor-step.js'
import { flickerLevel, createFlicker } from '../renderer/interiors/flicker.js'
import { entryFor, PLANNED, readPlaceKey } from '../renderer/interiors/place-key.js'
import { createResidentDays, NOT_THERE } from '../renderer/interiors/resident-days.js'
import { windowRows } from '../renderer/interiors/room-sizes.js'
import { PUFFS, puffAt } from '../renderer/interiors/smoke-puffs.js'
import { createTownsfolkWalks } from '../renderer/interiors/townsfolk-walks.js'
import { createYardFlock } from '../renderer/interiors/yard-flock.js'
import { merlons } from '../renderer/interiors/yard-sizes.js'
import {
  actionFor, BINDINGS, createDoubleTap, createSpeech, spokenTo,
} from '../renderer/key-bindings.js'
import { mulberry32 } from '../shared/rng.mjs'
import { serveRootImports } from '../tools/fixtures/browser-root.mjs'
import { fakeDocument } from '../tools/fixtures/fake-canvas.mjs'

// The modules that draw import `/shared/…` and `three` as the browser does, and paint
// their textures on a canvas as they load; this lets Node load them.
serveRootImports()

const fake = fakeDocument()
const { createInteriors } = await import('../renderer/interiors/interior.js')
const { PLANS } = await import('../renderer/interiors/plans.js')
const { cottage, crate } = await import('../renderer/interiors/furniture.js')
  .then(async (furniture) => ({
    crate: furniture.crate,
    cottage: (await import('../renderer/interiors/rooms/cottage.js')).cottage,
  }))
const { crate: crateBuilder } = await import('../renderer/interiors/furniture/crate.js')
const { createVermin } = await import('../renderer/interiors/dungeon/vermin.js')
const { planLevel } = await import('../renderer/interiors/dungeon/level-plan.js')
const { planLayout } = await import('../renderer/interiors/plan-layout.js')
const { createHud } = await import('../renderer/hud.js')
const { bindKeys } = await import('../renderer/keys.js')

fake.remove()

/** A sky at an hour, with so much daylight and so much rain. */
const sky = (/** @type {number} */ hour, /** @type {number} */ day, fall = 0) =>
  ({ light: { hour, day }, conditions: { fall } })

/** An avatar standing on a map, as the readout is told of it. */
const avatar = /** @type {any} */ ({
  x: 3, y: 4, speed: 0, flying: false, submerged: false, swimming: false, notice: '',
})

/** A scene out of doors at noon. */
const outdoors = { prompt: '', indoors: '', weather: 'clear', hour: 12 }

test('the readout of a world with no landmarks leaves the place out instead of failing', () => {
  const hud = createHudText({ widthTiles: 64, heightTiles: 64, landmarks: [] }, 'webgpu', () => 'grass')
  const written = hud.update(250, avatar, 11, outdoors)

  assert.equal(written?.split('\n')[0], 'tile     3.0, 4.0')
  assert.equal(
    hud.update(250, avatar, 11, { ...outdoors, indoors: 'cottage' })?.split('\n')[0],
    'inside   cottage',
  )
})

test('the readout names the nearest landmark across the seam and is written five times a second', () => {
  const landmarks = [{ name: 'Far', x: 30, y: 30 }, { name: 'Near', x: 63, y: 4 }]
  const hud = createHudText({ widthTiles: 64, heightTiles: 64, landmarks }, 'webgpu', () => 'grass')

  assert.equal(hud.update(199, avatar, 11, outdoors), null)
  assert.match(String(hud.update(1, avatar, 11, outdoors)), /^Near is 4 tiles away\n/)
  assert.equal(hud.update(100, avatar, 11, outdoors), null)

  const page = /** @type {any} */ ({ textContent: 'before' })
  const drawn = createHud(
    page,
    /** @type {any} */ ({ manifest: { widthTiles: 64, heightTiles: 64, landmarks } }),
    /** @type {any} */ ({}),
    'webgpu',
  )

  drawn.update(10, avatar, 11, { ...outdoors, ground: 'sea ice' })
  assert.equal(page.textContent, 'before')
  drawn.update(190, avatar, 11, { ...outdoors, ground: 'sea ice' })
  assert.match(page.textContent, /\nterrain {2}sea ice\n/)
})

test('a rat sits in its own chamber, not at the middle of the level, before it first runs', () => {
  const scene = new THREE.Scene()
  const dens = [{ x: 20, z: -12 }, { x: -8, z: 16 }, { x: 4, z: 28 }, { x: -24, z: -20 }]
  const vermin = createVermin(scene, dens, () => false, 11, mulberry32(5))
  const rats = scene.children.filter((group) => group.children.length === 2)

  assert.ok(rats.length > 0, 'the level has no rats to look at')
  vermin(0)

  for (const rat of rats) {
    assert.ok(
      dens.some((den) => den.x === rat.position.x && den.z === rat.position.z),
      `a rat is at ${rat.position.x}, ${rat.position.z}`,
    )
  }
})

test('every planned place has a plan, and a landmark opens into the place its key reads back as', () => {
  assert.deepEqual([...PLANNED].sort(), Object.keys(PLANS).sort())

  const interiors = createInteriors()

  assert.equal(interiors.entryFor({ model: 'waystone', x: 1, y: 1 }), null)
  assert.equal(interiors.entryFor({ model: 'shrine', x: 1, y: 1 }), 'sanctum')
  assert.equal(interiors.entryFor, entryFor)

  const village = { model: 'village', x: 9.25, y: 3 }
  const key = /** @type {string} */ (interiors.entryFor(village, 'cold'))
  const place = interiors.get(key)

  assert.deepEqual(
    readPlaceKey(key),
    { plan: 'village', seed: Number(key.split('@')[1]), climate: 'cold' },
  )
  assert.equal(place.title, 'village')
  assert.equal(place.cold, true)
  assert.equal(interiors.get(key), place)
  assert.throws(() => interiors.get('tavern@3'), /No plan for a place called "tavern@3"/)

  const cave = /** @type {string} */ (interiors.entryFor({ model: 'cave', x: 2, y: 2 }))
  const level = interiors.get(cave)

  assert.equal(level.title, 'cavern, level 1')
  assert.equal(level.doors[1].to, cave.replace(/:1$/, ':2'))
  assert.equal(level.blocked(level.spawn.x, level.spawn.z), false)
})

test('an item says what built it and is otherwise what its builder made', () => {
  const plain = crateBuilder(2, -3, 0.6)
  const said = crate(2, -3, 0.6)

  assert.deepEqual(said.made, { kind: 'crate', args: [2, -3, 0.6] })
  assert.deepEqual(said.collider, plain.collider)
  assert.equal(said.parts.length, plain.parts.length)
  assert.ok(cottage(3).items.every((item) => typeof item.made?.kind === 'string'))
  assert.ok(planLevel('crypt', 9, 3).items.every((item) => typeof item.made?.kind === 'string'))
})

test('a plan comes to its doors and haunts, and a room keeps its camera inside its walls', () => {
  const town = planLayout(PLANS.town(4, 'temperate'))
  const room = planLayout(PLANS.hall())

  assert.equal(town.doors[0].label, 'leave')
  assert.ok(town.doors.length > 10)
  assert.ok(town.haunts.length >= town.doors.length - 1)
  assert.equal(town.folk, Math.round(116 * 96 / 700))
  assert.equal(town.lamps.length, 6)
  assert.equal(room.folk, 0)
  assert.deepEqual(room.lamps, [])

  const kept = room.confine({ x: 30, y: 2, z: 0 }, { x: 0, y: 2, z: 0 })

  assert.ok(Math.abs(kept.x - 6.7) < 1e-12 && kept.y === 2 && kept.z === 0)
  assert.deepEqual(
    town.confine({ x: 300, y: 2, z: 0 }, { x: 0, y: 2, z: 0 }),
    { x: 300, y: 2, z: 0 },
  )
})

test('townsfolk are the same people each visit, go in at dusk and face whoever walks up', () => {
  const open = () => false
  const first = createTownsfolkWalks(8, 40, 30, open, [{ x: 5, z: 5 }])
  const again = createTownsfolkWalks(8, 40, 30, open, [{ x: 5, z: 5 }])

  assert.deepEqual(first.people, again.people)
  first.update(0.1, 0.2, { x: 900, z: 900 })
  assert.deepEqual(
    first.people.map((person) => person.out),
    [true, false, false, false, true, false, false, false],
  )
  assert.deepEqual(first.abroad().length, 2)
  assert.ok(first.people[0].lit && !first.people[1].lit)

  const met = first.people[0]

  first.update(0.1, 1, { x: met.at.x, z: met.at.z + 1 })
  assert.equal(met.turn, 0)
  assert.ok(met.wait >= 0.5)
})

test('someone with a bed is in it after dark, out of the way and not to be spoken to', () => {
  const days = createResidentDays([
    { x: 1, z: 1, turn: 0, bed: { x: 4, z: 0 }, girth: 0.25, trade: 'guard' },
    { x: -2, z: 0, turn: 0, seat: 0.5, hours: [17, 1], girth: 0.25 },
  ])

  days.update(0.1, sky(12, 1), { x: 1, z: 3 })
  assert.deepEqual(days.awake(), [{ x: 1, z: 1, trade: 'guard' }])
  assert.equal(days.residents[1].hw, NOT_THERE)

  // Rain after eight brings the sitter in early.
  days.update(0.1, sky(12, 1, 0.9), { x: 1, z: 3 })
  assert.equal(days.residents[1].away, false)
  assert.equal(days.residents[1].hw, 0.25)

  days.update(0.1, sky(23, 0), { x: 1, z: 3 })
  assert.deepEqual(days.residents[0].bedAt, { x: 4, y: 0.62, z: 0.9 })
  assert.equal(days.residents[0].lying, true)
  assert.equal(days.residents[0].hw, NOT_THERE)
  assert.deepEqual(days.awake(), [{ x: -2, z: 0, trade: undefined }])
})

test('hens are shut in at night, sheep lie down, and the same draws give the same day', () => {
  const run = () => {
    const flock = createYardFlock(35, 30, () => false, mulberry32(3))

    for (let frame = 0; frame < 300; frame++) {
      flock.update(1 / 30, frame < 150 ? 1 : 0)
    }

    return flock.animals
  }
  const animals = run()

  assert.deepEqual(animals, run())
  assert.ok(animals.slice(0, 8).every((animal) => animal.hen && !animal.shown))
  assert.ok(animals.slice(8).every((animal) => !animal.hen && animal.shown && animal.down === 1))
  assert.ok(animals.slice(8).every((animal) => Math.abs(animal.y + 0.34) < 1e-12))
})

test('the avatar slides along a wall indoors, and a frame of no length leaves its speed', () => {
  const step = createIndoorStep()
  const wall = (/** @type {number} */ x) => x > 1

  step.moveTo(0.9, 0)
  step.update(0.1, { x: 1, y: 1 }, false, 0, wall)
  assert.equal(step.position.x, 0.9)
  assert.ok(step.position.z < 0)
  assert.ok(step.speed() > 0 && step.speed() < WALK_SPEED)

  const speed = step.speed()

  step.update(0, { x: 1, y: 1 }, false, 0, wall)
  assert.equal(step.speed(), speed)
  step.update(0.1, { x: 0, y: 0 }, false, 0, wall)
  assert.equal(step.speed(), 0)
})

test('windows, teeth, puffs and flames are counted and placed by their rules', () => {
  assert.deepEqual(windowRows(10), [-2.8, 0.8000000000000003])
  assert.deepEqual(windowRows(3.7), [])
  assert.deepEqual(merlons(4.4, 1.2, 4.9).offsets, [])
  assert.deepEqual(merlons(4.4, 1.2, 5).offsets.length, 2)

  const chimney = { x: 0, y: 5, z: 0 }
  const calm = puffAt(chimney, 0, PUFFS / 2, 0, 0, { x: 1, z: 0 })
  const gale = puffAt(chimney, 0, PUFFS / 2, 0, 1, { x: 1, z: 0 })

  assert.ok(gale.x > calm.x && gale.y < calm.y)

  const lights = /** @type {any[]} */ ([{ intensity: 10 }, { intensity: 4 }])
  const flicker = createFlicker(lights)

  flicker(3.5, 0.5)
  assert.equal(lights[0].intensity, 10 * flickerLevel(3.5, 0) * 0.5)
  assert.equal(lights[1].intensity, 4 * flickerLevel(3.5, 1) * 0.5)
})

test('each key does one thing, two taps take off, and what was said fades after five seconds', () => {
  assert.equal(actionFor('KeyE'), 'use')
  assert.equal(actionFor('constructor'), undefined)
  assert.equal(new Set(Object.values(BINDINGS)).size, 11)

  const tap = createDoubleTap()

  assert.deepEqual([0, 349, 700, 1049.5].map(tap), [false, true, false, true])

  const speech = createSpeech()

  // A frame is never taken to last longer than a tenth of a second, so the five seconds
  // pass in frames: 49 of them leave the line up, two more take it down.
  speech.say('Move along, traveller.')

  for (let frame = 0; frame < 49; frame++) {
    speech.tick(0.1)
  }

  assert.equal(speech.speech(), '“Move along, traveller.”')
  speech.say('')
  speech.tick(0.1)
  speech.tick(0.1)
  assert.equal(speech.speech(), '')

  const nobody = () => undefined
  const miller = () => ({ x: 2, y: 1, trade: 'miller' })
  const out = { inside: false, flying: false, doorway: false, traveller: undefined }

  assert.deepEqual(spokenTo({ ...out, bystander: miller }), { who: 11, trade: 'miller' })
  assert.deepEqual(
    spokenTo({ ...out, traveller: { x: 1, y: 1 }, bystander: miller }),
    { who: 8, trade: 'traveller' },
  )
  assert.equal(spokenTo({ ...out, doorway: true, bystander: miller }), null)
  assert.equal(spokenTo({ ...out, inside: true, bystander: miller }), null)
  assert.equal(spokenTo({ ...out, bystander: nobody }), null)
})

test('the keyboard asks each part of the game for what its key does, by the clock it is given', () => {
  const asked = /** @type {string[]} */ ([])
  let press = (/** @type {string} */ code) => void code
  let now = 1000
  const air = /** @type {any} */ (sky(12, 1))
  const keys = bindKeys(/** @type {any} */ ({
    input: {
      onKey: (/** @type {typeof press} */ handler) => {
        press = handler
      },
    },
    rig: {
      setViewWidth: (/** @type {number} */ width) => asked.push(`view ${width}`),
      toggleFirstPerson: () => asked.push('first person'),
      firstPerson: () => true,
    },
    avatar: {
      takeOff: () => asked.push('take off'),
      land: () => asked.push('land'),
      mesh: { visible: true },
      state: { flying: false, x: 5, y: 6 },
    },
    atmosphere: {
      air,
      weather: { next: () => asked.push('next weather') },
      daylight: { skip: (/** @type {number} */ hours) => asked.push(`skip ${hours}`) },
    },
    sound: { toggleMute: () => asked.push('mute') },
    places: { current: () => null, doorway: () => undefined, use: () => 'from the place' },
    life: { travellerNear: () => undefined },
    bystanders: () => undefined,
    now: () => now,
  }))

  for (const code of ['Digit1', 'Digit2', 'Digit3', 'KeyT', 'KeyG', 'KeyM', 'KeyF', 'ControlRight']) {
    press(code)
  }

  press('Space')
  now += 400
  press('Space')
  now += 300
  press('Space')
  press('KeyQ')
  assert.deepEqual(asked, [
    'view 4', 'view 11', 'view 64', 'next weather', 'skip 2', 'mute', 'first person', 'land',
    'take off',
  ])

  press('KeyE')
  assert.equal(keys.speech(), '“from the place”')

  // Five seconds and a frame, a tenth of a second at a time.
  for (let frame = 0; frame < 51; frame++) {
    keys.tick(0.1)
  }

  assert.equal(keys.speech(), '')
})
