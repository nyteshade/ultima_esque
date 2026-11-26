// @ts-check

import { createMoonFace, LUNAR_DAYS } from '../../../renderer/moon.js'
import { fakeDocument } from '../fake-canvas.mjs'
import { seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn phases, and how many are drawn. */
const SEED_PHASES = 891
const DRAWN = 120

/**
 * Phases of the moon at its turns: new, the quarters to the last place either side, full
 * and the last moment before new again.
 */
const TURNS = [
  0, 0.125, 0.24999999999999997, 0.25, 0.25000000000000006, 0.375, 0.49999999999999994, 0.5,
  0.625, 0.7499999999999999, 0.75, 0.7500000000000001, 0.875, 0.9999999999999999,
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/moon.js',
  tracked: true,
  build() {
    const fake = fakeDocument()
    const face = createMoonFace()
    const [canvas] = fake.canvases

    fake.remove()

    /**
     * Draws the face at a phase and reads back the shapes it filled.
     *
     * @param {number} phase - Phase of the moon, 0–1.
     * @returns {{ name: string, args: unknown[], fillStyle: unknown }[]} The calls made.
     */
    const drawn = (phase) => {
      canvas.calls.length = 0
      face.draw(phase)

      return [...canvas.calls]
    }
    const first = drawn(0.4)
    const [limb, ...seas] = first.filter((call) => call.name === 'arc')

    return {
      constants: {
        LUNAR_DAYS,
        size: canvas.width,
        center: limb.args.slice(0, 2),
        radius: limb.args[2],
        lit: `str:${limb.fillStyle}`,
        sea: `str:${seas[0].fillStyle}`,
        seas: seas.map((sea) => sea.args.slice(0, 3)),
      },
      groups: {
        face: table((phase) => {
          const calls = drawn(phase)
          const arc = /** @type {any} */ (calls.find((call) => call.name === 'arc'))
          const ellipse = /** @type {any} */ (calls.find((call) => call.name === 'ellipse'))

          return {
            // True when the lit limb is the left half of the disc.
            limbOnTheLeft: arc.args[5],
            // Half the width of the terminator's ellipse, in canvas pixels.
            terminatorHalfWidth: ellipse.args[2],
            // True when the terminator is drawn round by the right of the disc.
            terminatorByTheRight: ellipse.args[7],
          }
        }, [
          ...TURNS.map((phase) => [phase]),
          ...seeded(SEED_PHASES, DRAWN, (random) => [random()]),
        ]),
      },
    }
  },
}
