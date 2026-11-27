// @ts-check

import * as THREE from 'three'
import { mulberry32 } from '../../../shared/rng.mjs'
import { covering } from '../coverage.mjs'
import { fakeDocument } from '../fake-canvas.mjs'
import { table } from '../table.mjs'

/** Seed for the stand-in for `Math.random`, which the lightning draws its strikes from. */
const SEED_CHANCE = 911

/** The kinds of weather, in the order `next` steps through them. */
const KINDS = 5

/**
 * Frames that turn one kind of weather into the next before any is looked at, each the
 * longest step (frame-step.js): 36 seconds, four of weather.js's turns, after which six
 * millionths of the gap are left (`Math.exp(-12)`). Under the storm, lightning strikes
 * within the frames looked at after this many; the fixture fails if it does not.
 */
const TURN_FRAMES = 360
const TURN_FRAME_SECONDS = 0.1

/** Frames looked at under each kind of weather, each this long, in seconds. */
const FRAMES = 96
const FRAME_SECONDS = 1 / 20

/** Hours the clock is set on between frames, so the frames go twice round the day. */
const HOURS_ON = 0.5

/**
 * How arid the country is, 0–1. The first half of the frames are in country that gets its
 * rain, so the weather stays what it is; the rest take these in turn, and dry country
 * wears the weather away toward clear as weather.js has it.
 */
const DRY = [0.3, 1, 0.6, 0]

/** @param {THREE.Color} color @returns {number[]} Its three channels, in linear light. */
const rgb = (color) => [color.r, color.g, color.b]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/atmosphere.js',
  tracked: true,
  async build() {
    // The weather's modules make canvases as they load, and the lightning and the weather
    // draw from `Math.random`. Both are stood in for while the answers are gathered, so the
    // modules run unchanged and the fixture comes out the same every time.
    const fake = fakeDocument()
    const chance = Math.random

    Math.random = mulberry32(SEED_CHANCE)

    try {
      const { createAtmosphere } = await import('../../../renderer/atmosphere.js')
      const { WEATHER } = await import('../../../renderer/weather/weather.js')
      /** @type {{ args: unknown[], air: object }[]} */
      const frames = []

      for (let kind = 0; kind < KINDS; kind++) {
        const atmosphere = createAtmosphere({
          lightDirection: new THREE.Vector3(),
          rig: /** @type {any} */ ({ camera: new THREE.PerspectiveCamera(), yaw: () => 0 }),
          onThunder: () => {},
          map: { width: 5120, depth: 5120 },
        })

        for (let step = 0; step < kind; step++) {
          atmosphere.weather.next()
        }

        for (let frame = 0; frame < TURN_FRAMES; frame++) {
          atmosphere.advance(TURN_FRAME_SECONDS, 0, 0)
        }

        for (let frame = 0; frame < FRAMES; frame++) {
          const dry = frame < FRAMES / 2 ? 0 : DRY[frame % DRY.length]

          atmosphere.daylight.skip(HOURS_ON)

          const air = atmosphere.advance(FRAME_SECONDS, 0, dry)

          frames.push({
            args: [air.light.hour, air.light.days, { ...air.conditions }, air.flash, dry],
            air: {
              dim: air.dim,
              sunLevel: air.sunLevel,
              skyLevel: air.skyLevel,
              haze: rgb(air.haze),
              dust: air.dust,
            },
          })
        }
      }

      const answers = new Map(frames.map((frame) => [JSON.stringify(frame.args), frame.air]))

      return {
        constants: { clear: { ...WEATHER.clear } },
        groups: {
          air: covering('air', table(
            (...args) => answers.get(JSON.stringify(args)),
            frames.map((frame) => frame.args),
          ), {
            'the sky is clear': [90, (_air, args) => args[2].gray === 0],
            'the sky is overcast': [90, (_air, args) => args[2].gray > 0.9],
            'lightning lights the sky': [5, (_air, args) => args[3] > 0],
            'sand is in the air': [20, (air) => air.dust > 0],
            'it is night': [100, (air) => air.dim < 0.1],
          }),
        },
      }
    }
    finally {
      Math.random = chance
      fake.remove()
    }
  },
}
