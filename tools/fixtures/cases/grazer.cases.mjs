// @ts-check

import {
  GRAZER_LEGS, grazerLeg, grazerNeck, LEG_BEATS, legSwing, LYING_FOLD, MULE_NECK, muleSwing,
  WALK_SWING,
} from '../../../renderer/wildlife/grazer-gait.js'
import { covering } from '../coverage.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, integerBetween, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs of each group. */
const SEED_SWING = 1901
const SEED_LEG = 1902
const SEED_NECK = 1903
const SEED_MULE = 1904

/** Each leg, and numbers that name no leg. */
const LEGS = [0, 1, 2, 3]
const NO_LEGS = [4, 5, 6, -1, 1.5, NaN, Infinity]

/** How far through a stride: the start, quarter strides, far on, and backwards. */
const STRIDES = [0, -0, Math.PI / 2, Math.PI, 4.7, 100.25, -3, NaN, Infinity]

/** How far an animal has lain down: up, the line it holds its neck by, and down. */
const DOWN = [0, 0.25, 0.5, 0.5000000000000001, 0.75, 1, NaN]

/**
 * Frame lengths, in seconds: none, usual ones, the longest step and a hair either side,
 * stalls, which are taken as the longest step, and those that are no length.
 */
const FRAMES = [
  0, 1 / 120, 1 / 60, 0.09999999999999999, 0.1, 0.10000000000000002, 0.5, 3, NaN, Infinity,
  -1 / 60,
]

/**
 * How far a lead pulls a mule in a frame, in tiles: not at all, a hair, the pull its
 * legs swing in full from and a hair either side, and hard.
 */
const PULLS = [0, -0, 1e-6, 0.001, 0.0024999999999999996, 0.0025, 0.0025000000000000005, 0.02, 1]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/wildlife/grazer-gait.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        GRAZER_LEGS, WALK_SWING, LYING_FOLD, MULE_NECK, LEG_BEATS: [...LEG_BEATS],
      }),
      groups: {
        legSwing: table(legSwing, [
          ...cross(STRIDES, [...LEGS, ...NO_LEGS], [WALK_SWING]),
          ...cross([1.3], LEGS, [0, -0, 0.4, NaN, Infinity]),
          ...seeded(SEED_SWING, 80, (random) =>
            [between(random, 0, 60), integerBetween(random, 0, 3), between(random, 0, 0.5)]),
        ]),
        grazerLeg: covering('grazerLeg', table(grazerLeg, [
          ...cross([...LEGS, ...NO_LEGS], [true, false], [0, 1.3, NaN], DOWN),
          ...seeded(SEED_LEG, 80, (random) =>
            [integerBetween(random, 0, 3), random() < 0.5, between(random, 0, 60), random()]),
        ]), {
          'a leg swings at a walk': [60, (leg, [, walking]) => walking && leg !== 0],
          'a foreleg is folded forward': [20, (leg, [, walking]) => !walking && leg > 0],
          'a hind leg is folded back': [20, (leg, [, walking]) => !walking && leg < 0],
        }),
        grazerNeck: covering('grazerNeck', table(grazerNeck, [
          ...cross([0, 0.1, 0.45, 1.25, -0.3, NaN], [true, false], DOWN, FRAMES),
          ...cross(EDGE_NUMBERS, [false], [0], [1 / 60]),
          ...seeded(SEED_NECK, 80, (random) =>
            [between(random, 0, 1.3), random() < 0.5, random(), between(random, 0, 0.1)]),
        ]), {
          'the neck is held through a frame of no length': [100, (neck, [before, , , dt]) =>
            !(dt > 0 && dt < Infinity) && neck === before],
          'the neck is on its way': [200, (neck, [before, , , dt]) =>
            typeof dt === 'number' && dt > 0 && neck !== before],
        }),
        muleSwing: covering('muleSwing', table(muleSwing, [
          ...PULLS.map((pull) => [pull]),
          ...EDGE_NUMBERS.map((pull) => [pull]),
          ...seeded(SEED_MULE, 40, (random) => [between(random, 0, 0.005)]),
        ]), {
          'a mule plods in full': [10, (swing) => swing === 0.4],
          'a mule plods a little': [10, (swing) => swing > 0 && swing < 0.4],
          'a mule stands': [3, (swing) => swing === 0 || swing === '-0'],
        }),
      },
    }
  },
}
