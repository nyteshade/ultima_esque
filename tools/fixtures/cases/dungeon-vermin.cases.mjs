// @ts-check

import { createVerminRun } from '../../../renderer/interiors/dungeon/vermin-run.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { encodeValue } from '../encode.mjs'
import { NO_LENGTHS } from '../frame-lengths.mjs'
import { boxedYard } from '../plan-facts.mjs'

/**
 * Frames in each scripted run, and how often everything is recorded. The runs are kept
 * short: where a rat is feeds the next frame through a sine and a cosine, so the last
 * place of a long run would drift past what the two languages' sines agree to.
 */
const FRAMES = 150
const RECORD_EVERY = 3

/**
 * Frame lengths a run mixes, in seconds: quick and slow frames, the longest step, a stall
 * past it (taken as the longest step), no time at all, and what no clock should give.
 */
const FRAME_LENGTHS = [
  1 / 120, 1 / 60, 1 / 60, 1 / 30, 1 / 30, 0.1, 0.25, 0, ...NO_LENGTHS,
]

/** Middles of the chambers of a made-up level, in meters. */
const DENS = [
  { x: -30, z: -30 }, { x: -10, z: -28 }, { x: 14, z: -30 }, { x: 30, z: -6 }, { x: 6, z: 2 },
  { x: -22, z: 10 }, { x: -2, z: 26 }, { x: 26, z: 30 }, { x: -34, z: 34 },
]

/** Rock standing in it, as `[x, z, half width, half depth]`, in meters. */
const ROCK = [[-20, -30, 2, 9], [4, -14, 9, 2], [6, 5, 1, 1], [-22, 18, 6, 2], [10, 28, 2, 6]]

/**
 * Runs a level's bats and rats through a script and records them every few frames.
 *
 * @param {number} seed - The level's seed, and the seed of what its rats decide.
 * @param {{ x: number, z: number }[]} dens - Middles of its chambers.
 * @returns {{ args: unknown[], result: unknown }} The script, the bats and rats as they
 *   start, and for each recorded frame every bat as `[x, y, z, turn, flap]` and every
 *   rat as `[x, z, turn, rest]`.
 */
function run(seed, dens) {
  const script = mulberry32(seed + 7)
  const vermin = createVerminRun(dens, boxedYard(40, 40, ROCK), seed, mulberry32(seed + 1))
  const first = {
    bats: vermin.bats.map((bat) => [bat.den.x, bat.den.z, bat.lane, bat.height, bat.pace, bat.at]),
    rats: vermin.rats.map((rat) => [rat.den.x, rat.den.z, rat.x, rat.z, rat.turn, rat.rest]),
  }
  const steps = []
  const frames = []

  for (let frame = 0; frame < FRAMES; frame++) {
    const dt = FRAME_LENGTHS[Math.floor(script() * FRAME_LENGTHS.length)]

    steps.push(dt)
    vermin.update(dt)

    if (frame % RECORD_EVERY === 0) {
      frames.push({
        bats: vermin.bats.map((bat) => [bat.x, bat.y, bat.z, bat.turn, bat.flap]),
        rats: vermin.rats.map((rat) => [rat.x, rat.z, rat.turn, rat.rest]),
      })
    }
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue(
      [dens.map(({ x, z }) => [x, z]), ROCK, seed, seed + 1, steps, RECORD_EVERY],
    )),
    result: encodeValue({ first, frames }),
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/dungeon/vermin-run.js',
  tracked: true,
  build() {
    const runs = [
      ...[3511, 3512, 3513, 3514, 3515, 3516].map((seed) => run(seed, DENS)),
      run(38, DENS.slice(0, 3)),
      // A level's seed as `planLevel` gives it: past what 32 bits hold.
      run(4294967295 * 31 + 3, DENS),
      run(5, []),
    ]
    const all = /** @type {any[]} */ (runs)
    const seen = {
      'a chamber has bats': all.filter((entry) => entry.result.first.bats.length > 0).length,
      'a chamber has a rat': all.filter((entry) => entry.result.first.rats.length > 0).length,
      'a rat sits': all.flatMap((entry) => entry.result.frames)
        .flatMap((frame) => frame.rats).filter((rat) => rat[3] > 0).length,
      'a rat has run from its chamber': all.flatMap((entry) => entry.result.frames.slice(-1))
        .flatMap((frame) => frame.rats).length,
    }

    for (const [what, times] of Object.entries(seen)) {
      if (times < 3) {
        throw new Error(`vermin: ${what} only ${times} times, and the fixture needs 3`)
      }
    }

    return { groups: { runs } }
  },
}
