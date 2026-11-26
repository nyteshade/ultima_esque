// @ts-check

import {
  anglerOf, farmhandsOf, lightkeeperOf, millerOf,
} from '../../renderer/bystanders.js'
import { cross } from './inputs.mjs'

/** Lattice places searched for settlements sit this far into their tile. */
const INTO_TILE = 0.37

/** How many settlements of each sort the made-up manifest lists. */
const OF_EACH = 2

/**
 * Where the avatar stands relative to each bystander, in tiles. Earshot is 0.26 of a
 * tile (2.6 m of a 10 m tile): on the spot, a hair inside earshot, on it, a hair outside
 * it, and inside and outside it on a diagonal.
 */
const OFFSETS = [
  [0, 0], [0.2599, 0], [0.26, 0], [0.2601, 0], [0, -0.2], [0.18, 0.18], [0.19, 0.19],
  [-0.1, 0.05],
]

/**
 * Whole maps the avatar stands away from a bystander, as `[across, down]`, to meet them
 * across the map's seams: one map either way on each axis, both at once, and several.
 */
const MAPS_AWAY = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [-3, 2]]

/** Offsets tried from each of those whole maps away: on the spot, in and out of earshot. */
const SEAM_OFFSETS = [[0, 0], [0.2599, 0], [0.2601, 0], [-0.1, 0.05]]

/**
 * Daylight, 0–1: on and just over the 0.32 until which anglers, millers and keepers
 * stay, on and just over the 0.69 above which farmhands are out, full day, and not a
 * number.
 */
const DAYS = [0.32, 0.3200000000000001, 0.69, 0.6900000000000001, 1, NaN]

/**
 * Picks settlements out of the made-up world for its manifest to list: villages with a
 * full set of farmhands and a miller, villages with no fields, towns with a keeper and
 * towns with only an angler. One village is listed again as a town on the same spot, so
 * two landmarks answer for one pier, and a castle is listed first, which has nobody.
 *
 * @param {any} manifest - The made-up world's manifest.
 * @param {import('../../shared/world-sampler.mjs').WorldSampler} sampler - Its lookups.
 * @returns {{ kind: string, x: number, y: number }[]} The landmarks.
 */
export function settlements(manifest, sampler) {
  const tiles = manifest.widthTiles
  const spots = cross(
    Array.from({ length: tiles }, (_, index) => index + INTO_TILE),
    Array.from({ length: tiles }, (_, index) => index + INTO_TILE),
  ).map(([y, x]) => ({ x: /** @type {number} */ (x), y: /** @type {number} */ (y) }))
  const at = (/** @type {string} */ kind) => (/** @type {{ x: number, y: number }} */ spot) =>
    ({ kind, ...spot })
  const pick = (/** @type {string} */ kind, /** @type {(landmark: any) => boolean} */ wanted) =>
    spots.map(at(kind)).filter(wanted).filter((_, index) => index % 7 === 0).slice(0, OF_EACH)
  const fullVillages = pick('village', (village) =>
    farmhandsOf(manifest, sampler, village).length === 3
    && millerOf(manifest, sampler, village) !== null)
  const ports = pick('village', (village) => anglerOf(manifest, sampler, village) !== null)

  return [
    { kind: 'castle', x: fullVillages[0].x, y: fullVillages[0].y },
    ...fullVillages,
    ...pick('village', (village) => farmhandsOf(manifest, sampler, village).length === 0),
    ...pick('town', (town) => lightkeeperOf(manifest, sampler, town) !== null),
    ...pick('town', (town) => anglerOf(manifest, sampler, town) !== null
      && lightkeeperOf(manifest, sampler, town) === null),
    ...ports,
    { kind: 'town', x: ports[0].x, y: ports[0].y },
  ]
}

/**
 * Lists where to stand and how light it is, to meet or just miss everyone who stands
 * about those settlements, the same again from whole maps away (across the seams), and
 * then places over the whole map by full day.
 *
 * @param {any} manifest - The made-up world's manifest.
 * @param {import('../../shared/world-sampler.mjs').WorldSampler} sampler - Its lookups.
 * @param {{ kind: string, x: number, y: number }[]} landmarks - From `settlements`.
 * @returns {number[][]} `[x, y, day]` for each try.
 */
export function meetings(manifest, sampler, landmarks) {
  const people = landmarks.flatMap((landmark) => [
    ...farmhandsOf(manifest, sampler, landmark),
    anglerOf(manifest, sampler, landmark),
    lightkeeperOf(manifest, sampler, landmark),
    millerOf(manifest, sampler, landmark),
  ]).flatMap((person) => (person ? [person] : []))
  const tiles = manifest.widthTiles
  const everywhere = cross(
    Array.from({ length: tiles / 2 }, (_, index) => index * 2 + INTO_TILE),
    Array.from({ length: tiles / 2 }, (_, index) => index * 2 + INTO_TILE),
  )

  return [
    ...people.flatMap((person) => cross(OFFSETS, DAYS).map(([offset, day]) => {
      const [dx, dy] = /** @type {number[]} */ (offset)

      return [person.x + dx, person.y + dy, /** @type {number} */ (day)]
    })),
    ...people.flatMap((person) => cross(MAPS_AWAY, SEAM_OFFSETS).map(([maps, offset]) => {
      const [across, down] = /** @type {number[]} */ (maps)
      const [dx, dy] = /** @type {number[]} */ (offset)

      return [person.x + across * tiles + dx, person.y + down * tiles + dy, 1]
    })),
    ...everywhere.map(([x, y]) => [/** @type {number} */ (x), /** @type {number} */ (y), 1]),
  ]
}
