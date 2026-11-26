// @ts-check

import {
  GATE_NOTICED_WITHIN, gateDestination, gateGlow, gateNotice, gateOpenness, gateRings,
  gateState, GLOW_FULL_MOON, GLOW_NEW_MOON, lunarNight, MOON_UP_FROM, MOON_UP_FULL,
  MOONRISE_HOUR, MOONSET_HOUR, nearestGate, SUN_DOWN_FROM, SUN_DOWN_FULL,
} from '../../../renderer/waystone-gates.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { GATE_HOURS, GATE_MAP, GATE_WORLDS, skyAt } from '../gate-worlds.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn places. */
const SEED_PLACES = 5161

/** How many drawn places are added. */
const DRAWN = 150

/** Days in a month: Meridian's, shorter ones, one of a single day, and none. */
const MONTHS = [8, 4, 3, 1, 0, 16]

/**
 * Phases of the moon: through the month by sixteenths, where the night turns over at
 * each midday and a hair either side, its ends, and values that are no phase.
 */
const PHASES = [
  ...Array.from({ length: 17 }, (_, step) => step / 16),
  0.06249999999999999, 0.06250000000000001, 0.4, 0.4375000000000001, 0.9374999999999999,
  0.99999, -0, -0.1, 1.3, NaN, Infinity,
]

/**
 * Heights of the sun or the moon: overhead, on and a hair either side of each height at
 * which a gate begins and ends its opening, and values that are no height.
 */
const HEIGHTS = [
  -1, -0.5, -0.1000001, -0.1, -0.0999999, -0.05, -0.000001, 0, -0, 0.000001, 0.05, 0.0999999,
  0.1, 0.1000001, 0.5, 1, NaN,
]

/** How far off the nearest stone is, in meters: on and either side of where the HUD speaks. */
const AWAY = [0, 5, 13.999999, 14, 14.000001, 400, Infinity, NaN]

/**
 * Stones the HUD is asked about, as `[world, stone]`: stones of both rings of sixteen,
 * stones left over, every stone of a lone ring (one of which is the night's own), a stone
 * of a world with no ring, and one with no number in its name.
 */
const NOTICED = [
  [0, 3], [0, 12], [1, 17], [1, 18], [2, 0], [2, 1], [2, 2], [2, 3], [2, 4], [2, 5], [2, 6],
  [2, 7], [3, 1], [6, 0],
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/waystone-gates.js',
  tracked: true,
  build() {
    const rings = GATE_WORLDS.map((landmarks) => gateRings(landmarks, 8))
    const skies = cross(GATE_HOURS, [0, 1, 2, 3, 4, 5, 6, 7]).map(([hour, days]) =>
      skyAt(/** @type {number} */ (hour), /** @type {number} */ (days)))
    const fewSkies = skies.filter((_, index) => index % 5 === 0)
    const everyStone = rings.flatMap((ringed, world) =>
      Array.from({ length: ringed.stones.length + 2 }, (_, stone) => [world, stone]))
    const noticed = cross(NOTICED, [5, 13.999999, 14, NaN], GATE_HOURS, [1])
      .map(([stone, meters, hour, days]) => [
        .../** @type {number[]} */ (stone), meters,
        ...skyAt(/** @type {number} */ (hour), /** @type {number} */ (days)), hour,
      ])
      .filter(([world, stone]) => stone < rings[/** @type {number} */ (world)].stones.length)

    return {
      map: encodeValue(GATE_MAP),
      worlds: encodeValue(GATE_WORLDS),
      groups: {
        gateRings: table(
          (world, month) => gateRings(GATE_WORLDS[world], month),
          cross(GATE_WORLDS.map((_, world) => world), MONTHS),
        ),
        lunarNight: covering('lunarNight', table(lunarNight, cross(PHASES, MONTHS)), {
          'there is no such night': [20, (night) => night === -1],
          'it is the first night of the month': [10, (night) => night === 0],
          'it is the last night of an eight-day month': [3, (night, [, month]) =>
            night === 7 && month === 8],
        }),
        gateOpenness: covering('gateOpenness', table(gateOpenness, [
          ...cross(HEIGHTS, HEIGHTS),
          ...skies.map(([sun, moon]) => [sun, moon]),
        ]), {
          'the gates are shut': [100, (open) => open === 0],
          'the gates stand open': [50, (open) => open === 1],
          'the gates are opening or closing': [30, (open) => open > 0 && open < 1],
        }),
        // Every stone of every world, and two places past the last, on every night and
        // on nights that are none (-1 is what `lunarNight` gives for those).
        gateDestination: covering('gateDestination', table(
          (world, stone, night) => gateDestination(rings[world], stone, night),
          cross(everyStone, [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9]).map(([stone, night]) =>
            [.../** @type {number[]} */ (stone), night]),
        ), {
          'a gate leads to the night\'s stone of its own ring': [100, (to, [world, stone]) =>
            to >= 0 && rings[world].stones[to].ring === rings[world].stones[stone].ring],
          'the night\'s stone leads across to the next ring': [20, (to, [world, stone]) =>
            to >= 0 && rings[world].stones[to].ring !== rings[world].stones[stone].ring],
          'the last ring leads across to the first': [8, (to, [world, stone]) =>
            to >= 0 && rings[world].stones[to].ring === 0
            && rings[world].stones[stone].ring === rings[world].ringCount - 1
            && rings[world].ringCount > 1],
          'the night\'s stone of a lone ring has no gate': [8, (to, [world, stone, night]) =>
            to === -1 && rings[world].ringCount === 1
            && rings[world].stones[stone]?.place === night],
          'a stone left over has no gate': [20, (to, [world, stone]) =>
            to === -1 && rings[world].stones[stone]?.ring === -1],
        }),
        gateGlow: table(gateGlow, PHASES.map((phase) => [phase])),
        gateState: table(
          (world, stone, sunHeight, moonHeight, moonPhase) =>
            gateState(rings[world], stone, { sunHeight, moonHeight, moonPhase }),
          cross(everyStone.filter((_, index) => index % 7 === 0), fewSkies)
            .map(([stone, sky]) =>
              [.../** @type {number[]} */ (stone), .../** @type {number[]} */ (sky)]),
        ),
        nearestGate: table(
          (world, x, y) => nearestGate(GATE_MAP, rings[world], x, y),
          cross(GATE_WORLDS.map((_, world) => world), [
            [0, 0], [63.99, 0.01], [-0.5, 64.5], [24.5, 4.5], [26, 4.5], [25.999999, 4.5],
            [26.000001, 4.5], [NaN, 3], [1e6 + 0.5, -1e6],
            ...seeded(SEED_PLACES, DRAWN / 5, (random) =>
              [between(random, -64, 128), between(random, -64, 128)]),
          ]).map(([world, place]) => [world, .../** @type {number[]} */ (place)]),
        ),
        gateNotice: covering('gateNotice', table(
          (world, stone, meters, sunHeight, moonHeight, moonPhase, hour) => gateNotice(
            rings[world], { stone, meters }, { sunHeight, moonHeight, moonPhase }, hour,
          ),
          [
            ...noticed,
            ...[0, 2].flatMap((world) => cross([-1, 3], AWAY).map(([stone, meters]) =>
              [world, stone, meters, ...skyAt(22, 1), 22])),
            [0, 3, 5, 0.5, -0.5, 0.3, NaN], [0, 3, 5, 0.5, -0.5, 0.3, -4],
            [0, 3, 5, 0.5, -0.5, 0.3, 30],
          ],
        ), {
          'no stone is near': [100, (said) => said === 'str:'],
          'an open gate leads somewhere': [100, (said) => /leads to/.test(said)],
          'a shut gate opens in some hours': [100, (said) => /in \d+ hours/.test(said)],
          'a shut gate opens within the hour': [10, (said) => /within the hour/.test(said)],
          'a stone has no gate': [20, (said) => /No gate/.test(said)],
          'every gate leads here': [10, (said) => /at rest/.test(said)],
        }),
        figures: table(() => ({
          moonUp: [MOON_UP_FROM, MOON_UP_FULL],
          sunDown: [SUN_DOWN_FROM, SUN_DOWN_FULL],
          moonrise: MOONRISE_HOUR,
          moonset: MOONSET_HOUR,
          glowNewMoon: GLOW_NEW_MOON,
          glowFullMoon: GLOW_FULL_MOON,
          noticedWithin: GATE_NOTICED_WITHIN,
        }), [[]]),
      },
    }
  },
}
