// @ts-check

import * as THREE from 'three'
import { createCollision } from '../../../renderer/collision.js'
import { createDaylight } from '../../../renderer/daylight.js'
import {
  GATE_HEIGHT, GATE_LIFT, GATE_SEEN_FROM, GATE_WIDTH, gateLights, LAMP_DECAY, LAMP_FULL,
  LAMP_REACH, WAVER, WAVER_RATE,
} from '../../../renderer/gate-light.js'
import { createGateTravel } from '../../../renderer/gate-travel.js'
import { LUNAR_DAYS } from '../../../renderer/moon.js'
import { createSea } from '../../../renderer/sea.js'
import { gateRings, gateSky, gateState } from '../../../renderer/waystone-gates.js'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { GATE_HOURS, skyAt } from '../gate-worlds.mjs'
import { cross } from '../inputs.mjs'
import { table } from '../table.mjs'
import { createWalkWorld } from '../walk-world.mjs'

/** Length of a frame at 60 frames a second, in seconds. */
const FRAME = 1 / 60

/**
 * Where the seventeen waystones stand on the made-up walking world, in tiles, in the order
 * of their numbers: two rings of eight and one left over, which has no gate. The eighth
 * and the sixteenth stand out at sea, with nowhere round them to set a traveller down;
 * the rest stand on open ground.
 */
const STONES = [
  [1.5, 10.5], [2.5, 12.5], [0.5, 14.5], [6.5, 7.5], [9.5, 4.5], [11.5, 0.5], [5.5, 18.5],
  [12.5, 13.5],
  [17.5, 10.5], [20.5, 11.5], [22.5, 9.5], [16.5, 19.5], [18.5, 21.5], [7.5, 19.5],
  [11.5, 22.5], [20.5, 3.5],
  [23.5, 13.5],
]

/** The stone left over from the rings, as its place among the stones. */
const LEFT_OVER = 16

/** The stones that stand out at sea, as their places in the rings. */
const AT_SEA = [7, 15]

/** Hours of the day the sessions are held at: deep night, noon, and dusk as the gates open. */
const NIGHT = 22
const NOON = 12
const DUSK = 18.2

/**
 * One stretch of a session among the gates.
 *
 * @typedef {object} Leg
 * @property {number} frames - How many frames it lasts.
 * @property {number} [dt] - Length of each frame, in seconds. Left out, `FRAME`.
 * @property {[number, number]} [by] - How far the traveller walks in the stretch, in
 *   tiles across and down. Left out, they stand.
 * @property {number} [hour] - The hour of the day. Left out, `NIGHT`.
 * @property {boolean} [flying] - True while they fly.
 * @property {boolean} [swimming] - True while they swim.
 */

/**
 * @param {number} stone - A stone's place in the rings.
 * @param {number} days - Midnights since the daylight's first morning.
 * @param {Leg[]} more - What follows walking into the stone's gate and standing in it.
 * @returns {{ stone: number, days: number, legs: Leg[] }} A session that begins 6 m up
 *   the map from the stone and walks 5 m down the map into its gate.
 */
const into = (stone, days, more) =>
  ({ stone, days, legs: [{ frames: 60, by: [0, 0.5] }, ...more] })

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/gate-travel.js',
  tracked: true,
  build() {
    const world = createWalkWorld()
    const sampler = createWorldSampler(world)
    const collision = createCollision(world, sampler, createSea(world.manifest))
    const landmarks = STONES.map(([x, y], index) => ({
      model: 'waystone', name: `Waystone ${index + 1}`, x, y, height: sampler.heightAt(x, y),
    }))
    const manifest = { ...world.manifest, landmarks }
    const rings = gateRings(landmarks, LUNAR_DAYS)
    const nights = Array.from({ length: LUNAR_DAYS }, (_, days) => days)
    const dry = rings.stones.map((_, stone) => stone)
      .filter((stone) => !AT_SEA.includes(stone) && stone !== LEFT_OVER)
    /**
     * @param {(destination: number) => boolean} wanted - What the gate must lead to.
     * @returns {[number, number]} The first dry stone and night whose gate leads so.
     */
    const leading = (wanted) => {
      for (const days of nights) {
        for (const stone of dry) {
          const sky = gateSky(lightAt(...clock(NIGHT, days)))

          if (wanted(gateState(rings, stone, sky).destination)) {
            return [stone, days]
          }
        }
      }

      throw new Error('no gate of the made-up stones leads as a session needs')
    }
    const [onward, onwardNight] = leading((to) => to >= 0 && !AT_SEA.includes(to))
    const [toSea, seaNight] = leading((to) => AT_SEA.includes(to))
    /** @type {Record<string, { stone: number, days: number, legs: Leg[] }>} */
    const sessions = {
      'into an open gate by night, out at the far stone, on and back into that one': into(
        onward, onwardNight, [
          { frames: 80 }, { frames: 40, by: [0, 0.6] }, { frames: 20 },
          // Back the way they came, into the gate they arrived beside.
          { frames: 80, by: [0, -1.1] }, { frames: 90 },
        ]),
      'through a gate by day, which is shut and says when it opens': {
        stone: onward,
        days: onwardNight,
        legs: [
          { frames: 60, by: [0, 0.5], hour: NOON }, { frames: 40, hour: NOON },
          { frames: 40, by: [0, 0.5], hour: NOON },
        ],
      },
      'at dusk, the gate only part open and taking nobody yet': {
        stone: onward,
        days: onwardNight,
        legs: [{ frames: 60, by: [0, 0.5], hour: DUSK }, { frames: 50, hour: DUSK }],
      },
      'flying and then swimming through an open gate, which takes only those on foot': {
        stone: onward,
        days: onwardNight,
        legs: [
          { frames: 60, by: [0, 0.5], flying: true }, { frames: 40, flying: true },
          { frames: 40, swimming: true }, { frames: 5 },
        ],
      },
      'into a gate that leads to a stone out at sea, with nowhere to be set down': into(
        toSea, seaNight, [{ frames: 80 }]),
      'to the stone left over from the rings, where no gate stands': into(
        LEFT_OVER, onwardNight, [{ frames: 60 }]),
      'frames of lengths no clock should give in the middle of a crossing': into(
        onward, onwardNight, [
          { frames: 10 }, { frames: 3, dt: NaN }, { frames: 3, dt: Infinity },
          { frames: 3, dt: -FRAME }, { frames: 2, dt: 3600 }, { frames: 60 },
        ]),
    }
    /** @type {Record<string, import('../table.mjs').FixtureCase[]>} */
    const groups = {}
    const every = /** @type {import('../table.mjs').FixtureCase[]} */ ([])

    for (const [name, { stone, days, legs }] of Object.entries(sessions)) {
      const travel = createGateTravel(manifest, sampler, rings)
      const at = { x: STONES[stone][0], y: STONES[stone][1] - 0.6, heading: 0 }

      groups[`travel: ${name}`] = legs.flatMap((leg) => {
        const { frames, dt = FRAME, by = [0, 0], hour = NIGHT } = leg
        const flying = leg.flying ?? false
        const swimming = leg.swimming ?? false
        const sky = skyAt(hour, days)

        return Array.from({ length: frames }, () => {
          at.x += by[0] / frames
          at.y += by[1] / frames
          // The way they walk is the way they face; standing, they face as they did.
          at.heading = by[0] === 0 && by[1] === 0 ? at.heading : Math.atan2(by[0], by[1])

          const args = [dt, at.x, at.y, at.heading, flying, swimming, ...sky, hour]
          const step = travel.update(
            dt, { ...at, flying, swimming },
            { sunHeight: sky[0], moonHeight: sky[1], moonPhase: sky[2] }, hour, collision.blocked,
          )

          if (step.arrival) {
            Object.assign(at, step.arrival)
          }

          return { args: /** @type {unknown[]} */ (encodeValue(args)),
            result: encodeValue({ ...step, ...travel.state() }) }
        })
      })
      every.push(...groups[`travel: ${name}`])
    }

    covering('travel', every, {
      'the traveller is set down beside the far stone': [3, (step) => step.arrival !== null],
      'the view is fading out': [80, (step) => step.stage === 'str:leaving'],
      'the view is fading in': [100, (step) => step.stage === 'str:arriving'],
      'the HUD says where the gate leads': [200, (step) => /leads to/.test(step.notice)],
      'the HUD says when the gate opens': [60, (step) => /opens at moonrise/.test(step.notice)],
      'the HUD says no gate stands at the stone': [60, (step) => /No gate/.test(step.notice)],
      'the traveller stands in a gate that does not take them': [150, (step, [, , , , flying]) =>
        step.meters < 2.4 && step.stage === 'str:free' && step.held < 0 && !flying],
      'a frame has a length no clock should give': [9, (_, [dt]) => !(dt >= 0 && dt <= 0.1)],
    })

    const viewers = cross(
      nights, [NIGHT, DUSK, NOON], [[1.5, 10.9], [23.9, 0.2], [12, 12]], [0, 7.3],
    )

    return {
      stones: encodeValue(STONES),
      month: LUNAR_DAYS,
      groups: {
        ...groups,
        // Asked by the hour and the days the daylight itself counts, which do not begin
        // at nothing: `clock` turns a night of the sessions into them.
        gateSky: table((hour, days) => {
          const sky = gateSky(lightAt(hour, days))

          return [sky.sunHeight, sky.moonHeight, sky.moonPhase]
        }, cross(GATE_HOURS, nights).map(([hour, night]) =>
          clock(/** @type {number} */ (hour), /** @type {number} */ (night)))),
        // The same stones seen on a map of longer tiles, where some are too far to draw.
        gateLights: covering('gateLights', table(
          (tileSizeMeters, hour, days, x, y, seconds) => gateLights(
            { ...manifest, tileSizeMeters }, rings, x, y, gateSky(lightAt(hour, days)), seconds,
          ),
          cross([10, 90], viewers).map(([size, viewer]) => {
            const [night, hour, place, seconds] = /** @type {any[]} */ (viewer)

            return [size, ...clock(hour, night), ...place, seconds]
          }),
        ), {
          'no gate is seen': [40, (lights) => lights.gates.length === 0 && lights.lamp === null],
          'every gate that leads somewhere is seen': [20, (lights) => lights.gates.length === 16],
          'some gates are too far to draw': [20, (lights) =>
            lights.gates.length > 0 && lights.gates.length < 16],
          'the gates are part open': [20, (lights) =>
            lights.gates.length > 0 && lights.gates[0].light < 0.7],
          'the lamp is not at the first gate seen': [10, (lights) =>
            lights.lamp !== null && lights.lamp.stone !== lights.gates[0].stone],
        }),
        figures: table(() => ({
          gateWidth: GATE_WIDTH,
          gateHeight: GATE_HEIGHT,
          gateLift: GATE_LIFT,
          gateSeenFrom: GATE_SEEN_FROM,
          lampFull: LAMP_FULL,
          lampReach: LAMP_REACH,
          lampDecay: LAMP_DECAY,
          waverRate: WAVER_RATE,
          waver: WAVER,
        }), [[]]),
      },
    }
  },
}

/**
 * The light at every moment `clock` has been asked for, by the hour and the days the
 * daylight said it was: `lightAt` finds it again without working the clock a second way.
 *
 * @type {Map<string, import('../../../renderer/daylight.js').Daylight>}
 */
const LIGHTS = new Map()

/**
 * @param {number} hour - An hour of the day, 0–24.
 * @param {number} night - Midnights since the daylight's first morning, as `skyAt` in
 *   `gate-worlds.mjs` counts them.
 * @returns {[number, number]} The hour and the whole days the daylight itself says it is
 *   then: what `Daylight::at` in Rust is asked by.
 */
function clock(hour, night) {
  const daylight = createDaylight(new THREE.Vector3())
  // The daylight starts at 10 in the morning.
  const since = 24 * night + hour - 10

  daylight.skip(since < 0 ? since + 24 : since)

  const light = daylight.update(0)

  LIGHTS.set(`${light.hour} ${light.days}`, light)

  return [light.hour, light.days]
}

/**
 * @param {number} hour - The hour of the day, 0–24, as `clock` gave it.
 * @param {number} days - Whole days that have passed, as `clock` gave them.
 * @returns {import('../../../renderer/daylight.js').Daylight} The light then.
 */
function lightAt(hour, days) {
  const light = LIGHTS.get(`${hour} ${days}`)

  if (!light) {
    throw new Error(`the light at ${hour} on day ${days} was never worked out`)
  }

  return light
}
