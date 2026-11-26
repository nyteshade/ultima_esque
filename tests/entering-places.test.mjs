// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { serveRootImports } from '../tools/fixtures/browser-root.mjs'
import { fakeDocument } from '../tools/fixtures/fake-canvas.mjs'

// The rooms import `/shared/…` as the browser does; this lets Node resolve that, and
// must come before they are loaded.
serveRootImports()

// The furniture paints its textures on a canvas as soon as it is loaded; this stands in
// for the page's document while it does.
const page = fakeDocument()

const { standingRoom } = await import('../renderer/interiors/standing-room.js')
const { PLANS } = await import('../renderer/interiors/plans.js')
const { REGIONAL } = await import('../renderer/interiors/climate.js')

page.remove()

/** Every climate a town or village can be built for. */
const CLIMATES = Object.keys(REGIONAL)

/** Seeds tried for each place that lays itself out by seed. */
const SEEDS = [1, 2, 3, 733, 1234, 99991, 2147483647]

/** Spacing of the points tried when walking a place, in meters: half the avatar's radius. */
const STEP = 0.21

/**
 * The share of a place's open floor that can be walked to from where the avatar appears.
 *
 * @param {(x: number, z: number) => boolean} blocked - True where the avatar can't stand.
 * @param {{ x: number, z: number }} spawn - Where the avatar appears.
 * @param {number} halfW - Half the place's width, in meters.
 * @param {number} halfD - Half the place's depth, in meters.
 * @returns {number} Reached points over open points, 0–1.
 */
function shareReached(blocked, spawn, halfW, halfD) {
  const columns = Math.floor(halfW * 2 / STEP)
  const rows = Math.floor(halfD * 2 / STEP)
  const open = (/** @type {number} */ c, /** @type {number} */ r) =>
    c >= 0 && r >= 0 && c <= columns && r <= rows
    && !blocked(spawn.x + (c - Math.round(columns / 2)) * STEP, -halfD + r * STEP)
  const startRow = Math.round((spawn.z + halfD) / STEP)
  const seen = new Set([`${Math.round(columns / 2)},${startRow}`])
  const queue = [[Math.round(columns / 2), startRow]]
  let total = 0

  for (let c = 0; c <= columns; c++) {
    for (let r = 0; r <= rows; r++) {
      total += open(c, r) ? 1 : 0
    }
  }

  while (queue.length > 0) {
    const [c, r] = /** @type {number[]} */ (queue.pop())

    for (const [dc, dr] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
      const key = `${c + dc},${r + dr}`

      if (!seen.has(key) && open(c + dc, r + dr)) {
        seen.add(key)
        queue.push([c + dc, r + dr])
      }
    }
  }

  return seen.size / total
}

test('whoever enters a place can walk to most of it from where they appear', () => {
  let entered = 0

  for (const [name, plan] of Object.entries(PLANS)) {
    for (const seed of SEEDS) {
      for (const climate of CLIMATES) {
        const room = /** @type {any} */ (plan)(seed, climate)
        const { blocked, spawn } = standingRoom(room)
        const place = `${name}@${seed}@${climate}`
        const share = shareReached(blocked, spawn, room.w / 2, room.d / 2)

        assert.equal(blocked(spawn.x, spawn.z), false, `${place}: appears inside something`)
        // Furniture may fence off a corner, but not the visitor.
        assert.ok(share > 0.9, `${place}: only ${share} of the floor can be reached`)
        entered += 1
      }
    }
  }

  assert.equal(entered, Object.keys(PLANS).length * SEEDS.length * CLIMATES.length)
  assert.ok(entered >= 11 * SEEDS.length)
})

test('a plan with something solid where the avatar appears is refused by name', () => {
  const plan = {
    title: 'cell', w: 6, d: 6, h: 3, wall: '#fff', floor: '#fff',
    items: [{ parts: [], collider: { x: 0, z: 0.6, hw: 0.4, hd: 0.4 } }],
  }

  assert.throws(
    () => standingRoom(/** @type {any} */ (plan)),
    /The cell has something solid at 0,0.6/,
  )
})
