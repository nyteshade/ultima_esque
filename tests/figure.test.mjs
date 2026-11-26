// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import * as THREE from 'three'
import { createWorldSampler } from '../shared/world-sampler.mjs'
import { serveRootImports } from '../tools/fixtures/browser-root.mjs'

// The people's modules import `/shared/…` as the browser does; this lets Node resolve
// that, and must come before they are loaded.
serveRootImports()

const { createCharacter, HIP_HEIGHT } = await import('../renderer/character/character.js')
const { person } = await import('../renderer/interiors/furniture/person.js')
const { createResidents } = await import('../renderer/interiors/residents.js')
const { lightLamps } = await import('../renderer/models/glass.js')
const { createTravellers } = await import('../renderer/people/travellers.js')

/**
 * How many tiles the country of the camp test is across, where in it the test looks for
 * travellers, and how high its ground is put, in tiles.
 */
const CAMP = { tiles: 64, x: 12, y: 12 }
const GROUND = 0.37

/**
 * How far a sitter's hip stirs from where it is put, in meters: breathing lifts and lowers
 * it 6 mm, the body's sway from side to side another 2.5 mm, and the slight lean of
 * someone sitting brings it down under 1 mm.
 */
const SITTER_STIR = 0.01

/** A dry noon, as much of the air as the people indoors read. */
const AIR = /** @type {any} */ ({ light: { day: 1, hour: 12 }, conditions: { fall: 0 } })

/** Length of a frame at 60 frames a second, in seconds. */
const FRAME = 1 / 60

test('each half of a limb overlaps its joints by half its own thickness', () => {
  const body = /** @type {any} */ (createCharacter().group.children[0])
  /** @type {[number, number, number][]} */
  const limbs = [[0, 0.44, 0.075], [1, 0.44, 0.075], [2, 0.3, 0.055], [3, 0.3, 0.055]]

  for (const [child, length, radius] of limbs) {
    const [upper, joint] = body.children[child].children
    const lower = joint.children[0]

    assert.equal(upper.geometry.parameters.radius, radius)
    assert.equal(upper.geometry.parameters.height, length - radius)
    assert.equal(lower.geometry.parameters.radius, radius * 0.88)
    assert.equal(lower.geometry.parameters.height, length - radius * 0.88)
  }
})

/**
 * Every build of figure the people modules ask for: the traveller, and the skirts, hats,
 * girths and heights of the townsfolk.
 *
 * @type {NonNullable<Parameters<typeof createCharacter>[0]>[]}
 */
const BUILDS = [
  {}, { skirt: true }, { hat: 'hood' }, { hat: 'straw' }, { hat: 'cap' },
  { girth: 1.2, height: 0.9 }, { girth: 0.88, height: 1.08, skirt: true, hat: 'straw' },
]

test('every figure stands with the soles of its boots on its own zero', () => {
  for (const build of BUILDS) {
    const { group } = createCharacter(build)

    group.updateMatrixWorld(true)

    const body = /** @type {any} */ (group.children[0])
    const lowest = new THREE.Box3().setFromObject(group).min.y
    const feet = [0, 1].map((leg) => {
      const [shin, boot] = body.children[leg].children[1].children

      return {
        shin: new THREE.Box3().setFromObject(shin).min.y,
        sole: new THREE.Box3().setFromObject(boot).min.y,
      }
    })

    for (const { shin, sole } of feet) {
      // The figure is put down with its zero on the ground, the floor or the deck, so a
      // sole anywhere else is a boot sunk into it or held off it.
      assert.ok(Math.abs(sole) < 1e-9, `a sole is at ${sole} for ${JSON.stringify(build)}`)
      assert.ok(shin > sole, `a shin at ${shin} comes out through its sole at ${sole}`)
      assert.ok(Math.abs(lowest - sole) < 1e-9, 'the soles are the lowest of the figure')
    }
  }
})

test('the hips are as high as the legs and the boots under them are long', () => {
  const group = createCharacter().group
  const body = /** @type {any} */ (group.children[0])

  group.updateMatrixWorld(true)

  for (const leg of [0, 1]) {
    const hip = body.children[leg]
    const knee = hip.children[1]
    const boot = knee.children[1]
    // Each length is read off the figure, so a longer leg or a taller boot has to raise
    // the hips with it: thigh, shin, then from the ankle down to the sole.
    const thigh = -knee.position.y
    const shin = -hip.children[0].position.y * 2
    const underAnkle = -(boot.position.y + shin) + boot.geometry.parameters.height / 2

    assert.equal(hip.position.y, HIP_HEIGHT)
    assert.ok(Math.abs(HIP_HEIGHT - (thigh + shin + underAnkle)) < 1e-9, `hips at ${HIP_HEIGHT}`)
  }
})

test('someone sitting has their thighs on the seat, whatever its height', () => {
  const random = Math.random

  // A figure's breathing starts from a random moment; from 0 the breath is level.
  Math.random = () => 0

  try {
    for (const [seat, height] of [[0, 1], [0.45, 1], [0.52, 1], [0.52, 0.9], [0.45, 1.08]]) {
      const scene = new THREE.Scene()

      createResidents(scene, [person(1, 2, 0, { height }, seat)])
        .update(0, AIR, { x: 9, z: 9 })
      scene.updateMatrixWorld(true)

      const figure = /** @type {any} */ (scene.children[0])
      const hip = figure.children[0].children[0].getWorldPosition(new THREE.Vector3())
      // A thigh of someone taller is thicker with them.
      const thigh = figure.children[0].children[0].children[0].geometry.parameters.radius * height

      assert.ok(
        Math.abs(hip.y - thigh - seat) < 1e-9,
        `hips at ${hip.y} on a seat ${seat} high, for a build of ${height}`,
      )
    }
  }
  finally {
    Math.random = random
  }
})

/**
 * Makes a country that is road everywhere, lets its travellers camp for the early night,
 * and gives those that have sat down by a fire.
 *
 * @param {number} verticesPerTile - How many vertices the country has along each tile.
 * @returns {any[]} The figures of the campers near `CAMP`, placed and posed.
 */
function campers(verticesPerTile) {
  const side = CAMP.tiles * verticesPerTile
  const manifest = {
    tileSizeMeters: 10, widthTiles: CAMP.tiles, heightTiles: CAMP.tiles, verticesPerTile,
    vertexWidth: side, vertexHeight: side, terrains: [{ id: 'meadow' }, { id: 'road' }],
    wrap: { x: true, y: true },
  }
  // Road is the strongest terrain at every vertex, and meadow fills the three weaker
  // places: a lookup that read any place but the first would find no road.
  const materialIds = new Uint8Array(side * side * 4).map((_, index) => (index % 4 === 0 ? 1 : 0))
  const country = /** @type {any} */ ({
    manifest,
    heights: new Float32Array(side * side),
    blocked: new Uint8Array(side * side),
    speed: new Uint8Array(side * side),
    materialIds,
  })
  const scene = new THREE.Scene()
  const travellers = createTravellers(country, createWorldSampler(country), scene, () => GROUND)

  // Early in the night, before anyone has lain down to sleep. Half a minute of it, so
  // that those still out have been found, have lit their fires and have sat down.
  lightLamps(0, 21)

  for (let frame = 0; frame < 60; frame++) {
    travellers.update(0.5, CAMP.x, CAMP.y, 0)
  }

  scene.updateMatrixWorld(true)

  return scene.children.filter((/** @type {any} */ child) =>
    child.children.length === 1 && child.children[0].children.length > 10)
}

test('a traveller camped for the night sits on the ground, the soles of their boots on it', () => {
  const ground = GROUND * 10
  const figures = campers(2)

  assert.ok(figures.length > 0, 'nobody camped near the place the test looks at')

  for (const figure of /** @type {any[]} */ (figures)) {
    const build = figure.scale.y
    const hip = figure.children[0].children[0]
    const thigh = hip.children[0].geometry.parameters.radius * build
    const resting = hip.getWorldPosition(new THREE.Vector3()).y - thigh - ground

    assert.ok(Math.abs(resting) <= SITTER_STIR * build,
      `thighs ${resting} m off the ground for a build of ${build}`)

    // Each leg: the knee is drawn up, and no part of the shin or the boot is under the
    // ground, nor is the boot left in the air.
    for (const leg of [figure.children[0].children[0], figure.children[0].children[1]]) {
      const knee = leg.children[1]
      const [shin, boot] = knee.children
      const lowest = (/** @type {any} */ mesh) =>
        new THREE.Box3().setFromObject(mesh).min.y - ground

      assert.ok(knee.getWorldPosition(new THREE.Vector3()).y - ground > 0.2 * build,
        'the knees are not drawn up')
      assert.ok(lowest(shin) >= -SITTER_STIR * build,
        `a shin is ${-lowest(shin)} m under the ground`)
      assert.ok(Math.abs(lowest(boot)) <= SITTER_STIR * build,
        `a boot's sole is ${lowest(boot)} m off the ground for a build of ${build}`)
    }
  }
})

test('travellers are on the roads of a world with an odd number of vertices to a tile', () => {
  // Three vertices to a tile, as both made-up fixture worlds have: no vertex is at a tile's
  // middle, and the road is where the sampler says it is.
  assert.ok(campers(3).length > 0, 'nobody is on the road of a world with three vertices a tile')
})

test('a swimmer kicks by the frame\'s time, not by the clock', () => {
  const now = performance.now
  let clock = 5000

  performance.now = () => clock

  try {
    const character = createCharacter()
    const hip = /** @type {any} */ (character.group.children[0]).children[0]

    character.animate(FRAME, 3, 'swimming')

    const before = hip.rotation.x

    // The clock runs on while no frame time passes: nothing may move.
    clock += 700
    character.animate(0, 3, 'swimming')
    assert.equal(hip.rotation.x, before, 'the legs moved in a frame of no length')

    // The clock stands still while frame time passes: the kick goes on.
    character.animate(FRAME, 3, 'swimming')
    assert.notEqual(hip.rotation.x, before, 'the legs did not move though time passed')
  }
  finally {
    performance.now = now
  }
})
