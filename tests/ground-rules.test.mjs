// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import * as THREE from 'three'
import { createBreathPuffs } from '../renderer/breath-puffs.js'
import { createDustRise, DUSTY, FOOTFALL, PUFF_COUNT, PUFF_LIFE, RUNNING } from '../renderer/dust-rise.js'
import {
  createFootprintTrail, FOOT_APART, NOT_A_STEP, PRINTS, STRIDE,
} from '../renderer/footprint-trail.js'
import {
  BLADE_HEIGHT, bladeClumpShape, BLADES, NUMBERS_PER_CORNER,
} from '../renderer/grass/blade-clump-shape.js'
import { flowerClumpShape, FLOWERS } from '../renderer/grass/flower-clump-shape.js'
import {
  BUILDS_PER_FRAME, createGrassCells, RADIUS,
} from '../renderer/grass/grass-cells.js'
import {
  CELL, COVER_KINDS, coverBounds, createGrassCover, grassCell, SHORE_BARE_BELOW, TALLEST,
} from '../renderer/grass/grass-cover.js'
import {
  bladeBend, grassFade, grassGust, grassPush, grassSway, grassTread, TREAD_EDGE, TREAD_PRESS,
  TREAD_PUSH,
} from '../renderer/grass/grass-sway.js'
import {
  FLICKER, LANTERN_FULL, LANTERN_HEIGHT, lanternPlace, lanternStrength,
} from '../renderer/lantern-light.js'
import { createLeafFall, LEAF_AWAY, LEAF_COUNT, LEAF_REACH } from '../renderer/leaf-fall.js'
import { mulberry32 } from '../shared/rng.mjs'
import { createWorldSampler } from '../shared/world-sampler.mjs'
import { createGroundWorld } from '../tools/fixtures/ground-world.mjs'
import { createTallWorld } from '../tools/fixtures/tall-world.mjs'

/** Corners in one triangle, and triangles in one blade and in one flower, both faces counted. */
const CORNERS = 3
const BLADE_TRIANGLES = 6
const FLOWER_TRIANGLES = 26

/** The way the wind blows in these tests: east and a little south, of length 1. */
const DOWNWIND = { x: 0.936, z: 0.351 }

/** A frame's length, in seconds. */
const FRAME = 1 / 60

/** A map the size of Meridian, in meters: how far it runs before it repeats. */
const MAP = { width: 5120, depth: 5120 }

/** Frame lengths that are not lengths: a clock that gave no answer or ran backwards. */
const BROKEN_CLOCK = [NaN, Infinity, -Infinity, -0.25]

/** @param {string} hex - A color as `#rrggbb`. @returns {THREE.Color} It in linear light. */
const colorOf = (hex) => new THREE.Color(hex)

test('a clump of grass is fourteen blades rooted at the ground, none taller than the tallest', () => {
  const { positions, colors } = bladeClumpShape()

  assert.equal(positions.length, BLADES * BLADE_TRIANGLES * CORNERS * NUMBERS_PER_CORNER)
  assert.equal(colors.length, positions.length)

  const heights = positions.filter((_, index) => index % NUMBERS_PER_CORNER === 1)

  assert.equal(Math.min(...heights), 0)
  assert.ok(Math.max(...heights) <= BLADE_HEIGHT)
  assert.ok(Math.max(...heights) > BLADE_HEIGHT * 0.55)
  assert.deepEqual(bladeClumpShape(), { positions, colors })
  // Pinned: the first blade's first corner and its light, the root's 0.38 by the blade's own
  // shade.
  assert.deepEqual(positions.slice(0, 3), [0.14218593614062403, 0, 0.01999791486710953])
  assert.equal(colors[0], 0.4024611878222786)
})

test('a stand of flowers is five stems with a head of a ring of petals on each', () => {
  const { positions, colors } = flowerClumpShape()

  assert.equal(positions.length, FLOWERS * FLOWER_TRIANGLES * CORNERS * NUMBERS_PER_CORNER)
  assert.equal(colors.length, positions.length)
  assert.deepEqual([...new Set(colors)].sort(), [0.22, 1, 1.25])
  assert.equal(Math.min(...positions.filter((_, index) => index % NUMBERS_PER_CORNER === 1)), 0)
})

test('a cell of ground cover is the same on every visit and across the wrap seam', () => {
  const world = createGroundWorld()
  const cover = createGrassCover(world, createWorldSampler(world), colorOf)
  const cellsAcross = world.manifest.widthTiles * world.manifest.tileSizeMeters / CELL
  let filled = 0

  for (let kind = 0; kind < COVER_KINDS.length; kind++) {
    for (const [ix, iz] of [[0, 0], [3, 7], [11, 20], [29, 29], [14, 2]]) {
      const here = cover(kind, ix, iz)

      assert.deepEqual(cover(kind, ix, iz), here)
      assert.deepEqual(cover(kind, ix + cellsAcross, iz - cellsAcross), here)
      assert.deepEqual(cover(kind, ix - 3 * cellsAcross, iz + 2 * cellsAcross), here)

      if (here) {
        filled++
        assert.equal(here.offsets.length / 3, here.shapes.length / 2)
        assert.equal(here.tints.length, here.offsets.length)
        assert.ok(here.low >= SHORE_BARE_BELOW)
        assert.ok(here.high >= here.low + TALLEST)
        assert.ok(here.offsets.every((value, index) =>
          index % 3 === 1 || (value >= 0 && value < CELL)))
      }
    }
  }

  assert.ok(filled >= 3, `only ${filled} of the cells tried grow anything`)
  assert.deepEqual(
    coverBounds(2, 5, { width: 8, depth: 8 }),
    { x: 4, y: 3.5, z: 4, radius: Math.hypot(8, 3) * 0.75 },
  )
  assert.deepEqual(grassCell(world.manifest), { width: CELL, depth: CELL })
})

/**
 * A world whose size the wanted cell does not divide: the tall world with tiles of 7.5 m,
 * so 60 m across (7.5 cells of 8 m) and 120 m down.
 *
 * @returns {import('../shared/world-loader.mjs').World} The world.
 */
function createAwkwardWorld() {
  const world = createTallWorld()

  return { ...world, manifest: { ...world.manifest, tileSizeMeters: 7.5 } }
}

/**
 * Everything that grows within reach of a focus, as the drawing places it.
 *
 * @param {import('../shared/world-loader.mjs').World} world - The world.
 * @param {number} x - The focus, in meters east. Not wrapped.
 * @param {number} z - The focus, in meters south. Not wrapped.
 * @returns {string[]} Each clump's root, in meters from the focus, and its turn and size,
 *   written out to a hundredth of a millimeter and sorted.
 */
function grownRound(world, x, z) {
  const cell = grassCell(world.manifest)
  const cover = createGrassCover(world, createWorldSampler(world), colorOf)
  const cells = createGrassCells(cell)
  const grown = []

  for (let built = cells.step(x, z).built; built.length > 0; built = cells.step(x, z).built) {
    for (const { ix, iz } of built) {
      for (let kind = 0; kind < COVER_KINDS.length; kind++) {
        const here = cover(kind, ix, iz)

        for (let clump = 0; here && clump < here.shapes.length / 2; clump++) {
          grown.push([
            kind,
            ix * cell.width + here.offsets[clump * 3] - x,
            here.offsets[clump * 3 + 1],
            iz * cell.depth + here.offsets[clump * 3 + 2] - z,
            here.shapes[clump * 2],
            here.shapes[clump * 2 + 1],
          ].map((value) => value.toFixed(5)).join(' '))
        }
      }
    }
  }

  return grown.sort()
}

test('ground cover is the same one map east and one map south, on any map', () => {
  for (const [name, world] of /** @type {const} */ ([
    ['a map the cell divides', createGroundWorld()],
    ['a map it does not', createAwkwardWorld()],
  ])) {
    const { widthTiles, heightTiles, tileSizeMeters: ts } = world.manifest
    const cell = grassCell(world.manifest)
    const here = grownRound(world, 13.25, 41.5)

    for (const [side, map] of [[cell.width, widthTiles * ts], [cell.depth, heightTiles * ts]]) {
      assert.ok(Math.abs(map / side - Math.round(map / side)) < 1e-9 && Math.abs(side - CELL) < 1,
        `${name}: cells of ${side} m do not fit ${map} m a whole number of times`)
    }

    assert.ok(here.length > 500, `${name}: only ${here.length} clumps grow round the focus`)
    assert.deepEqual(grownRound(world, 13.25 + widthTiles * ts, 41.5), here, `${name}, east`)
    assert.deepEqual(grownRound(world, 13.25, 41.5 + heightTiles * ts), here, `${name}, south`)
    assert.deepEqual(
      grownRound(world, 13.25 - 2 * widthTiles * ts, 41.5 - 3 * heightTiles * ts), here,
      `${name}, two maps west and three north`,
    )
  }
})

test('ground cover reads the right row of a world taller than it is wide', () => {
  const world = createTallWorld()
  const cover = createGrassCover(world, createWorldSampler(world), colorOf)

  // Rows 12 and 13 of 16 are grass. Wrapped by the width, 8, they would be rows 4 and 5,
  // which are desert, and nothing would grow.
  assert.notEqual(cover(0, 0, 15), null)
  assert.equal(cover(0, 0, 4), null)
})

test('a cell that is nowhere, or of a terrain the manifest lacks, is refused in plain words', () => {
  const world = createTallWorld()
  const cover = createGrassCover(world, createWorldSampler(world), colorOf)

  assert.throws(() => cover(0, NaN, 0), {
    name: 'RangeError',
    message: 'no materials at vertex NaN, expected a whole number below 128',
  })
  assert.throws(() => cover(0, 0, Infinity), RangeError)

  world.materialIds.fill(7)

  assert.throws(() => cover(0, 0, 15), {
    name: 'RangeError',
    message: 'the grid names terrain 7, and the manifest lists only 2 terrains',
  })
})

test('cells of ground cover are filled a few a frame, kept near and thrown away far off', () => {
  const cells = createGrassCells({ width: CELL, depth: CELL })
  const reach = Math.ceil(RADIUS / CELL) + 1
  const all = (reach * 2 + 1) ** 2
  const first = cells.step(3, -5)

  assert.equal(first.built.length, BUILDS_PER_FRAME)
  assert.deepEqual(first.dropped, [])
  assert.deepEqual(first.built[0], { key: `${-reach},${-1 - reach}`, ix: -reach, iz: -1 - reach })

  for (let frame = 0; frame < 60; frame++) {
    cells.step(3, -5)
  }

  assert.equal(cells.count(), all)
  assert.deepEqual(cells.step(3, -5), { dropped: [], built: [] })

  // One cell east: a new column is filled and none is thrown away yet.
  assert.equal(cells.step(3 + CELL, -5).dropped.length, 0)
  // Three cells east: the two westmost columns are out of range.
  assert.equal(cells.step(3 + 3 * CELL, -5).dropped.length, (reach * 2 + 1) * 2)
})

test('a focus that is nowhere, or too far to count cells at, changes nothing or ends', () => {
  const cells = createGrassCells({ width: CELL, depth: CELL })

  for (const [x, z] of [[NaN, 0], [0, NaN], [Infinity, 0], [0, -Infinity], [Infinity, Infinity]]) {
    assert.deepEqual(cells.step(x, z), { dropped: [], built: [] })
  }

  // Up here a column plus one is the same column: every cell asked for is one of a few.
  const far = cells.step(1e17, 1e17)

  assert.ok(far.built.length > 0 && far.built.length <= BUILDS_PER_FRAME)
  assert.equal(new Set(far.built.map((cell) => cell.key)).size, far.built.length)
})

test('grass fades toward the radius, bends most at the tip and is pushed from the feet', () => {
  assert.equal(grassFade(64, 0), 1)
  assert.equal(grassFade(64, 64 * 0.55), 1)
  assert.equal(grassFade(64, 64), 0)
  assert.equal(grassFade(64, 500), 0)
  assert.ok(grassFade(64, 50) > 0 && grassFade(64, 50) < 1)
  assert.equal(bladeBend(0, 1.3, 1), 0)
  assert.equal(bladeBend(BLADE_HEIGHT, 1.3, 1), 1.3)
  assert.ok(Math.abs(grassGust(12.5, 30, -7)) <= 1.6)
  assert.deepEqual(grassSway(0, 1, 0), [0, 0])
  assert.deepEqual(grassSway(0, 1, 1), [0.22, 0.08])
  assert.equal(grassTread(0, 1, 1), 1)
  assert.equal(grassTread(TREAD_EDGE[1], 1, 1), 0)
  assert.equal(grassTread(0, 1, 0), 0)
  assert.deepEqual(grassPush(3, 4, 1), [0.6 * TREAD_PUSH, -TREAD_PRESS, 0.8 * TREAD_PUSH])
  assert.deepEqual(grassPush(0, 0, 1), [0, -TREAD_PRESS, 0])
})

test('footprints are left a stride apart on soft ground, left foot then right', () => {
  const trail = createFootprintTrail(MAP)

  assert.equal(trail(10, 10, 'snow', true), null)
  assert.equal(trail(10, 10 + STRIDE / 2, 'snow', true), null)

  const left = trail(10, 10 + STRIDE, 'snow', true)
  const right = trail(10, 10 + 2 * STRIDE, 'snow', true)

  assert.deepEqual(left, { slot: 0, x: 10 + FOOT_APART, z: 10 + STRIDE, turn: 0, count: 1 })
  assert.deepEqual(right, { slot: 1, x: 10 - FOOT_APART, z: 10 + 2 * STRIDE, turn: 0, count: 2 })
  // Grass takes no print, and nor does anyone who is not on foot.
  assert.equal(trail(10, 10 + 3 * STRIDE, 'grass', true), null)
  assert.equal(trail(10, 10 + 4 * STRIDE, 'snow', false), null)
  // Put down somewhere else, the trail starts again without a print between.
  assert.equal(trail(10 + NOT_A_STEP + 1, 10, 'snow', true), null)
  assert.equal(trail(NaN, 10, 'snow', true), null)
  assert.equal(trail(0, 0, 'snow', true), null)

  let last = null

  for (let step = 1; step <= PRINTS + 5; step++) {
    last = trail(step * STRIDE, 0, 'desert', true)
  }

  assert.equal(last?.count, PRINTS)
  assert.equal(last?.slot, (2 + PRINTS + 4) % PRINTS)
  assert.equal(last?.turn, Math.PI / 2)
})

test('no leaf falls outside woodland, however long the wait', () => {
  const fall = createLeafFall(() => 0, DOWNWIND, MAP, mulberry32(7))

  for (const terrain of ['grass', 'desert', '', 'water']) {
    for (let frame = 0; frame < 600; frame++) {
      const leaves = fall(FRAME, 0, 0, terrain, 1)

      assert.ok(leaves.every((leaf) => leaf.y === LEAF_AWAY), `a leaf falls over ${terrain}`)
    }
  }
})

test('leaves let go in woodland near the avatar, come down and lie on the ground', () => {
  const fall = createLeafFall(() => 2, DOWNWIND, MAP, mulberry32(8))
  let most = 0
  let lying = 0

  for (let frame = 0; frame < 1800; frame++) {
    const leaves = fall(FRAME, 100, -40, 'forest', 0.5)
    const seen = leaves.filter((leaf) => leaf.y !== LEAF_AWAY)

    most = Math.max(most, seen.length)
    lying += seen.filter((leaf) => leaf.y === 2.03 && leaf.pitch === -Math.PI / 2).length
    assert.ok(seen.every((leaf) => leaf.y >= 2.03 && leaf.y <= 2.03 + 11))

    if (frame === 0) {
      assert.equal(seen.length, 1)
      assert.ok(Math.abs(seen[0].x - 100) <= LEAF_REACH && Math.abs(seen[0].z + 40) <= LEAF_REACH)
    }
  }

  // The last leaf first lets go after 35 * 0.4 / (0.25 + 0.5 * 2.2) = 10.4 s, and the
  // first has lain and gone by then: most are in sight at once, never all.
  assert.ok(most > LEAF_COUNT / 2 && most <= LEAF_COUNT, `${most} leaves in sight at once`)
  assert.ok(lying > 0)
})

/**
 * How many leaves are in sight on average over the second half of a long stay in a wood.
 *
 * @param {number} wind - How hard the wind blows, 0–1.
 * @returns {number} The mean count.
 */
function leavesInSight(wind) {
  const fall = createLeafFall(() => 0, DOWNWIND, MAP, mulberry32(21))
  const frames = 240 * 30
  let seen = 0

  for (let frame = 0; frame < frames; frame++) {
    const leaves = fall(1 / 30, 0, 0, 'forest', wind)

    seen += frame >= frames / 2 ? leaves.filter((leaf) => leaf.y !== LEAF_AWAY).length : 0
  }

  return seen / (frames / 2)
}

test('a leaf that has lain waits its turn to fall again, a shorter wait in wind', () => {
  const still = leavesInSight(0)
  const gale = leavesInSight(1)

  // About 10 of the 36 in still air and 29 in a gale: see `LONGEST_WAIT` in leaf-fall.js.
  assert.ok(still > 5 && still < 16, `${still} leaves in sight in still air`)
  assert.ok(gale > 24 && gale < 34, `${gale} leaves in sight in a gale`)
})

test('a frame that is not a length moves no leaf, dust or footprint, and nothing sticks', () => {
  const fall = createLeafFall(() => 0, DOWNWIND, MAP, mulberry32(31))
  const rise = createDustRise(() => 0, DOWNWIND, MAP, mulberry32(32))
  const copy = (/** @type {unknown} */ value) => JSON.parse(JSON.stringify(value))
  let x = 0

  for (let frame = 0; frame < 300; frame++) {
    x += 20 * FRAME
    fall(FRAME, x, 0, 'forest', 1)
    rise(FRAME, x, 0, 'desert', 20, 1)
  }

  const leaves = copy(fall(0, x, 0, 'forest', 1))
  const dust = copy(rise(0, x, 0, 'desert', 20, 1).puffs)

  assert.ok(dust.some((/** @type {{ radius: number }} */ puff) => puff.radius > 0))

  for (const broken of BROKEN_CLOCK) {
    assert.deepEqual(copy(fall(broken, x, 0, 'forest', 1)), leaves, `leaves after ${broken}`)
    assert.deepEqual(copy(rise(broken, x, 0, 'desert', 20, 1).puffs), dust, `dust after ${broken}`)
  }

  // A speed that is not a number is no run, and does not stay in the stride.
  assert.equal(rise(FRAME, x, 0, 'desert', NaN, 1).raised, undefined)
  assert.equal(rise(0, x, 0, 'desert', Infinity, 1).raised, undefined)

  // The next good frames go on as before: leaves come down and dust rises.
  const later = fall(FRAME, x, 0, 'forest', 1)
  let raised = 0

  assert.ok(later.every((leaf) => Number.isFinite(leaf.x + leaf.y + leaf.z)))
  assert.ok(later.some((leaf, index) => leaf.y !== LEAF_AWAY && leaf.y < leaves[index].y))

  for (let frame = 0; frame < 60; frame++) {
    x += 20 * FRAME
    raised += rise(FRAME, x, 0, 'desert', 20, 1).raised ? 1 : 0
  }

  assert.ok(raised >= 12, `${raised} puffs rise in a second's run after a broken clock`)
})

test('dust rises a footfall apart whatever the frame rate', () => {
  for (const rate of [30, 60, 120]) {
    const rise = createDustRise(() => 0, DOWNWIND, MAP, mulberry32(41))
    const speed = 20
    const seconds = 6
    let raised = 0

    for (let frame = 0; frame < seconds * rate; frame++) {
      raised += rise(1 / rate, frame * speed / rate, 0, 'road', speed, 1).raised ? 1 : 0
    }

    // 120 m at a footfall of 1.5 m is 80 footfalls; the last may be a hair short.
    assert.ok(Math.abs(raised - speed * seconds / FOOTFALL) <= 1, `${raised} puffs at ${rate} fps`)
  }
})

test('each puff of dust keeps the color of the ground it rose from', () => {
  const rise = createDustRise(() => 0, DOWNWIND, MAP, mulberry32(51))
  let x = 0
  let now = rise(0, x, 0, 'road', 20, 1)

  assert.ok(now.puffs.every((puff) => puff.color === undefined && puff.radius === 0))

  for (const terrain of ['road', 'desert']) {
    for (let frame = 0; frame < 12; frame++) {
      x += 20 * FRAME
      now = rise(FRAME, x, 0, terrain, 20, 1)
    }
  }

  const colors = now.puffs.filter((puff) => puff.radius > 0).map((puff) => puff.color)

  assert.ok(colors.includes(DUSTY.road), 'the dust of the road changed color over the desert')
  assert.ok(colors.includes(DUSTY.desert))
})

test('leaves, dust and footprints follow an avatar handed over wrapped across the seam', () => {
  /** Each case is the axis the seam is crossed on. */
  for (const axis of ['east', 'south']) {
    const at = (/** @type {number} */ along) =>
      /** @type {[number, number]} */ (axis === 'east' ? [along, 700] : [700, along])
    const fall = createLeafFall(() => 0, DOWNWIND, MAP, mulberry32(61))
    const rise = createDustRise(() => 0, DOWNWIND, MAP, mulberry32(62))
    const trail = createFootprintTrail(MAP)
    let along = 5120 - 40
    let prints = 0
    let leaves = fall(0, ...at(along), 'forest', 1)
    let dust = rise(0, ...at(along), 'desert', 20, 1)

    // A run of 20 m a second for four seconds, over the seam half way: the place is
    // handed over wrapped, so it drops by the whole map between two frames.
    for (let frame = 0; frame < 240; frame++) {
      along = (along + 20 * FRAME) % 5120
      leaves = fall(FRAME, ...at(along), 'forest', 1)
      dust = rise(FRAME, ...at(along), 'desert', 20, 1)
      prints += trail(...at(along), 'desert', true) ? 1 : 0
    }

    const near = (/** @type {{ x: number, z: number }} */ thing) =>
      Math.hypot(thing.x - at(along)[0], thing.z - at(along)[1])
    const falling = leaves.filter((leaf) => leaf.y !== LEAF_AWAY)
    const hanging = dust.puffs.filter((puff) => puff.radius > 0)

    assert.ok(along < 100, 'the run did not cross the seam')
    // A leaf lets go within 14 m and is run away from for as long as it falls; dust
    // hangs 1.6 s behind a runner at 20 m a second.
    assert.ok(falling.length > 20 && falling.every((leaf) => near(leaf) < 120),
      `${axis}: a leaf was left ${Math.max(...falling.map(near))} m away`)
    assert.ok(hanging.length > 15 && hanging.every((puff) => near(puff) < 40),
      `${axis}: a puff was left ${Math.max(...hanging.map(near))} m away`)
    // 80 m at a stride of 0.75 m: the seam is a step like any other.
    assert.ok(prints >= 105, `${axis}: ${prints} prints, so the trail broke at the seam`)
  }
})

test('footprints are a stride apart whatever the frame rate', () => {
  for (const rate of [30, 60, 120]) {
    const trail = createFootprintTrail(MAP)
    const speed = 5
    const prints = []

    for (let frame = 0; frame <= 20 * rate; frame++) {
      const print = trail(100, frame * speed / rate, 'snow', true)

      if (print) {
        prints.push(print.z)
      }
    }

    // 100 m at a stride of 0.75 m.
    assert.ok(Math.abs(prints.length - 133) <= 1, `${prints.length} prints at ${rate} fps`)

    for (let index = 1; index < prints.length; index++) {
      assert.ok(Math.abs(prints[index] - prints[index - 1] - STRIDE) < 1e-9,
        `prints ${prints[index] - prints[index - 1]} m apart at ${rate} fps`)
    }
  }
})

test('a leaf already in the air goes on down after the avatar leaves the wood', () => {
  const fall = createLeafFall(() => 0, DOWNWIND, MAP, mulberry32(9))
  const first = fall(FRAME, 0, 0, 'forest', 0)[0].y
  const next = fall(FRAME, 0, 0, 'grass', 0)[0].y

  assert.ok(first > 5 && next < first)
})

test('dust rises at each footfall of a run over dry, dusty ground and thins away', () => {
  const rise = createDustRise(() => 3, DOWNWIND, MAP, mulberry32(11))
  const fast = RUNNING + 3
  const live = (/** @type {{ puffs: { radius: number }[] }} */ now) =>
    now.puffs.filter((puff) => puff.radius > 0).length

  // A walk, wet ground and ground without dust raise none.
  assert.equal(rise(1, 0, 0, 'desert', RUNNING, 1).raised, undefined)
  assert.equal(rise(1, 0, 0, 'desert', fast, 0.6).raised, undefined)
  assert.equal(rise(1, 0, 0, 'grass', fast, 1).raised, undefined)

  const frames = Math.ceil(FOOTFALL / (fast * FRAME)) + 1
  let raised

  for (let frame = 0; frame < frames && !raised; frame++) {
    const now = rise(FRAME, 5, 6, 'road', fast, 1)

    raised = now.raised
    assert.equal(now.puffs.length, PUFF_COUNT)

    if (raised) {
      assert.equal(live(now), 1)
      assert.ok(Math.abs(now.puffs[0].x - 5) < 0.2 && now.puffs[0].y > 3.08)
    }
  }

  assert.equal(raised, DUSTY.road)

  // Standing still, the puff has thinned to nothing once its life is over.
  let now = rise(0, 5, 6, 'road', 0, 1)

  for (let age = 0; age < PUFF_LIFE; age += FRAME) {
    now = rise(FRAME, 5, 6, 'road', 0, 1)
  }

  assert.equal(live(now), 0)
})

test('the lantern hangs at the belt and its flame is never quite steady', () => {
  assert.deepEqual(lanternPlace(3, 4, 5), [3, 4 + LANTERN_HEIGHT, 5])
  assert.equal(lanternStrength(0, 12345), 0)
  assert.equal(lanternStrength(1, 0), LANTERN_FULL)

  const seen = new Set()

  for (let now = 0; now < 20000; now += 16) {
    const strength = lanternStrength(0.5, now)

    seen.add(strength)
    assert.ok(Math.abs(strength - LANTERN_FULL * 0.5) <= LANTERN_FULL * 0.5 * FLICKER + 1e-12)
  }

  assert.ok(seen.size > 1000)
})

test('breath comes evenly at any frame rate, survives a broken clock and crosses the seam', () => {
  const live = (/** @type {{ radius: number }[]} */ puffs) =>
    puffs.filter((puff) => puff.radius > 0).length

  for (const rate of [10, 30, 60, 120]) {
    const puffs = createBreathPuffs(MAP)
    let breaths = 0
    let before = 0

    // At rest a breath every 1 / 0.35 s: 14 in 40 s. A puff hangs 1.8 s, so no two of
    // them are in the air together, and each new one is a count going from 0 to 1.
    for (let frame = 0; frame < 40 * rate; frame++) {
      const now = live(puffs(1 / rate, 0, 1.6, 0, 0, true, 0))

      breaths += now > before ? 1 : 0
      before = now
    }

    assert.equal(breaths, 14, `${breaths} breaths in 40 s at ${rate} fps`)
  }

  const puffs = createBreathPuffs(MAP)
  const copy = (/** @type {unknown} */ value) => JSON.parse(JSON.stringify(value))

  for (let frame = 0; frame < 200; frame++) {
    puffs(FRAME, MAP.width - 1, 1.6, MAP.depth - 1, 0.3, true, 1)
  }

  const hanging = copy(puffs(0, MAP.width - 1, 1.6, MAP.depth - 1, 0.3, true, 1))

  assert.ok(live(hanging) > 0)

  for (const broken of BROKEN_CLOCK) {
    assert.deepEqual(copy(puffs(broken, MAP.width - 1, 1.6, MAP.depth - 1, 0.3, true, 1)), hanging)
  }

  // Effort that is not a number empties no lungs and does not stay in them.
  puffs(FRAME, MAP.width - 1, 1.6, MAP.depth - 1, 0.3, true, NaN)

  // Handed over wrapped, two meters on across both seams: the breath is still at the face.
  const after = puffs(FRAME, 1, 1.6, 1, 0.3, true, 1).filter((puff) => puff.radius > 0)

  assert.ok(after.length > 0 && after.every((puff) => Math.hypot(puff.x - 1, puff.z - 1) < 4),
    'a puff of breath was left a map behind')

  let breaths = 0

  for (let frame = 0; frame < 240; frame++) {
    breaths += live(puffs(FRAME, 1, 1.6, 1, 0.3, true, 1)) > 0 ? 1 : 0
  }

  assert.ok(breaths > 120, 'no breath shows after effort that was not a number')
})

test('nothing grows on the beach of a world whose sea is not at height 0', () => {
  const world = createGroundWorld()
  const ts = world.manifest.tileSizeMeters
  const grownOver = (/** @type {number} */ seaLevel) => {
    const raised = { ...world, manifest: { ...world.manifest, seaLevel } }
    const cover = createGrassCover(raised, createWorldSampler(raised), colorOf)
    let clumps = 0

    for (let ix = 0; ix < 30; ix++) {
      for (let iz = 0; iz < 30; iz++) {
        const here = cover(0, ix, iz)

        clumps += here ? here.shapes.length / 2 : 0
        assert.ok(!here || here.low >= seaLevel * ts + SHORE_BARE_BELOW,
          `grass roots ${here?.low} m up with the sea at ${seaLevel * ts} m`)
      }
    }

    return clumps
  }

  // A sea two meters higher drowns the low ground, and one two meters lower bares it.
  assert.ok(grownOver(0.2) < grownOver(0))
  assert.ok(grownOver(-0.2) >= grownOver(0))
})
