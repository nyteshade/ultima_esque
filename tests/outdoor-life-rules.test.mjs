// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import * as THREE from 'three'
import { createBreathPuffs, PUFF_COUNT, PUFF_LIFE, puffRadius } from '../renderer/breath-puffs.js'
import {
  batsOut, breathEffort, breathShows, createFishRises, createRainRings, dustDryness, fishCanRise,
  insectsCalm, rabbitsOut, runnerSpeed,
} from '../renderer/outdoor-life-rule.js'
import { CAMPERS, COMPANY, createRoadWalkers } from '../renderer/people/road-walkers.js'
import { createShipCourses, FLEET } from '../renderer/people/ship-courses.js'
import { createSea } from '../renderer/sea.js'
import { createBatColony } from '../renderer/wildlife/bat-colony.js'
import { createBirdFlock, FLOCK } from '../renderer/wildlife/bird-flock.js'
import { createFishSchool } from '../renderer/wildlife/fish-school.js'
import { stepAnimal } from '../renderer/wildlife/herd-animal.js'
import {
  createHerdRange, GRAZERS, HERD_RANGE, settleHerd,
} from '../renderer/wildlife/herd-range.js'
import { createInsectSwarm, insectsWanted, SWARM } from '../renderer/wildlife/insect-swarm.js'
import {
  createRabbitWarren, RABBIT_HOME, rabbitLand, WARREN, WHITE_COUNTRY,
} from '../renderer/wildlife/rabbit-warren.js'
import { mulberry32 } from '../shared/rng.mjs'
import { createWorldSampler } from '../shared/world-sampler.mjs'
import { serveRootImports } from '../tools/fixtures/browser-root.mjs'
import { fakeDocument } from '../tools/fixtures/fake-canvas.mjs'
import { createRulesWorld } from '../tools/fixtures/rules-world.mjs'
import { createWalkWorld } from '../tools/fixtures/walk-world.mjs'

// The modules that draw import `/shared/…` and `three` as the browser does; this lets Node
// resolve that, and must come before they are loaded. Some of what they import paints a
// canvas as it loads, which Node has none of, so a stand-in is there while they load.
serveRootImports()

const page = fakeDocument()
const { createBreath } = await import('../renderer/breath.js')
const { createCollision } = await import('../renderer/collision.js')
const { createOutdoorLife } = await import('../renderer/outdoor-life.js')
const { createBirds } = await import('../renderer/wildlife/birds.js')

page.remove()

/** Length of a frame at 60 frames a second, in seconds. */
const FRAME = 1 / 60

/** The made-up world of the fixtures, and lookups over it. */
const WORLD = createRulesWorld()
const SAMPLER = createWorldSampler(WORLD)
const TILE = WORLD.manifest.tileSizeMeters

/** How far the made-up world runs before it repeats, east and south, in meters. */
const MAP = { width: WORLD.manifest.widthTiles * TILE, depth: WORLD.manifest.heightTiles * TILE }

/** The made-up world given another side, in tiles, and another height of sea, in tiles. */
const worldOf = (/** @type {number} */ side, seaLevel = 0) =>
  ({ ...WORLD.manifest, widthTiles: side, heightTiles: side, seaLevel })

/** True where the made-up world's own grid says nothing can stand, at a point in tiles. */
const blocked = (/** @type {number} */ x, /** @type {number} */ y) =>
  SAMPLER.blockedAt(x, y) >= 0.5

test('breath shows only in the cold, a puff at a time, and each puff thins away', () => {
  const puffs = createBreathPuffs({ width: 5120, depth: 5120 })
  const out = () => puffs(FRAME, 5, 1.6, 7, 0.3, true, 1).filter((puff) => puff.radius > 0)

  // Four seconds in warm air, a frame at a time: a frame is never taken to last longer
  // than the longest step.
  for (let seconds = 0; seconds < 4; seconds += FRAME) {
    assert.equal(
      puffs(FRAME, 5, 1.6, 7, 0.3, false, 1).filter((puff) => puff.radius > 0).length,
      0,
      'breath shows in warm air',
    )
  }

  assert.equal(out().length, 1, 'the first cold frame after a long breath shows no puff')

  const [puff] = out()

  // In front of the face, the way the body is turned, and a little below the mouth.
  assert.ok(puff.x > 5 && puff.z > 7 && puff.y < 1.6)
  assert.equal(puffRadius(1), 0, 'a puff at the end of its life still shows')

  for (let seconds = 0; seconds < PUFF_LIFE + 1; seconds += FRAME) {
    puffs(FRAME, 5, 1.6, 7, 0.3, false, 0)
  }

  assert.equal(puffs(0, 5, 1.6, 7, 0.3, false, 0).filter((shown) => shown.radius > 0).length, 0)
  assert.equal(puffs(0, 0, 0, 0, 0, false, 0).length, PUFF_COUNT)
})

test('bats are out only in the dark and keep the place they were last seen in', () => {
  const colony = createBatColony(MAP)

  assert.ok(colony(FRAME, 0, 2, 0, 0.2).every((bat) => !bat.visible), 'bats out on the line')

  const seen = colony(FRAME, 0, 2, 0, 1).map((bat) => ({ ...bat }))

  assert.ok(seen.every((bat) => bat.visible && bat.y > 2 && Math.hypot(bat.x, bat.z) < 20))
  assert.deepEqual(
    colony(FRAME, 500, 2, 500, 0).map((bat) => [bat.x, bat.z]),
    seen.map((bat) => [bat.x, bat.z]),
    'a bat that is not out moved',
  )
})

test('as much of the flock flies as is out, and by the sea it turns to gulls', () => {
  const flock = createBirdFlock(MAP)

  assert.equal(flock(FRAME, 0, 5, 0, 0.5).birds.filter((bird) => bird.visible).length, FLOCK / 2)
  assert.equal(flock(FRAME, 0, 5, 0, 0.02).visible, false)

  const inland = flock(FRAME, 0, 5, 0, 1, 0).shore
  const high = Math.min(...flock(FRAME, 0, 300, 0, 1).birds.map((bird) => bird.y))

  assert.equal(inland, 0)
  assert.ok(high > 300, 'the flock flies below a camera on a mountain')

  for (let frame = 0; frame < 600; frame++) {
    flock(FRAME, 0, 5, 0, 1, 1)
  }

  assert.ok(flock(FRAME, 0, 5, 0, 1, 1).shore > 0.9, 'the flock is not gulls after ten seconds')
})

test('fish swim only over water deep enough and stay where they were out of it', () => {
  const school = createFishSchool(MAP)
  const deep = school.update(FRAME, 0, 0, true, () => -6)

  // Off the bed, and under the surface.
  assert.ok(deep.visible && deep.fish.every((fish) => fish.visible && fish.y >= -5.5 && fish.y < 0))
  assert.ok(school.update(FRAME, 0, 0, true, () => -1.2).fish.every((fish) => !fish.visible))

  const before = school.update(FRAME, 0, 0, true, () => -6).fish.map((fish) => fish.x)
  const above = school.update(1, 900, 900, false, () => -6)

  assert.equal(above.visible, false)
  assert.deepEqual(above.fish.map((fish) => fish.x), before)
})

test('insects fly over growth: fireflies by night, butterflies by day, none in a gale', () => {
  assert.equal(insectsWanted('snow', 1, 1), 0)
  assert.equal(insectsWanted('grass', 0, 1), 1)
  assert.equal(insectsWanted('grass', 0.3, 1), 0)
  assert.equal(insectsWanted('grass', 1, 1), 0.6)
  assert.equal(insectsWanted('grass', 1, 0), 0)

  const swarm = createInsectSwarm(MAP)
  let shown = swarm(FRAME, 3, 4, 'grass', 0, 1, () => 2)

  // The swarm gathers over some seconds, and a frame is never taken to last longer than
  // the longest step: half a minute of frames brings every one of them out.
  for (let frame = 0; frame < 1800; frame++) {
    shown = swarm(FRAME, 3, 4, 'grass', 0, 1, () => 2)
  }

  assert.ok(shown.night && shown.visible)
  assert.equal(shown.insects.filter((insect) => insect.width > 0).length, SWARM)
  assert.ok(shown.insects.every((insect) =>
    Math.abs(insect.x - 3) < 18 && Math.abs(insect.z - 4) < 18 && insect.y > 2))

})

test('what is abroad follows the light and the weather', () => {
  assert.equal(rabbitsOut(1, 1, false), 0)
  assert.equal(rabbitsOut(1, 1, true), 1, 'falling snow keeps rabbits in')
  assert.equal(rabbitsOut(0, 0, false), 0)
  assert.equal(batsOut(0, 0, 'grass', false, false), 1)
  assert.ok(batsOut(1, 0, 'grass', false, false) < 0)
  assert.equal(batsOut(0, 0, 'snow', false, false), 0)
  assert.equal(batsOut(0, 0, 'grass', true, false), 0)
  assert.equal(insectsCalm(1, 0), 0)
  assert.equal(breathShows(true, false, false), true)
  assert.equal(breathShows(true, true, false), false)
  assert.equal(breathEffort(30), 1)
  assert.equal(runnerSpeed(0.4, 10, true, false), 0)
  assert.equal(dustDryness(0, true), 0)
  assert.equal(fishCanRise(-0.5, -0.5, 0), false, 'a fish rises in water too shallow')
  assert.equal(fishCanRise(-1, 0.1, 0), false, 'a fish rises through ice')
})

test('fish rise now and then, sooner in the dark and never in a full gale at noon', () => {
  const rises = (/** @type {number} */ day, /** @type {number} */ wind) => {
    const fish = createFishRises(mulberry32(5))
    let risen = 0

    for (let frame = 0; frame < 3600; frame++) {
      const rise = fish(FRAME, 100, 200, day, wind)

      risen += rise ? 1 : 0
      assert.ok(!rise || (Math.abs(rise.x - 100) <= 16 && Math.abs(rise.z - 200) <= 16))
    }

    return risen
  }

  assert.ok(rises(0, 0) > rises(1, 0) && rises(1, 0) > rises(1, 1))
  assert.equal(rises(1.4, 0), 0)
})

test('rain rings fall only on water, a drop for each sixtieth of a second, none when it snows', () => {
  const rain = createRainRings(mulberry32(6))
  // A second of the hardest rain, a frame at a time: a frame is never taken to last
  // longer than the longest step.
  const second = (/** @type {boolean} */ freezing, /** @type {number} */ ground) =>
    Array.from({ length: 60 }, () => rain(FRAME, 0, 0, 1, freezing, () => ground, 0)).flat()
  const wet = second(false, -1)

  assert.ok(wet.length >= 59 && wet.length <= 60, `${wet.length} drops in a second`)
  assert.ok(wet.every((ring) =>
    Math.abs(ring.x) <= 15 && Math.abs(ring.z) <= 15 && ring.size >= 0.5 && ring.size < 1.2))
  assert.equal(second(false, 1).length, 0, 'rain rings on dry land')
  assert.equal(second(true, -1).length, 0, 'snow leaves rings')
})

test('rabbits are found on their own ground, off the sea, white in the snows, and bolt', () => {
  const land = rabbitLand(WORLD.manifest, SAMPLER, blocked)
  const warren = createRabbitWarren(WORLD.manifest, SAMPLER, blocked, mulberry32(7))
  const id = (/** @type {number} */ x, /** @type {number} */ z) =>
    WORLD.manifest.terrains[/** @type {number} */ (SAMPLER.terrainAt(x / TILE, z / TILE))].id
  let rabbits = warren(FRAME, 120, 120, 1)

  for (let frame = 0; frame < 400; frame++) {
    rabbits = warren(FRAME, 120, 120, 1)
  }

  const placed = rabbits.filter((rabbit) => rabbit.placed)

  assert.equal(rabbits.length, WARREN)
  assert.ok(placed.length >= 3, `only ${placed.length} rabbits found ground in 400 frames`)

  for (const rabbit of placed) {
    assert.ok(land.homely(rabbit.x, rabbit.z))
    assert.ok(RABBIT_HOME.includes(id(rabbit.x, rabbit.z)))
    assert.ok(!blocked(rabbit.x / TILE, rabbit.z / TILE))
  }

  // Up in the snows every hare found is white.
  const north = createRabbitWarren(WORLD.manifest, SAMPLER, blocked, mulberry32(8))
  let hares = north(FRAME, 120, 0, 1)

  for (let frame = 0; frame < 600; frame++) {
    hares = north(FRAME, 120, 0, 1)
  }

  const snowy = hares.filter((hare) => hare.placed && WHITE_COUNTRY.includes(id(hare.x, hare.z)))

  assert.ok(hares.some((hare) => hare.white), 'no hare of the snows was found white')
  assert.ok(snowy.every((hare) => hare.white))

  // Walk up to one: it takes fright, and by day in the rain none shows.
  const [near] = placed
  const frightened = warren(FRAME, near.x + 3, near.z, 1).find((rabbit) => rabbit === near)

  assert.ok(frightened && frightened.fear > 1.5)
  assert.ok(warren(FRAME, 120, 120, 0.3).every((rabbit) => !rabbit.visible))
})

test('the same herd lives in a square a whole map away, and animals bolt and bed down', () => {
  const wide = worldOf(480)
  const squares = 480 / HERD_RANGE
  const homes = []

  for (let sy = 0; sy < squares; sy++) {
    for (let sx = 0; sx < squares; sx++) {
      const herd = settleHerd(wide, SAMPLER, sx, sy)

      if (herd) {
        homes.push({ sx, sy, herd })
      }
    }
  }

  assert.ok(homes.length > 10, `only ${homes.length} herds on the wide map`)

  for (const { sx, sy, herd } of homes) {
    const again = /** @type {import('../renderer/wildlife/herd-range.js').Herd} */ (
      settleHerd(wide, SAMPLER, sx - squares, sy + 2 * squares))

    assert.ok(Object.hasOwn(GRAZERS, herd.ground))
    assert.ok(herd.animals.length >= 4 && herd.animals.length <= 9)
    assert.equal(again.ground, herd.ground)
    assert.deepEqual(again.animals.map((animal) => animal.size), herd.animals.map((animal) =>
      animal.size))
  }

  const [animal] = homes[0].herd.animals
  const still = () => 0.5

  stepAnimal(animal, FRAME, animal.x + 4, animal.z, 1, SAMPLER, wide, still)
  assert.ok(animal.alarm > 2.4, 'an animal with the avatar four meters off is not alarmed')
  assert.ok(animal.goalX < animal.x - 15, 'it does not make away from the avatar')

  // Night, the avatar gone: the alarm passes and the animal lies down.
  for (let frame = 0; frame < 600; frame++) {
    stepAnimal(animal, FRAME, animal.x + 500, animal.z, 0, SAMPLER, wide, still)
  }

  assert.equal(animal.down, 1)
  assert.equal(animal.walking, false)
})

test('the herds are looked for from any place, however far, and none from no place', () => {
  // The squares round the avatar used to be counted by their own numbers: from a place
  // so far out that a square's number plus one is the same number, the count never ended.
  const range = createHerdRange(worldOf(480), SAMPLER, mulberry32(9))

  assert.equal(range(FRAME, 1e300, -1e300, 1).size, 1)
  assert.equal(range(FRAME, 40, 40, 1).size, 9, 'the squares round the avatar are not nine')
  assert.equal(range(FRAME, 40 + HERD_RANGE, 40, 1).size, 12, 'a square two off is dropped')
  assert.equal(range(FRAME, 40 + 10 * HERD_RANGE, 40, 1).size, 9, 'squares far behind are kept')

  for (const place of [[NaN, 3], [3, Infinity], [-Infinity, 0]]) {
    assert.throws(() => createHerdRange(worldOf(480), SAMPLER)(FRAME, place[0], place[1], 1),
      RangeError)
  }
})

test('ships appear only with sea room, sail on, and none appears on a sea too shallow', () => {
  const dry = createShipCourses(worldOf(24), SAMPLER)
  const flooded = worldOf(24, 0.9)
  const courses = createShipCourses(flooded, SAMPLER)
  const sea = createSea(flooded)
  let wakes = 0
  let out = courses(0.1, 3, 4, 1, sea)

  // A hundred seconds, at the longest step a frame is taken to last.
  for (let frame = 0; frame < 1000; frame++) {
    assert.equal(dry(0.1, 3, 4, 1, sea).ships.length, 0)
    out = courses(0.1, 3, 4, 1, sea)
    wakes += out.wakes.length
  }

  assert.equal(out.ships.length, FLEET)
  assert.ok(wakes > 20, `only ${wakes} rings of wake in a hundred seconds`)

  for (const ship of out.ships) {
    assert.ok(SAMPLER.heightAt(ship.x, ship.y) < 0.9, 'a ship is aground')
    assert.ok(Math.abs(ship.py - 9) < 1, 'a ship does not float in the surface of the sea')
  }
})

test('travellers fill the roads by day, and by night only a few camp, sleep and are let be', () => {
  const paved = {
    ...WORLD.manifest,
    terrains: WORLD.manifest.terrains.map((/** @type {{ id: string }} */ terrain) =>
      ({ id: terrain.id === 'grass' ? 'road' : terrain.id })),
  }
  const walkers = createRoadWalkers(paved, SAMPLER, (x, y) => SAMPLER.heightAt(x, y))
  const onRoad = (/** @type {{ x: number, y: number }} */ walker) =>
    paved.terrains[/** @type {number} */ (SAMPLER.terrainAt(walker.x, walker.y))].id === 'road'
  let out = walkers.update(0.1, 3.5, 4.5, 1, 0, 0)

  // Eighty seconds, at the longest step a frame is taken to last.
  for (let frame = 0; frame < 800; frame++) {
    out = walkers.update(0.1, 3.5, 4.5, 1, 0, 0)
  }

  assert.equal(out.length, COMPANY)
  assert.ok(out.every(onRoad), 'a traveller is off the road')

  // Night falls: the few with fires stay, sit, and in the small hours sleep.
  out = walkers.update(FRAME, 3.5, 4.5, 0, 0, 0)
  assert.equal(out.length, CAMPERS)
  assert.ok(out.every((walker) => walker.fire?.burning && walker.seated && !walker.asleep))

  const [camper] = out

  assert.deepEqual(walkers.near(camper.x, camper.y), { x: camper.x, y: camper.y })
  assert.equal(walkers.fireside(camper.x, camper.y), 1)

  out = walkers.update(FRAME, 3.5, 4.5, 0, 1, 0)
  assert.ok(out.every((walker) => walker.asleep))
  assert.equal(walkers.near(camper.x, camper.y), undefined, 'a sleeper is woken to talk')
})

test('the modules that draw put what the rules say into the scene', () => {
  // The made-up world the walks are scripted over: it has the props, the landmarks and
  // the bridges the collision reads, which the rules' own made-up world has none of.
  const world = createWalkWorld()
  const sampler = createWorldSampler(world)
  const scene = new THREE.Scene()
  const sea = createSea(world.manifest)
  const collision = createCollision(world, sampler, sea)
  const life = createOutdoorLife(world, sampler, scene, collision, sea)
  const camera = new THREE.PerspectiveCamera()
  const before = scene.children.length
  const moment = (/** @type {number} */ day, /** @type {boolean} */ freezing) =>
    /** @type {any} */ ({
      dt: 0.5, camera, target: new THREE.Vector3(35, 12, 45), terrain: 'grass',
      underwater: false, freezing,
      avatar: {
        x: 3.5, y: 4.5, altitude: 1, heading: 0.4, speed: 2, flying: false, swimming: false,
        submerged: false,
      },
      air: { conditions: { fall: 0.5, wind: 0.5 }, light: { day } },
    })

  camera.position.set(35, 20, 60)

  for (let frame = 0; frame < 30; frame++) {
    life.update(moment(1, false))
  }

  // By day travellers come onto the roads: each a figure, and some a mule beside.
  assert.ok(scene.children.length > before, 'nothing was added to the scene in fifteen seconds')
  assert.equal(life.travellerNear(3.5, 4.5), undefined)
  assert.equal(life.fireside(3.5, 4.5), 0)

  for (let frame = 0; frame < 10; frame++) {
    life.update(moment(0, true))
  }

  const breath = createBreath(scene, { width: 240, depth: 240 })
  const birds = createBirds(MAP)

  breath(4, 1, 2, 3, 0, true, 1)
  birds.update(FRAME, camera, 0.5, 1)
  assert.equal(birds.group.children.filter((bird) => bird.visible).length, FLOCK / 2)
  assert.ok(birds.group.children.every((bird) => bird.position.y >= camera.position.y))
})
