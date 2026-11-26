// @ts-check

import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { createCollision } from '../../../renderer/collision.js'
import { createSea } from '../../../renderer/sea.js'
import { createPropColliders } from '../../../renderer/prop-colliders.js'
import { covering } from '../coverage.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { ODD_PLACES, placesOver } from '../rules-places.mjs'
import { table } from '../table.mjs'
import { createWalkWorld } from '../walk-world.mjs'

/** Seeds for the drawn inputs, one per group. */
const SEED_PLACES = 881
const SEED_NEAR = 882
const SEED_STEPS = 883
const SEED_REACH = 884

/** Distance between lattice places, in tiles, and how many drawn places are added. */
const STEP = 0.71
const DRAWN = 96

/** Drawn steps, from anywhere on the map or a map or two off it, in any direction. */
const DRAWN_STEPS = 600

/** Drawn places round each landmark and bridge, and how far from it they fall, in tiles. */
const NEAR_EACH = 24
const NEAR_REACH = 1.6

/**
 * Turns the fixture computes as collision.js does, so the port can be shown to hold the
 * same six cosines and sines: the same list as `SIDESTEPS` there.
 */
const SIDESTEP_TURNS = [0.5, -0.5, 1, -1, 1.4, -1.4]

/**
 * Lengths of the steps tried from each starting place, in tiles: a walking frame at 120
 * frames a second (0.5 tiles a second), a running one, a running one at 30, and a
 * stride long enough to cross a tree.
 */
const STRIDES = [0.5 / 120, 3 / 120, 0.1, 0.35]

/**
 * Length of the steps tried at whatever stops them, in tiles, the turns either side of
 * straight on they are tried at, in radians, and how many of those found are kept: one
 * in this many.
 */
const EDGE_STRIDE = 0.12
const SLANTS = [0, 0.6, -0.6, 1.2, -1.2]
const EDGE_KEPT = 3

/** Compass points each stride is tried along. */
const COMPASS_POINTS = 8

/** Every this many lattice places is used as the start of steps. */
const START_STRIDE = 5

/**
 * How many points inside a prop have the prop's east edge found from them, the step of
 * the lattice they are looked for on, in tiles, how far east of a point inside one the
 * search for open ground goes at a time, in tiles, and how many times the gap is then
 * halved: 44 halvings of 3 tiles leave less than a millionth of a millionth of a tile.
 */
const EDGES = 40
const EDGE_LATTICE = 0.13
const EDGE_SEARCH = 3
const EDGE_HALVINGS = 44

/**
 * How far from the edge of a prop a point is asked about, in tiles: collision.js's 0.03,
 * more and less, a reach that is not a number (near nothing), and reaches of half the
 * 24-tile map and beyond, up to an endless one, which is within reach of every prop
 * there is and must still come back with an answer.
 */
const REACHES = [0, 0.03, 0.2, 1, -0.05, NaN, 11.9, 12, 30, 1e12, Infinity, -Infinity]

/**
 * The moment of the sea the heights are asked at: how long it has been moving, in
 * seconds, and the tide, in meters above mean sea level. Neither is 0, so that a floe's
 * top taken at mean sea level would be found out.
 */
const SEA = Object.freeze({ seconds: 187.25, tide: 0.14 })

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/collision.js',
  tracked: true,
  build() {
    const world = createWalkWorld()
    const sampler = createWorldSampler(world)
    // The sea a few minutes in and at high water: a floe's top is where that puts it.
    const sea = Object.assign(createSea(world.manifest), SEA)
    const collision = createCollision(world, sampler, sea)
    const inProp = createPropColliders(world)
    const { manifest } = world
    const lattice = placesOver(manifest.widthTiles, STEP, SEED_PLACES, DRAWN)
    const things = [
      ...manifest.landmarks,
      ...manifest.bridges.map((/** @type {{ x: number, y: number }} */ bridge) =>
        ({ x: bridge.x + 0.5, y: bridge.y + 0.5 })),
    ]
    const near = /** @type {number[][]} */ (things.flatMap((thing, index) =>
      seeded(SEED_NEAR + index * 7, NEAR_EACH, (random) => [
        thing.x + between(random, -NEAR_REACH, NEAR_REACH),
        thing.y + between(random, -NEAR_REACH, NEAR_REACH),
      ])))
    const places = [...ODD_PLACES, ...lattice, ...near]
    const starts = [...lattice.filter((_, index) => index % START_STRIDE === 0), ...near]
    const compass = Array.from({ length: COMPASS_POINTS }, (_, point) =>
      point / COMPASS_POINTS * Math.PI * 2)
    // Steps from open ground at something that stops them, straight on and at a slant:
    // these are the steps that get turned aside.
    const stopped = lattice.flatMap(([x, y]) => (collision.blocked(x, y) ? [] : compass
      .filter((turn) =>
        collision.blocked(x + Math.sin(turn) * EDGE_STRIDE, y + Math.cos(turn) * EDGE_STRIDE))
      .flatMap((turn) => SLANTS.map((slant) =>
        [x, y, Math.sin(turn + slant) * EDGE_STRIDE, Math.cos(turn + slant) * EDGE_STRIDE]))))
    const steps = [
      ...stopped.filter((_, index) => index % EDGE_KEPT === 0),
      ...starts.flatMap(([x, y], index) => {
        const turn = (index % COMPASS_POINTS) / COMPASS_POINTS * Math.PI * 2
        const stride = STRIDES[index % STRIDES.length]

        return [
          [x, y, Math.sin(turn) * stride, Math.cos(turn) * stride],
          [x, y, STRIDES[(index + 1) % STRIDES.length], 0],
          [x, y, 0, -STRIDES[(index + 2) % STRIDES.length]],
        ]
      }),
      ...seeded(SEED_STEPS, DRAWN_STEPS, (random) => [
        between(random, -30, 54), between(random, -30, 54),
        between(random, -0.3, 0.3), between(random, -0.3, 0.3),
      ]),
      ...ODD_PLACES.slice(0, 6).map(([x, y]) => [x, y, 0.1, 0.1]),
      [3.37, 3.37, NaN, 0], [3.37, 3.37, 0, 0], [3.37, 3.37, Infinity, 0],
    ]
    // The edge of a trunk, found to a hair by halving: a point just inside and a point
    // just outside, which only a port that keeps the props as the same 32-bit floats and
    // adds in the same order tells apart.
    const fine = placesOver(manifest.widthTiles, EDGE_LATTICE, SEED_PLACES, 0)
    const edges = fine.filter(([x, y]) => inProp(x, y, 0)).slice(0, EDGES).flatMap(([x, y]) => {
      let inside = x
      let outside = x + EDGE_SEARCH

      for (let halving = 0; halving < EDGE_HALVINGS && inProp(outside, y, 0); halving++) {
        outside += EDGE_SEARCH
      }

      for (let halving = 0; halving < EDGE_HALVINGS; halving++) {
        const middle = (inside + outside) / 2

        if (inProp(middle, y, 0)) {
          inside = middle
        }
        else {
          outside = middle
        }
      }

      return [[inside, y, 0], [outside, y, 0]]
    })
    const moved = (/** @type {{ x: number, y: number }} */ to, /** @type {number[]} */ from) =>
      to.x !== from[0] || to.y !== from[1]
    const straight = (/** @type {{ x: number, y: number }} */ to, /** @type {number[]} */ from) =>
      to.x === from[0] + from[2] && to.y === from[1] + from[3]

    return {
      sidesteps: SIDESTEP_TURNS.map((turn) => [Math.cos(turn), Math.sin(turn)]),
      sea: SEA,
      groups: {
        blocked: covering('blocked', table(collision.blocked, places), {
          'the way is open': [400, (blocked) => blocked === false],
          'the way is shut': [400, (blocked) => blocked === true],
        }),
        groundAt: table(collision.groundAt, places),
        footingAt: covering('footingAt', table(collision.footingAt, places), {
          'the ground is underfoot': [600, (footing) => footing.surface === 'str:ground'],
          'a floe is underfoot': [20, (footing) => footing.surface === 'str:ice'],
          'a deck is underfoot': [20, (footing) => footing.surface === 'str:deck'],
        }),
        move: covering('move', table(collision.move, steps), {
          'the step is taken whole': [300, (to, from) => straight(to, from)],
          'the step is turned aside': [150, (to, from) => moved(to, from) && !straight(to, from)],
          'the step is refused': [100, (to, from) => !moved(to, from) && typeof from[2] === 'number'
            && (from[2] !== 0 || from[3] !== 0)],
        }),
        inProp: covering('inProp', table(inProp, [
          ...edges,
          ...cross(lattice.filter((_, index) => index % 4 === 0), REACHES)
            .map(([place, reach]) => [.../** @type {number[]} */ (place), reach]),
          ...seeded(SEED_REACH, DRAWN * 2, (random) =>
            [between(random, -50, 74), between(random, -50, 74), between(random, 0, 0.5)]),
        ]), {
          'a prop is in the way': [80, (inside) => inside === true],
          'a reach of half the map or more finds a prop': [400, (inside, [, , reach]) =>
            inside === true && reach >= 11.9],
          'nothing is in the way': [600, (inside) => inside === false],
        }),
      },
    }
  },
}
