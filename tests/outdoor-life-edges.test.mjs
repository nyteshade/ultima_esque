// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { sailsTurned } from '../renderer/chunk-fixture-sites.js'
import { HIGHEST_SEA, isDryGround } from '../renderer/dry-ground.js'
import { frameLength } from '../renderer/frame-step.js'
import { createFishRises, createRainRings } from '../renderer/outdoor-life-rule.js'
import { fireFed, fireFlare, fireLight } from '../renderer/people/campfire-burn.js'
import { CAMPERS, createRoadWalkers } from '../renderer/people/road-walkers.js'
import { createShipCourses, FLEET } from '../renderer/people/ship-courses.js'
import { RING_COUNT } from '../renderer/ripple-rings.js'
import { createSea } from '../renderer/sea.js'
import { TIDE_REACH } from '../renderer/tide-height.js'
import { SWELL_MOST } from '../renderer/water-surface.js'
import { createBatColony } from '../renderer/wildlife/bat-colony.js'
import { createBirdFlock } from '../renderer/wildlife/bird-flock.js'
import { createFishSchool } from '../renderer/wildlife/fish-school.js'
import {
  GRAZER_LEGS, grazerLeg, grazerNeck, LEG_BEATS, legSwing, WALK_SWING,
} from '../renderer/wildlife/grazer-gait.js'
import { stepAnimal } from '../renderer/wildlife/herd-animal.js'
import {
  createHerdRange, HERD_RANGE, herdSquares, settleHerd,
} from '../renderer/wildlife/herd-range.js'
import { createInsectSwarm, SWARM_RANGE } from '../renderer/wildlife/insect-swarm.js'
import { createRabbitWarren, newRabbit, stepRabbit } from '../renderer/wildlife/rabbit-warren.js'
import { mulberry32 } from '../shared/rng.mjs'
import { createWorldSampler } from '../shared/world-sampler.mjs'
import { wrapCoord } from '../shared/wrap.mjs'
import { createRulesWorld } from '../tools/fixtures/rules-world.mjs'

/** Length of a frame at 60 frames a second, in seconds. */
const FRAME = 1 / 60

/** Frame lengths that are no length: not a number, endless, and a clock run backwards. */
const NO_FRAMES = [NaN, Infinity, -Infinity, -0.5]

/** The made-up world of the fixtures, and lookups over it. */
const WORLD = createRulesWorld()
const SAMPLER = createWorldSampler(WORLD)
const TILE = WORLD.manifest.tileSizeMeters
const SIDE = WORLD.manifest.widthTiles

/** How far the made-up world runs before it repeats, east and south, in meters. */
const MAP = { width: SIDE * TILE, depth: SIDE * TILE }

/** Legs of a grazer, as `grazer.js` hinges them. */
const [FRONT_LEFT, FRONT_RIGHT, HIND_LEFT, HIND_RIGHT] = [0, 1, 2, 3]

/**
 * The made-up world stretched over a map of another side, in tiles, with the sea at
 * another height: lookups that are the same a whole map east or south, as a world's are.
 *
 * @param {number} side - Side of the map, in tiles.
 * @param {number} [seaLevel] - Height of mean sea level, in tiles.
 * @returns {{ manifest: any, sampler: any }} The manifest and lookups over it.
 */
function stretched(side, seaLevel = 0) {
  const at = (/** @type {number} */ tiles) => wrapCoord(tiles, side) * SIDE / side

  return {
    manifest: { ...WORLD.manifest, widthTiles: side, heightTiles: side, seaLevel },
    sampler: {
      terrainAt: (/** @type {number} */ x, /** @type {number} */ y) =>
        SAMPLER.terrainAt(at(x), at(y)),
      heightAt: (/** @type {number} */ x, /** @type {number} */ y) =>
        SAMPLER.heightAt(at(x), at(y)),
      blockedAt: (/** @type {number} */ x, /** @type {number} */ y) =>
        SAMPLER.blockedAt(at(x), at(y)),
    },
  }
}

/** A copy of what a rule answered, so that a later frame cannot change it. */
const copyOf = (/** @type {unknown} */ answer) =>
  structuredClone(answer instanceof Map ? [...answer] : answer)

/**
 * Runs a rule twice from the same start, once with a frame of no length where the other
 * has a frame that is not one, and requires the two to stay alike: nothing sticks.
 *
 * @param {string} name - What the rule is, for the message.
 * @param {() => (length: number) => unknown} make - Makes the rule afresh, ready to be
 *   called with a frame's length.
 */
function holdsThroughABadFrame(name, make) {
  for (const bad of NO_FRAMES) {
    const [sound, shaken] = [make(), make()]

    for (let frame = 0; frame < 90; frame++) {
      assert.deepEqual(copyOf(shaken(FRAME)), copyOf(sound(FRAME)))
    }

    assert.deepEqual(copyOf(shaken(bad)), copyOf(sound(0)), `${name}: a frame of ${bad} s`)

    for (let frame = 0; frame < 90; frame++) {
      assert.deepEqual(copyOf(shaken(FRAME)), copyOf(sound(FRAME)), `${name}: after ${bad} s`)
    }
  }
}

test('nothing abroad sticks at a frame whose length is not a number', () => {
  const paved = {
    ...WORLD.manifest,
    terrains: WORLD.manifest.terrains.map((/** @type {{ id: string }} */ terrain) =>
      ({ id: terrain.id === 'grass' ? 'road' : terrain.id })),
  }
  const flooded = { ...WORLD.manifest, seaLevel: 0.9 }
  const sea = createSea(flooded)
  const wide = stretched(480)

  holdsThroughABadFrame('herds', () => {
    const range = createHerdRange(wide.manifest, wide.sampler, mulberry32(11))

    return (length) => range(length, 232, 232, 1)
  })
  holdsThroughABadFrame('rabbits', () => {
    const warren = createRabbitWarren(WORLD.manifest, SAMPLER, () => false, mulberry32(12))

    return (length) => warren(length, 120, 120, 1)
  })
  holdsThroughABadFrame('bats', () => {
    const colony = createBatColony(MAP)

    return (length) => colony(length, 3, 2, 4, 1)
  })
  holdsThroughABadFrame('birds', () => {
    const flock = createBirdFlock(MAP)

    return (length) => flock(length, 3, 5, 4, 1, 1)
  })
  holdsThroughABadFrame('fish', () => {
    const school = createFishSchool(MAP)

    return (length) => school.update(length, 3, 4, true, () => -6)
  })
  holdsThroughABadFrame('insects', () => {
    const swarm = createInsectSwarm(MAP)

    return (length) => swarm(length, 3, 4, 'grass', 0, 1, () => 2)
  })
  holdsThroughABadFrame('ships', () => {
    const courses = createShipCourses(flooded, SAMPLER)

    return (length) => courses(length, 3, 4, 1, sea)
  })
  holdsThroughABadFrame('travellers', () => {
    const walkers = createRoadWalkers(paved, SAMPLER, (x, y) => SAMPLER.heightAt(x, y))

    return (length) => walkers.update(length, 3.5, 4.5, 1, 0, 0)
  })
  holdsThroughABadFrame('rising fish', () => {
    const rises = createFishRises(mulberry32(13))

    return (length) => rises(length, 100, 200, 0.2, 0)
  })
  holdsThroughABadFrame('rain rings', () => {
    const rain = createRainRings(mulberry32(14))

    return (length) => rain(length, 0, 0, 1, false, () => -1, 0)
  })

  for (const bad of NO_FRAMES) {
    assert.equal(grazerNeck(0.3, false, 0, bad), 0.3, `a neck in a frame of ${bad} s`)
    assert.equal(sailsTurned(2, bad, 1), 2, `sails in a frame of ${bad} s`)
  }

  // A long frame is the longest step, not all it claims to be.
  assert.equal(grazerNeck(0.3, true, 0, 30), grazerNeck(0.3, true, 0, frameLength(30)))
  assert.equal(sailsTurned(2, 30, 1), sailsTurned(2, frameLength(30), 1))
})

test('a grazer walks in four beats: left hind, left fore, right hind, right fore', () => {
  const order = [HIND_LEFT, FRONT_LEFT, HIND_RIGHT, FRONT_RIGHT]
  const beats = order.map((leg) => LEG_BEATS[leg])

  assert.equal(LEG_BEATS.length, GRAZER_LEGS)
  assert.deepEqual(beats, [...beats].sort((a, b) => a - b), 'the feet fall out of order')
  assert.ok(beats.every((beat) => beat >= 0 && beat < 1))

  // Four beats: no foot falls with another. The two of a side come further apart than
  // a hind foot and the fore foot opposite, and a side's two are half a stride from the
  // other side's.
  const gaps = beats.map((beat, index) => (beats[(index + 1) % 4] - beat + 1) % 1)
  const [hindToFore, foreToOppositeHind] = gaps

  assert.ok(gaps.every((gap) => gap > 0.1), `feet fall together: gaps ${gaps}`)
  assert.ok(foreToOppositeHind < hindToFore && hindToFore < 0.5, `gaps ${gaps}`)
  assert.ok(Math.abs(beats[2] - beats[0] - 0.5) < 1e-12)
  assert.ok(Math.abs(beats[3] - beats[1] - 0.5) < 1e-12)

  // Every leg makes the same swing, later by its beat, and is furthest forward on it.
  for (let step = 0; step < 400; step++) {
    const stride = step * 0.173
    const legs = Array.from({ length: GRAZER_LEGS }, (_, leg) =>
      legSwing(stride, leg, WALK_SWING))

    for (let leg = 0; leg < GRAZER_LEGS; leg++) {
      const first = legSwing(stride - LEG_BEATS[leg] * Math.PI * 2, HIND_LEFT, WALK_SWING)

      assert.ok(Math.abs(legs[leg] - first) < 1e-9, `leg ${leg} at stride ${stride}`)
      assert.equal(grazerLeg(leg, true, stride, 0), legs[leg])

      for (let other = leg + 1; other < GRAZER_LEGS; other++) {
        // Two legs cross now and then, as scissors do; none goes with another throughout.
        assert.ok(
          Math.abs(legs[leg] - legs[other]) > 1e-9
          || Math.abs(Math.cos(stride - LEG_BEATS[leg] * Math.PI * 2)
            + Math.cos(stride - LEG_BEATS[other] * Math.PI * 2)) < 1e-6,
          `legs ${leg} and ${other} swing together at stride ${stride}`,
        )
      }
    }
  }

  for (let leg = 0; leg < GRAZER_LEGS; leg++) {
    const forward = legSwing((0.25 + LEG_BEATS[leg]) * Math.PI * 2, leg, WALK_SWING)

    assert.ok(Math.abs(forward - WALK_SWING) < 1e-12, `leg ${leg} is not forward on its beat`)
  }

  assert.ok(Number.isNaN(legSwing(1, 4, WALK_SWING)), 'a fifth leg swings')
})

test('a ship pitches and a fire flares by its own number, whoever else comes and goes', () => {
  const flooded = stretched(480, 0.9)
  const sea = createSea(flooded.manifest)
  const fleets = [0, 1].map(() => createShipCourses(flooded.manifest, flooded.sampler))
  let [stayed, moved] = fleets.map((fleet) => fleet(0.1, 240, 240, 1, sea))

  for (let frame = 0; frame < 200; frame++) {
    [stayed, moved] = fleets.map((fleet) => fleet(0.1, 240, 240, 1, sea))
  }

  assert.equal(stayed.ships.length, FLEET)

  // One fleet's avatar goes off east until the oldest ship is left behind; the ships
  // that sail on are then earlier in the list than they were.
  const [oldest] = stayed.ships
  let leftBehind = 0

  for (let east = 0; east < 200 && leftBehind === 0; east += 5) {
    stayed = fleets[0](0.1, 240, 240, 1, sea)
    moved = fleets[1](0.1, 240 + east, 240, 1, sea)
    leftBehind = moved.ships.some((ship) => ship.id === oldest.id) ? 0 : 1
  }

  const kept = moved.ships.filter((ship) => stayed.ships.some((other) => other.id === ship.id))

  assert.ok(leftBehind === 1 && kept.length > 0, 'no ship left behind while another sails on')

  for (const ship of kept) {
    const twin = /** @type {any} */ (stayed.ships.find((other) => other.id === ship.id))

    assert.notEqual(moved.ships.indexOf(ship), stayed.ships.indexOf(twin))
    assert.equal(ship.pitch, twin.pitch, `ship ${ship.id} pitches by its place in the list`)
    assert.equal(ship.roll, twin.roll, `ship ${ship.id} rolls by its place in the list`)
  }

  // Travellers: at nightfall those without a fire go in, and the campers move up the list.
  const paved = {
    ...WORLD.manifest,
    terrains: WORLD.manifest.terrains.map((/** @type {{ id: string }} */ terrain) =>
      ({ id: terrain.id === 'grass' ? 'road' : terrain.id })),
  }
  const walkers = createRoadWalkers(paved, SAMPLER, (x, y) => SAMPLER.heightAt(x, y))
  let seconds = 0
  const frame = (/** @type {number} */ day) => {
    seconds += frameLength(0.1)

    return walkers.update(0.1, 3.5, 4.5, day, 0.4, 0.2)
  }

  for (let count = 0; count < 800; count++) {
    frame(1)
  }

  for (let count = 0; count < 5; count++) {
    const camped = frame(0)

    assert.equal(camped.length, CAMPERS)
    assert.ok(camped.some((walker, index) => walker.id !== index))

    for (const walker of camped) {
      assert.equal(
        walker.fire?.light,
        fireLight(fireFlare(seconds, walker.id), fireFed(0.4, 0.2)),
        `the fire of traveller ${walker.id} flares by its place in the list`,
      )
    }
  }
})

test('dry ground is ground above all the sea is ever drawn at, from the sea\'s own level', () => {
  assert.equal(HIGHEST_SEA, TIDE_REACH + SWELL_MOST)
  assert.ok(isDryGround(HIGHEST_SEA / TILE + 0.001, 0, TILE))
  assert.ok(!isDryGround(HIGHEST_SEA / TILE - 0.001, 0, TILE))
  assert.ok(!isDryGround(0.5, 0.5, TILE) && isDryGround(0.5, 0.4, TILE))
  assert.ok(!isDryGround(NaN, 0, TILE))

  // Flat ground a tenth of a tile up: dry over a low sea, drowned under a high one. An
  // animal walks over the one and balks at the other.
  const flat = { heightAt: () => 0.1, blockedAt: () => 0, terrainAt: () => 0 }
  const walked = (/** @type {number} */ seaLevel) => {
    const animal = {
      size: 1, x: 50, z: 50, goalX: 80, goalZ: 50, rest: 0, stride: 0, homeX: 50, homeZ: 50,
      alarm: 0, down: 0, heading: 0, neck: 0, walking: false, y: 0,
    }

    stepAnimal(animal, FRAME, 900, 900, 1, /** @type {any} */ (flat),
      { tileSizeMeters: TILE, seaLevel }, () => 0.5)

    return animal.x - 50
  }

  assert.ok(walked(0) > 0, 'an animal does not walk over dry ground')
  assert.equal(walked(0.5), 0, 'an animal walks over ground the sea covers')
  assert.ok(walked(-3) > 0)
})

test('a rabbit runs each dash the way it set off, and sets off again if still chased', () => {
  const land = {
    width: 5120, depth: 5120, homely: () => true, white: () => false, height: () => 0,
  }
  const random = mulberry32(21)
  const rabbit = { ...newRabbit(0), placed: true, x: 100, z: 100 }
  /** @type {number[]} */
  const turns = []
  let dashes = 0

  // The avatar keeps three meters behind the rabbit, whichever way it runs, for 4 s.
  for (let frame = 0; frame < 240; frame++) {
    const fearBefore = rabbit.fear

    const behind = [rabbit.x - 3 * Math.sin(rabbit.turn), rabbit.z - 3 * Math.cos(rabbit.turn)]

    stepRabbit(rabbit, FRAME, behind[0], behind[1], 1, land, random)

    if (rabbit.fear > fearBefore) {
      dashes++
      turns.push(rabbit.turn)
    }
    else {
      assert.equal(rabbit.turn, turns.at(-1), `the way changed in mid dash, frame ${frame}`)
    }
  }

  assert.ok(dashes >= 2 && dashes <= 4, `${dashes} dashes in four seconds of chase`)
  assert.ok(new Set(turns).size === dashes, 'a new dash took no way of its own')
})

test('herds are the same a whole map east and south, on a map of any size', () => {
  // Meridian's side, one the squares fit, and three that 32 tiles does not divide.
  for (const side of [512, 480, 100, 120, 24]) {
    const { manifest, sampler } = stretched(side)
    const squares = herdSquares(manifest)
    let herds = 0

    assert.ok(Number.isInteger(squares.across) && squares.across >= 1)
    assert.ok(Math.abs(squares.across * squares.width - side) < 1e-9, `side ${side}`)
    assert.ok(Math.abs(squares.width - HERD_RANGE) <= HERD_RANGE / 2 || squares.across === 1)

    for (let sy = 0; sy < squares.down; sy++) {
      for (let sx = 0; sx < squares.across; sx++) {
        const here = settleHerd(manifest, sampler, sx, sy)
        const east = settleHerd(manifest, sampler, sx + squares.across, sy)
        const south = settleHerd(manifest, sampler, sx, sy - 2 * squares.down)

        herds += here ? 1 : 0
        assert.equal(Boolean(east), Boolean(here), `side ${side}, square ${sx},${sy}`)
        assert.equal(Boolean(south), Boolean(here), `side ${side}, square ${sx},${sy}`)

        here?.animals.forEach((animal, index) => {
          const [eastern, southern] = [east?.animals[index], south?.animals[index]]

          assert.deepEqual(
            [eastern?.size, eastern?.rest, eastern?.stride, southern?.size, southern?.rest],
            [animal.size, animal.rest, animal.stride, animal.size, animal.rest],
          )
          assert.ok(Math.abs(/** @type {any} */ (eastern).x - animal.x - side * TILE) < 1e-6)
          assert.ok(Math.abs(/** @type {any} */ (eastern).z - animal.z) < 1e-6)
          assert.ok(Math.abs(/** @type {any} */ (southern).z - animal.z + 2 * side * TILE) < 1e-6)
          assert.ok(Math.abs(/** @type {any} */ (southern).x - animal.x) < 1e-6)
        })
      }
    }

    assert.ok(side < 100 || herds > 0, `no herd at all on a map ${side} tiles across`)
  }
})

test('herds and rabbits are kept, not lost, when the avatar is given a whole map away', () => {
  const { manifest, sampler } = stretched(100)
  const range = createHerdRange(manifest, sampler, mulberry32(31))
  const map = 100 * TILE
  let herds = range(FRAME, 97, 50, 1)

  for (let frame = 0; frame < 120; frame++) {
    herds = range(FRAME, 97 + frame * 0.01, 50, 1)
  }

  const before = [...herds.values()].filter((herd) => herd !== null)
  const places = before.map((herd) => herd.animals.map((animal) => ({ ...animal })))

  assert.ok(before.length > 0, 'no herd lives near the seam of the made-up map')

  // The same place, handed over wrapped: a whole map west and two whole maps north.
  const after = [...range(0, 98.2 - 100, 50 - 200, 1).values()].filter((herd) => herd !== null)

  assert.equal(after.length, before.length)
  after.forEach((herd, index) => {
    assert.equal(herd, before[index], 'a herd was forgotten and settled afresh')
    herd.animals.forEach((animal, which) => {
      const was = places[index][which]

      assert.ok(Math.abs(animal.x - was.x + map) < 1e-6)
      assert.ok(Math.abs(animal.z - was.z + 2 * map) < 1e-6)
      assert.ok(Math.abs(animal.homeX - was.homeX + map) < 1e-6)
      assert.ok(Math.abs(animal.goalZ - was.goalZ + 2 * map) < 1e-6)
      assert.deepEqual([animal.rest, animal.stride, animal.down], [was.rest, was.stride, was.down])
    })
  })

  // Rabbits round an avatar near the seam of the fixtures' own world.
  const warren = createRabbitWarren(WORLD.manifest, SAMPLER, () => false, mulberry32(32))
  const side = SIDE * TILE
  let rabbits = warren(FRAME, 120, 120, 1)

  for (let frame = 0; frame < 400; frame++) {
    rabbits = warren(FRAME, 120, 120, 1)
  }

  const found = rabbits.map((rabbit) => ({ ...rabbit }))

  assert.ok(found.filter((rabbit) => rabbit.visible).length >= 3)
  rabbits = warren(0, 120 + side, 120 - side, 1)
  rabbits.forEach((rabbit, index) => {
    assert.equal(rabbit.visible, found[index].visible, `rabbit ${index} was lost with the seam`)

    if (rabbit.visible) {
      assert.ok(Math.abs(rabbit.x - found[index].x - side) < 1e-6)
      assert.ok(Math.abs(rabbit.z - found[index].z + side) < 1e-6)
      // Its ears twitch on as they were: their rhythm does not hang on which copy of
      // the map the rabbit is in.
      assert.ok(Math.abs(rabbit.ears - found[index].ears) < 1e-6, `rabbit ${index}'s ears jump`)
    }
  })
})

test('rain leaves no more rings in a frame than there are rings, whatever it is told', () => {
  for (const fall of [Infinity, 1e300, NaN, -1]) {
    const rain = createRainRings(mulberry32(41))
    const rings = rain(30, 0, 0, fall, false, () => -1, 0)

    assert.ok(rings.length <= RING_COUNT, `${rings.length} rings for a fall of ${fall}`)
    // The hardest rain there is leaves six drops in the longest frame, and no rain none.
    assert.equal(rings.length, fall > 0 ? 6 : 0, `a fall of ${fall}`)
    assert.ok(rain(FRAME, 0, 0, 1, false, () => -1, 0).length <= 2, 'drops were owed from before')
  }
})

test('bats, birds and fish face the way they go when the viewer is handed over wrapped', () => {
  // Meridian's size, and the size of the fixtures' own world.
  for (const side of [5120, 240]) {
    const map = { width: side, depth: side }
    const rules = [
      () => {
        const colony = createBatColony(map)

        return (/** @type {number} */ x, /** @type {number} */ z) => colony(FRAME, x, 2, z, 1)
      },
      () => {
        const flock = createBirdFlock(map)

        return (/** @type {number} */ x, /** @type {number} */ z) =>
          flock(FRAME, x, 5, z, 1, 0).birds
      },
      () => {
        const school = createFishSchool(map)

        return (/** @type {number} */ x, /** @type {number} */ z) =>
          school.update(FRAME, x, z, true, () => -6).fish
      },
    ]

    for (const make of rules) {
      const [straight, wrapped] = [make(), make()]

      // North-west over the map's corner: the wrapped viewer jumps a whole map south at
      // one frame and a whole map east at another.
      for (let frame = 0; frame < 240; frame++) {
        const [x, z] = [3 - frame * 0.05, 4 - frame * 0.07]
        const ours = straight(x, z).map((/** @type {any} */ flier) => ({ ...flier }))
        const theirs = wrapped(wrapCoord(x, side), wrapCoord(z, side))

        ours.forEach((/** @type {any} */ flier, /** @type {number} */ index) => {
          const twin = /** @type {any} */ (theirs[index])
          const turned = Math.abs(Math.atan2(
            Math.sin(twin.heading - flier.heading), Math.cos(twin.heading - flier.heading),
          ))

          assert.ok(turned < 1e-6, `flier ${index} turns ${turned} at the seam, frame ${frame}`)
        })
      }
    }
  }
})

test('the insects are the same a whole map east and south, on a map of any size', () => {
  // Meridian's size, and two the swarm's square of 32 m does not divide.
  for (const side of [5120, 240, 250]) {
    const map = { width: side, depth: side }
    const [here, there] = [createInsectSwarm(map), createInsectSwarm(map)]

    for (let frame = 0; frame < 120; frame++) {
      const [x, z] = [3 + frame * 0.11, 4 - frame * 0.07]
      const near = here(FRAME, x, z, 'grass', 0, 1, () => 2).insects
      const far = there(FRAME, x + side, z - 2 * side, 'grass', 0, 1, () => 2).insects

      near.forEach((insect, index) => {
        assert.ok(Math.abs(far[index].x - side - insect.x) < 1e-6
          && Math.abs(far[index].z + 2 * side - insect.z) < 1e-6,
        `insect ${index} is elsewhere a map away on a map ${side} m across, frame ${frame}`)
        // Round the avatar, never further off than half the square it is kept in.
        assert.ok(Math.abs(insect.x - x) < SWARM_RANGE * 1.25 + 2)
      })
    }
  }
})
