// @ts-check

import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs, one per group so no two groups share a sequence. */
const SEED_CONVERT = 101
const SEED_PAIRS = 102
const SEED_IMUL = 103
const SEED_HYPOT = 104
const SEED_ANGLES = 105
const SEED_HYPOT3 = 106
const SEED_ATAN2 = 107
const SEED_POW = 108
const SEED_EXP = 109
const SEED_ACOS = 110
const SEED_TEXT = 111
const SEED_FIXED = 3201

/** How many drawn inputs each group adds to its fixed list. */
const DRAWN = 64

/**
 * A short typed array for the `array[index]` group, and the positions to read it at: on
 * each element, signed zero, one before the start, the end and past it, between two
 * elements, and the values that are not finite.
 */
const ELEMENTS = Uint8Array.of(11, 22, 33, 44)
const ELEMENT_INDICES = [
  0, -0, 1, 2, 3, 4, 5, -1, 0.5, 2.9999, 2 ** 32, 1e300, NaN, Infinity, -Infinity,
]

/**
 * Numbers for the `String(x)` group, beside the edge numbers: either side of where the
 * digits give way to an exponent (below 1e-6 and from 1e21 up), whole numbers with
 * trailing zeros, the longest run of digits a double has, the smallest doubles, and
 * fractions that are not exact in binary.
 */
const TEXT_NUMBERS = [
  1e-7, 1e-6, 0.000001234, 1.5e-7, 9.999999e-7, 0.00001, 123e-20, 1e20, 1e21, 1.5e21,
  123456789012345680000, 1234567890123456800000, 999999999999999900000, 1e22, 1e100, -1e-7,
  -1e21, 100, 1200, 0.1, 0.2, 0.1 + 0.2, 1 / 3, 2 / 3, 5e-324, 2.2250738585072014e-308,
  1.7976931348623157e308, 4.35, 0.000035, 25, 1e5, 123456.789, -0.000001, 3.5, 96.5, 1e12,
]

/**
 * Numbers that sit exactly half way between two written ones, where `toFixed` rounds
 * away from zero, and neighbours that only look as if they did.
 */
const HALVES = [
  0.25, 0.75, 0.125, 0.375, 2.5, 3.5, 0.5, 1.5, -0.25, -2.5, -0.5, 0.05, 0.15, 0.35, 0.45, 1.005,
  0.95, 9.95, 99.95, 0.04, -0.04, 999.5, 9.5, 1e20, 1e21, 1.5e21, 123456789.25, 4.35, 16.666666,
]

/** Drawn values reach this far either side of zero: a few times the 32-bit range. */
const REACH = 2 ** 34

/**
 * Second sides for the `Math.hypot` group, each met with every edge number: nothing,
 * signed zero, ordinary lengths, the largest and the smallest doubles, and the values
 * that are not finite (an endless side wins even over one that is not a number).
 */
const HYPOT_SIDES = [
  0, -0, 1, -3.5, 1e300, Number.MAX_VALUE, Number.MIN_VALUE, NaN, Infinity, -Infinity,
]

/** Whole steps from a village to the tiles round it, as bystanders.js measures them. */
const TILE_STEPS = [-5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5]

/**
 * Angles for the `Math.sin` and `Math.cos` groups, in radians: the sixteen compass
 * points harbour-site.js turns a pier through, and the values that are not finite.
 */
const ANGLES = [
  ...Array.from({ length: 16 }, (_, step) => step / 16 * Math.PI * 2), -0, NaN, Infinity,
  -Infinity,
]

/** Drawn angles reach this far either side of zero: mill-site.js turns up to 7.3 a tile. */
const ANGLE_REACH = 4000

/** Drawn `Math.hypot` sides reach this far either side of zero: a few tiles. */
const HYPOT_REACH = 20

/**
 * Third sides for the three-sided `Math.hypot` group, each met with every pair of
 * `HYPOT3_SIDES`: chunk-geometry.js measures a ground normal's length with three sides.
 */
const HYPOT3_SIDES = [0, -0, 1, -3.5, 5, 1e300, Number.MIN_VALUE, NaN, Infinity]

/** Drawn three-sided `Math.hypot` sides reach this far either side of zero, in meters. */
const HYPOT3_REACH = 40

/**
 * Sides for the `Math.atan2` group, each met with every other: avatar.js turns the way
 * the figure faces from a direction's two parts, which are zero when it walks along an
 * axis.
 */
const ATAN2_SIDES = [0, -0, 1, -1, 0.5, -0.5, 1e-300, 1e300, NaN, Infinity, -Infinity]

/**
 * Bases and powers for the `Math.pow` group. ground-color.js raises a depth share of
 * 0–1 to 0.7, and three.js raises a colour channel to 2.4 to make it linear.
 */
const POW_BASES = [0, -0, 1, 0.5, 0.04045, 0.9999999999999999, 2, -2, NaN, Infinity]
const POW_POWERS = [0.7, 2.4, 0, 1, 0.5, -1, NaN]

/** Powers of e for the `Math.exp` group: camera.js scales the zoom by a scroll. */
const EXPONENTS = [0, -0, 1, -1, 0.12, -0.12, 700, -750, 710, NaN, Infinity, -Infinity]

/** Drawn exponents reach this far either side of zero: a hard spin of a mouse wheel. */
const EXP_REACH = 3

/**
 * Cosines for the `Math.acos` group: sky.js spreads its stars over the sky by the angle
 * whose cosine is a drawn number from 0 up to 1. The rest are the ends of the range and
 * what lies outside it.
 */
const COSINES = [0, -0, 1, -1, 0.5, -0.5, 1.0000000000000002, -1.0000000000000002, 2, NaN, Infinity]

/**
 * The language's own number behaviour, which the rule modules lean on (`x | 0`,
 * `x >>> 0`, `Math.imul`, `Math.round`, `Math.min`, `Math.max`, `Math.hypot` of two and
 * of three sides, `Math.sin`, `Math.cos`, `Math.tan`, `Math.atan2`, `Math.acos`,
 * `Math.pow`, `Math.exp`, `Math.sign`, `array[index]`, `String(x)` and `x.toFixed(digits)`).
 * Rust has no built-in with the same edges, so `native/world/src/js_number/` ports them and
 * this pins them down.
 *
 * @type {import('../fixture-source.mjs').FixtureSource}
 */
export default {
  module: 'ECMAScript built-ins (no project module)',
  tracked: true,
  build() {
    const singles = [
      ...EDGE_NUMBERS.map((value) => [value]),
      ...seeded(SEED_CONVERT, DRAWN, (random) => [between(random, -REACH, REACH)]),
    ]
    const integerPairs = [
      ...cross(EDGE_NUMBERS.slice(0, 32), [0, 1, -1, 3, 2 ** 31 - 1, 2 ** 31, 2 ** 32 - 1]),
      ...seeded(SEED_IMUL, DRAWN, (random) =>
        [Math.round(between(random, -REACH, REACH)), Math.round(between(random, -REACH, REACH))]),
    ]
    const pairs = [
      ...cross([0, -0, 1, -1, NaN, Infinity, -Infinity], [0, -0, 1, -1, NaN, Infinity]),
      ...seeded(SEED_PAIRS, DRAWN, (random) => [between(random, -2, 2), between(random, -2, 2)]),
    ]

    const angles = [
      ...ANGLES.map((angle) => [angle]),
      ...seeded(SEED_ANGLES, DRAWN * 8, (random) => [between(random, -ANGLE_REACH, ANGLE_REACH)]),
    ]

    return {
      elements: encodeValue(ELEMENTS),
      groups: {
        toInt32: table((x) => x | 0, singles),
        toUint32: table((x) => x >>> 0, singles),
        imul: table(Math.imul, integerPairs),
        round: table(Math.round, singles),
        // townsfolk-walks.js and plan-layout.js step to one side of something by a sign.
        sign: table(Math.sign, singles),
        min: table(Math.min, pairs),
        max: table(Math.max, pairs),
        hypot: table(Math.hypot, [
          ...cross(EDGE_NUMBERS, HYPOT_SIDES),
          ...cross(TILE_STEPS, TILE_STEPS),
          ...seeded(SEED_HYPOT, DRAWN * 4, (random) => [
            between(random, -HYPOT_REACH, HYPOT_REACH),
            between(random, -HYPOT_REACH, HYPOT_REACH),
          ]),
        ]),
        hypot3: table(Math.hypot, [
          ...cross(HYPOT3_SIDES, HYPOT3_SIDES, HYPOT3_SIDES),
          ...seeded(SEED_HYPOT3, DRAWN * 8, (random) => [
            between(random, -HYPOT3_REACH, HYPOT3_REACH),
            between(random, -HYPOT3_REACH, HYPOT3_REACH),
            between(random, -HYPOT3_REACH, HYPOT3_REACH),
          ]),
        ]),
        sin: table(Math.sin, angles),
        cos: table(Math.cos, angles),
        tan: table(Math.tan, angles),
        atan2: table(Math.atan2, [
          ...cross(ATAN2_SIDES, ATAN2_SIDES),
          ...seeded(SEED_ATAN2, DRAWN * 8, (random) =>
            [between(random, -2, 2), between(random, -2, 2)]),
        ]),
        pow: table(Math.pow, [
          ...cross(POW_BASES, POW_POWERS),
          ...seeded(SEED_POW, DRAWN * 4, (random) => [random(), 0.7]),
          ...seeded(SEED_POW + 1, DRAWN * 4, (random) => [random(), 2.4]),
        ]),
        exp: table(Math.exp, [
          ...EXPONENTS.map((power) => [power]),
          ...seeded(SEED_EXP, DRAWN * 4, (random) => [between(random, -EXP_REACH, EXP_REACH)]),
        ]),
        acos: table(Math.acos, [
          ...COSINES.map((cosine) => [cosine]),
          ...seeded(SEED_ACOS, DRAWN * 8, (random) => [random()]),
        ]),
        element: table((index) => ELEMENTS[index], ELEMENT_INDICES.map((index) => [index])),
        // A number as a template string writes it, which is how a rule's refusal names the
        // value it was given.
        toString: table(String, [
          ...EDGE_NUMBERS.map((number) => [number]),
          ...TEXT_NUMBERS.map((number) => [number]),
          ...seeded(SEED_TEXT, DRAWN * 8, (random) =>
            [between(random, -1, 1) * 10 ** Math.round(between(random, -330, 310))]),
          ...seeded(SEED_TEXT + 1, DRAWN * 4, (random) =>
            [Math.round(between(random, -1, 1) * 10 ** Math.round(between(random, 0, 23)))]),
        ]),
        // What `Number.prototype.toFixed` gives, which hud-text.js writes its figures with.
        toFixed: table((x, digits) => x.toFixed(digits), [
          ...cross([...EDGE_NUMBERS, ...HALVES], [0, 1, 2]),
          ...seeded(SEED_FIXED, 300, (random) =>
            [between(random, -2000, 2000), Math.floor(random() * 4)]),
          ...seeded(SEED_FIXED + 1, 200, (random) =>
            [Math.round(between(random, -4000, 4000)) / 8, Math.floor(random() * 3)]),
        ]),
      },
    }
  },
}
