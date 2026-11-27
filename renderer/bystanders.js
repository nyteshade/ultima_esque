// @ts-check

// Imported by relative paths, unlike most of the renderer, so that this file loads under
// Node as well and the rules can be tested there.
import { hashInts } from '../shared/rng.mjs'
import { nearestWrappedDelta } from '../shared/wrap.mjs'
import { isDryGround } from './dry-ground.js'
import {
  harbourShore, LIGHTHOUSE_ALONG, LIGHTHOUSE_BACK, lighthouseSite, PIER_LENGTH,
} from './harbour-site.js'
import { millSite } from './mill-site.js'

/** How far from a village its fields are looked for, in tiles. */
const REACH = 5

/**
 * A landmark farther from the avatar than its fields' reach plus this, in tiles, on
 * either axis is not looked at: nobody of its own stands that far out.
 */
const BEYOND_FIELDS = 4

/** Most people a village sends out to its fields. */
const HANDS = 3

/** How close the avatar must come to someone to speak to them, in meters. */
const EARSHOT = 2.6

/**
 * Where a lighthouse keeper stands from the middle of the tower, in meters: farther
 * along the shore than the tower, clear of its wall, and nearer the water than its
 * middle, by its door.
 */
const KEEPER_PAST_TOWER = 1.2
const KEEPER_BEFORE_TOWER = 2.8

/**
 * Where a miller stands from the middle of the mill, in meters: to its east and to its
 * north, on the side away from the village.
 */
const MILLER_EAST = 4.2
const MILLER_NORTH = 2.5

/** How far a field tile must be from the village's own tile, in tiles, to clear the houses. */
const CLEAR_OF_HOUSES = 1.6

/** The salt that makes a field tile's number differ from every other use of the tile hash. */
const FIELD_SALT = 6101

/** How far into its field tile a farmhand stands, in tiles. */
const INTO_TILE = 0.3

/** How many places across its field tile a farmhand may stand, and how far apart, in tiles. */
const PLACES_ACROSS = 7
const STEP_ACROSS = 0.06

/** How many places down its field tile a farmhand may stand, and how far apart, in tiles. */
const PLACES_DOWN = 11
const STEP_DOWN = 0.04

/**
 * A field tile's number picks one of this many facings, this many to the radian: a full
 * turn in hundredths of a radian.
 */
export const FACINGS = 628
export const FACINGS_PER_RADIAN = 100

/** How far to one side of the pier's middle line the angler stands, in meters. */
export const ANGLER_ACROSS = -0.55

/** How far short of the pier's far end the angler stands, in meters. */
export const ANGLER_SHORT_OF_END = 0.9

/**
 * What a place's x and y are multiplied by to make that person's own number: each pair
 * differs, so that two people at one place do not share a look.
 */
const ANGLER_KEY = [31, 17]
const KEEPER_KEY = [13, 29]
const MILLER_KEY = [19, 23]

/** Farmhands are in the fields, and can be spoken to, only above this much daylight, 0–1. */
const FARMHANDS_FROM_DAY = 0.69

/** Anglers, millers and lighthouse keepers stay above this much daylight, 0–1: till dusk. */
const OTHERS_FROM_DAY = 0.32

/**
 * @typedef {object} Bystander
 * @property {number} x - Where they stand, in tiles.
 * @property {number} y - Where they stand, in tiles.
 * @property {number} key - A number of their own, which settles what they look like.
 * @property {'farmhand' | 'angler' | 'lightkeeper' | 'miller'} trade - What they are
 *   doing there.
 */

/**
 * Lists the field tiles round a village, never right against its houses, each with a
 * number of its own.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @returns {number[][]} `[column, row, key]` for each field tile. A landmark that is no
 *   village has none.
 */
function fieldsOf(manifest, sampler, landmark) {
  if (landmark.kind !== 'village') {
    return []
  }

  const farm = manifest.terrains.findIndex((/** @type {any} */ t) => t.id === 'farmland')
  /** @type {number[][]} */
  const plots = []

  for (let dy = -REACH; dy <= REACH; dy++) {
    for (let dx = -REACH; dx <= REACH; dx++) {
      const tx = Math.floor(landmark.x) + dx
      const ty = Math.floor(landmark.y) + dy

      if (sampler.terrainAt(tx + 0.5, ty + 0.5) === farm
        && Math.hypot(dx, dy) > CLEAR_OF_HOUSES) {
        plots.push([tx, ty, hashInts(tx, ty, FIELD_SALT)])
      }
    }
  }

  return plots
}

/**
 * Puts field tiles in an order fixed by their own numbers, so the same few are chosen
 * each time.
 *
 * @param {number[][]} plots - Field tiles from `fieldsOf`.
 * @returns {number[][]} The same tiles, in order.
 */
const ranked = (plots) => [...plots].sort((a, b) => a[2] - b[2])

/**
 * Finds where a village's people work its fields: a few of the field tiles round it,
 * always the same ones, never right against the houses.
 *
 * Both the picture of the workers and whether one is near enough to speak to ask here.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @returns {Bystander[]} The workers. A landmark that is no village, or has no fields,
 *   has none.
 */
export function farmhandsOf(manifest, sampler, landmark) {
  const plots = fieldsOf(manifest, sampler, landmark)

  return ranked(plots).slice(0, HANDS).map(([tx, ty, key]) => ({
    x: tx + INTO_TILE + (key % PLACES_ACROSS) * STEP_ACROSS,
    y: ty + INTO_TILE + (key % PLACES_DOWN) * STEP_DOWN,
    key,
    trade: /** @type {const} */ ('farmhand'),
  }))
}

/**
 * Finds where a village's scarecrow stands: in the middle of one of its fields, a
 * different one from those its people are working in.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @returns {{ x: number, y: number, turn: number } | null} The spot in tiles and which
 *   way the scarecrow faces, or `null` if the village has too few fields for one.
 */
export function scarecrowOf(manifest, sampler, landmark) {
  const plot = ranked(fieldsOf(manifest, sampler, landmark))[HANDS + 1]

  return plot
    ? { x: plot[0] + 0.5, y: plot[1] + 0.5, turn: (plot[2] % FACINGS) / FACINGS_PER_RADIAN }
    : null
}

/**
 * Finds where the angler on a settlement's pier stands: near its far end, to one side.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @returns {Bystander | null} The angler, or `null` if the settlement has no pier.
 */
export function anglerOf(manifest, sampler, landmark) {
  const shore = harbourShore(manifest, sampler, landmark)

  if (!shore) {
    return null
  }

  // The pier runs out along its own +z, turned by `shore.turn` about the vertical.
  const across = ANGLER_ACROSS / manifest.tileSizeMeters
  const along = (PIER_LENGTH - ANGLER_SHORT_OF_END) / manifest.tileSizeMeters

  return {
    x: shore.x + across * Math.cos(shore.turn) + along * Math.sin(shore.turn),
    y: shore.y - across * Math.sin(shore.turn) + along * Math.cos(shore.turn),
    key: Math.round(shore.x * ANGLER_KEY[0] + shore.y * ANGLER_KEY[1]),
    trade: 'angler',
  }
}

/**
 * Finds where a harbour town's lighthouse keeper stands by day: outside the tower's
 * door, if the ground there is dry.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @returns {Bystander | null} The keeper, or `null` if the town has no lighthouse or no
 *   dry ground at its door.
 */
export function lightkeeperOf(manifest, sampler, landmark) {
  const shore = harbourShore(manifest, sampler, landmark)

  if (!shore || !lighthouseSite(manifest, sampler, landmark)) {
    return null
  }

  // The tower stands along the shore from the pier's root and back from it, in the
  // pier's own frame. The keeper is a pace or two outside its door.
  const across = (LIGHTHOUSE_ALONG + KEEPER_PAST_TOWER) / manifest.tileSizeMeters
  const along = (KEEPER_BEFORE_TOWER - LIGHTHOUSE_BACK) / manifest.tileSizeMeters
  const x = shore.x + across * Math.cos(shore.turn) + along * Math.sin(shore.turn)
  const y = shore.y - across * Math.sin(shore.turn) + along * Math.cos(shore.turn)
  const key = Math.round(shore.x * KEEPER_KEY[0] + shore.y * KEEPER_KEY[1])

  return isDryGround(sampler.heightAt(x, y), manifest.seaLevel, manifest.tileSizeMeters)
    ? { x, y, key, trade: 'lightkeeper' }
    : null
}

/**
 * Finds where a village's miller stands by day: a few paces from the mill, if the ground
 * there is dry.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @returns {Bystander | null} The miller, or `null` if the village has no mill or no dry
 *   ground before it.
 */
export function millerOf(manifest, sampler, landmark) {
  const mill = millSite(manifest, sampler, landmark)

  if (!mill) {
    return null
  }

  // Beside the mill on the side away from the village, clear of the village's own
  // entrance, so that speaking to him is not taken for going in.
  const x = mill.x + MILLER_EAST / manifest.tileSizeMeters
  const y = mill.y - MILLER_NORTH / manifest.tileSizeMeters

  return isDryGround(sampler.heightAt(x, y), manifest.seaLevel, manifest.tileSizeMeters)
    ? { x, y, key: Math.round(mill.x * MILLER_KEY[0] + mill.y * MILLER_KEY[1]), trade: 'miller' }
    : null
}

/**
 * Keeps track of the people who stand about the open world at their work, so the avatar
 * can speak to them.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @returns {(x: number, y: number, day: number) => Bystander | undefined} Gives whoever
 *   is within speaking distance of a point, in tiles, with how much daylight there is,
 *   0–1. Farmhands are in the fields only in full day; anglers, millers and lighthouse
 *   keepers stay till dusk. Distances are measured the nearest way round the map, so
 *   someone standing just across its seam is met like anyone else.
 */
export function createBystanders(manifest, sampler) {
  /** @type {Map<any, Bystander[]>} */
  const known = new Map()
  const reach = EARSHOT / manifest.tileSizeMeters
  const { widthTiles, heightTiles } = manifest
  const far = REACH + BEYOND_FIELDS

  return (x, y, day) => {
    for (const landmark of manifest.landmarks) {
      if (Math.abs(nearestWrappedDelta(landmark.x, x, widthTiles)) > far
        || Math.abs(nearestWrappedDelta(landmark.y, y, heightTiles)) > far) {
        continue
      }

      if (!known.has(landmark)) {
        const others = [
          anglerOf(manifest, sampler, landmark),
          lightkeeperOf(manifest, sampler, landmark),
          millerOf(manifest, sampler, landmark),
        ].flatMap((person) => (person ? [person] : []))

        known.set(landmark, [...farmhandsOf(manifest, sampler, landmark), ...others])
      }

      const met = known.get(landmark)?.find((person) =>
        Math.hypot(
          nearestWrappedDelta(person.x, x, widthTiles),
          nearestWrappedDelta(person.y, y, heightTiles),
        ) < reach
        && day > (person.trade === 'farmhand' ? FARMHANDS_FROM_DAY : OTHERS_FROM_DAY))

      if (met) {
        return met
      }
    }

    return undefined
  }
}
