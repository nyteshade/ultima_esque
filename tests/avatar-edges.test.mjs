// @ts-check

import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import * as THREE from 'three'
import { seaIceAt } from '../renderer/sea-ice.js'
import { createWorldSampler } from '../shared/world-sampler.mjs'
import { serveRootImports } from '../tools/fixtures/browser-root.mjs'
import { createWalkWorld } from '../tools/fixtures/walk-world.mjs'

// The avatar, the camera and the collision import `/shared/…` as the browser does; this
// lets Node resolve that, and must come before they are loaded.
serveRootImports()

const { createAvatar } = await import('../renderer/avatar.js')
const { createCameraRig, ZOOM_PRESETS } = await import('../renderer/camera.js')
const { createCollision } = await import('../renderer/collision.js')
const { createIndoorWalk } = await import('../renderer/interiors/indoor-walk.js')
const { createPropColliders } = await import('../renderer/prop-colliders.js')
const { createSea } = await import('../renderer/sea.js')

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')

/** Length of a frame at 60 frames a second, in seconds. */
const FRAME = 1 / 60

const world = createWalkWorld()
const sampler = createWorldSampler(world)
const sea = createSea(world.manifest)
const collision = createCollision(world, sampler, sea)
const { tileSizeMeters: ts, seaLevel, widthTiles, heightTiles } = world.manifest

/** Height of a floe's top and of the made-up bridges' decks, in tiles. */
const ICE_TOP = seaLevel + 0.003
const DECK = 0.05

/**
 * @param {number} x - A point, in tiles.
 * @param {number} y - A point, in tiles.
 * @returns {boolean} True where a floe bears weight.
 */
const onIce = (x, y) => sampler.heightAt(x, y) < seaLevel
  && seaIceAt(x * ts, y * ts, widthTiles * ts, heightTiles * ts) > 0.5

/**
 * Walks the avatar and gathers every notice it raises.
 *
 * @param {any} avatar - The avatar.
 * @param {number} frames - How many frames to walk for.
 * @param {{ x: number, y: number }} intent - The keys held.
 * @param {boolean} [running] - True with Shift held.
 * @returns {Set<string>} Every notice seen on the way.
 */
function walk(avatar, frames, intent, running = false) {
  const notices = new Set()

  for (let frame = 0; frame < frames; frame++) {
    avatar.update(FRAME, intent, running, 0)
    notices.add(avatar.state.notice)
  }

  return notices
}

test('the starting zoom is the eleven tiles it asks for, whatever the picture\'s shape', () => {
  for (const aspect of [0.6, 1, 16 / 9]) {
    const rig = createCameraRig(world, sampler, aspect)
    const target = new THREE.Vector3(120, 30, 125)

    assert.equal(rig.camera.aspect, aspect)
    rig.setViewWidth(ZOOM_PRESETS.middle)

    for (let frame = 0; frame < 600; frame++) {
      rig.update(FRAME, { dx: 0, dy: 0, wheel: 0 }, target)
    }

    assert.ok(
      Math.abs(rig.viewWidthTiles() - ZOOM_PRESETS.middle) < 1e-6,
      `at ${aspect} the view is ${rig.viewWidthTiles()} tiles wide`,
    )
  }

  // And the page gives the camera its shape when it makes it.
  const main = readFileSync(path.join(ROOT, 'renderer/main.js'), 'utf8')

  assert.match(main, /createCameraRig\(world, sampler, window\.innerWidth \/ window\.innerHeight\)/)
})

test('a swimmer is seen from behind at the closest zoom, the camera above the water', () => {
  // Open sea: deep for half a tile round, five times the camera's reach, and far from
  // any pole's ice.
  const far = [-0.5, -0.25, 0, 0.25, 0.5]
  let sea = null

  for (let y = 6; y < 18 && !sea; y += 0.25) {
    for (let x = 0; x < 24 && !sea; x += 0.25) {
      if (far.every((dx) => far.every((dy) => sampler.heightAt(x + dx, y + dy) < -0.15))) {
        sea = { x, y }
      }
    }
  }

  assert.ok(sea, 'the made-up world has no open sea')

  const rig = createCameraRig(world, sampler, 16 / 9)
  // A swimmer's feet are 0.55 m under the surface and its eyes 1.5 m above its feet.
  const eyes = new THREE.Vector3(sea.x * ts, seaLevel * ts - 0.55 + 1.5, sea.y * ts)

  rig.setViewWidth(0)

  for (let frame = 0; frame < 300; frame++) {
    rig.update(FRAME, { dx: 0, dy: 0, wheel: 0 }, eyes)
  }

  const camera = rig.camera.position
  const back = Math.hypot(camera.x - eyes.x, camera.z - eyes.z)
  const up = camera.y - eyes.y

  assert.ok(Math.abs(rig.distance() - 2.5) < 1e-6, `the camera is ${rig.distance()} m off`)
  assert.ok(camera.y >= seaLevel * ts + 1.2 - 1e-9, `the camera is at ${camera.y}, in the sea`)
  // The rig starts 0.55 radians above level; nothing here is in its way, so it stays.
  assert.ok(
    Math.abs(Math.atan2(up, back) - 0.55) < 0.02,
    `the camera stands ${Math.atan2(up, back)} radians above the swimmer, not behind it`,
  )
})

test('stepping from an ice floe onto the side of a bridge is a step, not a slope', () => {
  const avatar = createAvatar(world, sampler, collision, { x: 7.0, y: 0.08 }, sea)
  const heights = new Set()
  const notices = new Set()

  assert.equal(collision.groundAt(7.0, 0.08), ICE_TOP, 'the walk does not start on ice')

  for (const [frames, intent, running] of /** @type {[number, any, boolean][]} */ ([
    [100, { x: 0, y: -1 }, true], [50, { x: 1, y: -1 }, false],
  ])) {
    for (let frame = 0; frame < frames; frame++) {
      avatar.update(FRAME, intent, running, 0)
      notices.add(avatar.state.notice)
      heights.add(collision.groundAt(avatar.state.x, avatar.state.y))
    }
  }

  assert.ok(!notices.has('too steep'), 'the deck\'s side was refused as too steep')
  assert.ok(heights.has(DECK), 'the avatar never stood on the deck')
})

test('stepping from the shallows onto an ice floe is a step, not a slope', () => {
  // Find open water 0.3 to 0.5 m deep (deep enough for the floe's top to be a step up,
  // too shallow to swim in) a short step west or east of a floe.
  const stride = 0.06
  const wadeable = (/** @type {number} */ x, /** @type {number} */ y) =>
    sampler.heightAt(x, y) < -0.03 && sampler.heightAt(x, y) > -0.05 && !collision.blocked(x, y)
  /** @type {{ x: number, y: number, toward: number } | null} */
  let shore = null

  for (let row = -120; row < 120 && !shore; row++) {
    for (let column = 0; column < 1200 && !shore; column++) {
      const [x, y] = [column * 0.02, row * 0.02]

      for (const toward of [1, -1]) {
        const beside = x + toward * stride

        if (wadeable(x, y) && !onIce(x, y) && wadeable(beside, y) && onIce(beside, y)) {
          shore = { x, y, toward }
        }
      }
    }
  }

  assert.ok(shore, 'the made-up world has no floe beside shallow open water')

  const avatar = createAvatar(world, sampler, collision, shore, sea)
  const notices = new Set()
  let stoodOnIce = false

  for (let frame = 0; frame < 60 && !stoodOnIce; frame++) {
    avatar.update(FRAME, { x: shore.toward, y: 0 }, false, 0)
    notices.add(avatar.state.notice)
    stoodOnIce = onIce(avatar.state.x, avatar.state.y)
  }

  assert.ok(!notices.has('too steep'), 'the floe\'s edge was refused as too steep')
  assert.ok(stoodOnIce, `the avatar did not get onto the floe: it is at ${avatar.state.x}`)
  assert.equal(avatar.state.swimming, false)

  // Standing there, it comes up to the floe's top.
  for (let frame = 0; frame < 60; frame++) {
    avatar.update(FRAME, { x: 0, y: 0 }, false, 0)
  }

  // The floe lies in the sea's surface, so its top is where that stands here.
  assert.ok(Math.abs(
    avatar.state.altitude - collision.groundAt(avatar.state.x, avatar.state.y) * ts,
  ) < 0.001)
})

test('a hillside too steep to climb is still refused', () => {
  const steep = /** @type {any} */ ({
    ...sampler,
    heightAt: (/** @type {number} */ x) => 0.5 + Math.max(0, x - 5) * 2,
    blockedAt: () => 0,
    terrainAt: () => 5,
    speedClassAt: () => 0,
  })
  const bare = { ...world, manifest: { ...world.manifest, landmarks: [], bridges: [] } }
  const hill = createCollision(bare, steep, sea)
  const avatar = createAvatar(bare, steep, hill, { x: 4.5, y: 12 }, sea)
  const notices = walk(avatar, 120, { x: 1, y: 0 }, true)

  assert.ok(notices.has('too steep'))
  assert.ok(avatar.state.x < 5.2, `the avatar climbed to ${avatar.state.x}`)
})

test('a frame of no length leaves the avatar\'s speed what it was', () => {
  const avatar = createAvatar(world, sampler, collision, { x: 0.6, y: 12.3 }, sea)

  walk(avatar, 30, { x: 1, y: 0 })

  const before = { ...avatar.state }

  assert.ok(before.speed > 0)
  avatar.update(0, { x: 1, y: 0 }, false, 0)
  assert.equal(avatar.state.speed, before.speed)
  assert.equal(avatar.state.x, before.x)
  assert.equal(avatar.state.altitude, before.altitude)

  // And from a standing start, with the first frame of no length, it is standing still.
  const fresh = createAvatar(world, sampler, collision, { x: 0.6, y: 12.3 }, sea)

  fresh.update(0, { x: 1, y: 0 }, true, 0)
  assert.equal(fresh.state.speed, 0)
})

test('a frame of no length leaves the speed of a walk indoors what it was', () => {
  /** @type {number[]} */
  const posed = []
  const walker = createIndoorWalk(/** @type {any} */ ({
    mesh: { position: { set: () => {} }, rotation: {} },
    pose: (/** @type {number} */ _dt, /** @type {number} */ speed) => posed.push(speed),
  }))
  const room = /** @type {any} */ ({ blocked: () => false })

  walker.update(FRAME, { x: 1, y: 0 }, false, 0, room)

  const before = walker.speed()

  assert.ok(before > 0)
  walker.update(0, { x: 1, y: 0 }, false, 0, room)
  assert.equal(walker.speed(), before)
  assert.ok(posed.every(Number.isFinite), `the figure was posed at ${posed}`)
})

test('asking what is within an endless reach of a point comes back with an answer', () => {
  // In a process of its own, so that a search that never ends fails the test instead of
  // hanging the run.
  const script = `
    import { serveRootImports } from './tools/fixtures/browser-root.mjs'
    import { createWalkWorld } from './tools/fixtures/walk-world.mjs'
    serveRootImports()
    const { createPropColliders } = await import('./renderer/prop-colliders.js')
    const world = createWalkWorld()
    const near = createPropColliders(world)
    const bare = createPropColliders({ ...world, manifest: { ...world.manifest, models: [] } })
    console.log(JSON.stringify([
      near(3.3, 4.4, Infinity), near(3.3, 4.4, 1e12), near(-70.5, 1e6, 1e300),
      near(3.3, 4.4, -Infinity), near(3.3, 4.4, NaN), bare(3.3, 4.4, Infinity),
    ]))
  `
  const run = spawnSync(process.execPath, ['--input-type=module', '-e', script], {
    cwd: ROOT, timeout: 20000, encoding: 'utf8',
  })

  assert.equal(run.error, undefined, 'the search did not come back in twenty seconds')
  assert.equal(run.status, 0, run.stderr)
  assert.deepEqual(JSON.parse(run.stdout), [true, true, true, false, false, false])
})

test('a prop as wide as a record can make it is found from the chunk beside its own', () => {
  // One boulder of the largest scale, right at the east edge of the first chunk.
  const chunkTiles = 8
  const bytes = /** @type {number[]} */ ([])
  const record = (/** @type {number} */ localX) => {
    // model 0, local x and z as sixteenths, rotation, scale (255 is the largest), tint.
    const x = Math.round(localX * 65536)

    bytes.push(0, 0, x & 255, x >> 8, 0, 128, 0, 255, 128, 0)
  }

  record(0.999)

  const manifest = {
    ...world.manifest,
    widthTiles: chunkTiles * 2,
    heightTiles: chunkTiles * 2,
    chunkTiles,
    models: ['boulder_a'],
    propChunks: [
      { cx: 0, cy: 0, offset: 0, count: 1 }, { cx: 1, cy: 0, offset: 10, count: 0 },
      { cx: 0, cy: 1, offset: 10, count: 0 }, { cx: 1, cy: 1, offset: 10, count: 0 },
    ],
  }
  const near = createPropColliders(/** @type {any} */ ({
    manifest, props: Uint8Array.from(bytes).buffer,
  }))
  // The boulder is 1.05 m at scale 1 and 4.2 m at scale 4: 0.42 tiles. Its middle is at
  // x = 7.992, so it reaches to 8.412, into the next chunk.
  const edge = chunkTiles * 0.999 + 1.05 * 4 / ts

  assert.ok(near(edge - 0.01, 4, 0), 'the boulder is not solid at its own east edge')
  assert.ok(!near(edge + 0.01, 4, 0))
})
