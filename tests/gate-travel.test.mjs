// @ts-check

// The two rules a drawing side calls each frame for the gates: `createGateTravel`, which
// carries a traveller through, and `gateLights`, which says what there is to draw. The
// rules they join are held in `waystone-gates.test.mjs`.

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { FADE_IN_SECONDS, FADE_OUT_SECONDS } from '../renderer/gate-crossing.js'
import {
  GATE_LIFT, GATE_SEEN_FROM, gateLights, LAMP_FULL, WAVER,
} from '../renderer/gate-light.js'
import { createGateTravel } from '../renderer/gate-travel.js'
import { gateRings, gateSky, gateState } from '../renderer/waystone-gates.js'

/** Length of a frame at 60 frames a second, in seconds. */
const FRAME = 1 / 60

/** A map of 64 tiles of 10 m, flat, dry and open, with sixteen stones along two rows. */
const manifest = {
  widthTiles: 64,
  heightTiles: 64,
  tileSizeMeters: 10,
  seaLevel: 0,
  landmarks: Array.from({ length: 16 }, (_, index) => ({
    model: 'waystone',
    name: `Waystone ${index + 1}`,
    x: 2.5 + (index % 8) * 8,
    y: index < 8 ? 10.5 : 40.5,
    height: 0.5,
  })),
}
const sampler = { heightAt: () => 0.5, blockedAt: () => 0 }
const rings = gateRings(manifest.landmarks, 8)

/** The sky deep in the second night of the month, and at noon. */
const night = { sunHeight: -0.8, moonHeight: 0.8, moonPhase: 1.9 / 8 }
const noon = { sunHeight: 0.9, moonHeight: -0.9, moonPhase: 1.5 / 8 }

test('the sky the gates go by is the heights of the sun and the moon and the phase', () => {
  const light = { sun: { y: -0.3 }, moon: { y: 0.3 }, moonPhase: 0.4, hour: 20 }

  assert.deepEqual(gateSky(light), { sunHeight: -0.3, moonHeight: 0.3, moonPhase: 0.4 })
})

test('a traveller who walks into an open gate is set down beside the stone it leads to', () => {
  const travel = createGateTravel(manifest, sampler, rings)
  const nowhere = () => false
  const from = rings.stones[4]
  const { destination } = gateState(rings, 4, night)
  const to = rings.stones[destination]
  const walker = { x: from.x, y: from.y - 1, heading: 0, flying: false, swimming: false }
  let arrivals = 0
  let darkest = 0

  assert.ok(destination >= 0 && destination !== 4)

  // Two seconds: three tenths of one walking to the stone, the rest standing.
  for (let frame = 0; frame < 120; frame++) {
    if (arrivals === 0) {
      walker.y = Math.min(from.y - 0.1, walker.y + 0.05)
    }

    const step = travel.update(FRAME, walker, night, 22, nowhere)

    darkest = Math.max(darkest, step.dark)

    if (step.arrival) {
      arrivals++
      Object.assign(walker, step.arrival)
      assert.equal(step.dark, 1, 'they cross once the view is black')
    }
    else if (arrivals === 0) {
      assert.equal(step.notice, `The gate leads to ${to.name} tonight`)
    }
  }

  assert.equal(arrivals, 1)
  assert.equal(darkest, 1)
  assert.ok(Math.hypot(walker.x - to.x, walker.y - to.y) * manifest.tileSizeMeters < 4)
  assert.equal(walker.heading, 0, 'they walk on the way they were walking')
  // The fades are over, and standing where they were set down does not take them back.
  assert.ok(120 * FRAME > 0.3 + FADE_OUT_SECONDS + FADE_IN_SECONDS)
  assert.deepEqual(travel.state(), { stage: 'free', dark: 0, bound: -1, held: -1 })
})

test('a gate takes nobody by day, in flight, or where nothing can stand at the far stone', () => {
  const from = rings.stones[4]
  const at = { x: from.x, y: from.y - 0.1, heading: 0, flying: false, swimming: false }
  /** @type {[string, typeof at, typeof night, (x: number, y: number) => boolean][]} */
  const refused = [
    ['by day', at, noon, () => false],
    ['flying', { ...at, flying: true }, night, () => false],
    ['swimming', { ...at, swimming: true }, night, () => false],
    ['with the far stone walled in', at, night, () => true],
  ]

  for (const [why, walker, sky, blocked] of refused) {
    const travel = createGateTravel(manifest, sampler, rings)

    for (let frame = 0; frame < 90; frame++) {
      const step = travel.update(FRAME, walker, sky, 12, blocked)

      assert.equal(step.arrival, null, why)
      assert.equal(step.dark, 0, why)
      assert.equal(step.stone, 4)
    }
  }

  // And far from any stone there is nothing to say.
  const travel = createGateTravel(manifest, sampler, rings)

  assert.equal(travel.update(FRAME, { ...at, y: 25 }, night, 22, () => false).notice, '')
})

test('the gates are drawn open by night, at the copy of each stone nearest the viewer', () => {
  assert.deepEqual(gateLights(manifest, rings, 2.5, 10.75, noon, 0), { gates: [], lamp: null })

  const lights = gateLights(manifest, rings, 2.5, 10.75, night, 3)

  assert.equal(lights.gates.length, 16)
  assert.equal(lights.lamp?.stone, 0)
  assert.deepEqual(lights.lamp?.position, lights.gates[0].position)
  assert.equal(lights.lamp?.intensity, LAMP_FULL * lights.gates[0].light)
  assert.deepEqual(lights.gates[0].position, [25, 0.5 * 10 + GATE_LIFT, 105])

  for (const gate of lights.gates) {
    assert.ok(gate.light >= 1 - 2 * WAVER && gate.light <= 1, `a light of ${gate.light}`)
    assert.deepEqual(gate.color, gate.glow.map((part) => part * gate.light))
  }

  // One map east and two maps south the same gates are drawn, about the viewer there.
  const across = gateLights(manifest, rings, 2.5 + 64, 10.75 + 128, night, 3)

  assert.equal(across.lamp?.stone, 0)
  assert.deepEqual(across.gates[0].position, [25 + 640, 0.5 * 10 + GATE_LIFT, 105 + 1280])
  assert.deepEqual(across.gates.map((gate) => gate.meters), lights.gates.map((gate) => gate.meters))

  // The stone in the last column is nearer round the map's edge than across it.
  assert.equal(lights.gates[7].position[0], (58.5 - 64) * 10)

  // On tiles of 40 m the far row of stones is beyond the distance gates are drawn from.
  const wide = gateLights({ ...manifest, tileSizeMeters: 40 }, rings, 2.5, 10.75, night, 3)

  assert.ok(wide.gates.length > 0 && wide.gates.length < 16)
  assert.ok(wide.gates.every((gate) => gate.meters < GATE_SEEN_FROM))
})
