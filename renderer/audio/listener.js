// @ts-check

import { abed } from '../interiors/hours.js'
import { own } from '/shared/own.mjs'

/** Where to look around the avatar for water, in tiles, to decide if it is in earshot. */
const SHORE_PROBES = [[4, 0], [-4, 0], [0, 4], [0, -4], [3, 3], [-3, -3], [3, -3], [-3, 3]]

/**
 * What each kind of ground sounds like underfoot. Ground not listed sounds like grass.
 *
 * @type {Record<string, import('./soundscape.js').Scene['surface']>}
 */
const UNDERFOOT = {
  road: 'dirt',
  farmland: 'dirt',
  desert: 'sand',
  snow: 'snow',
  tundra: 'dirt',
  mountains: 'stone',
  lava: 'stone',
  bridge: 'wood',
  swamp: 'water',
  river: 'water',
  shallows: 'water',
  water: 'water',
  deep_water: 'water',
}

/**
 * How much birdsong and insect noise each kind of ground has. Ground not listed has
 * almost none (`LIFE_ELSEWHERE`), and the open sea none at all: no bird of the land and
 * no cricket is heard from out there. The shallows and a river are not listed, since
 * the land is a few steps off and is heard from them.
 *
 * @type {Record<string, number>}
 */
const LIVELY = {
  water: 0,
  deep_water: 0,
  forest: 1,
  jungle: 1,
  grass: 0.6,
  scrub: 0.5,
  swamp: 0.7,
  savanna: 0.5,
  taiga: 0.5,
  road: 0.5,
  farmland: 0.5,
  hills: 0.3,
}

/** How much life ground has that `LIVELY` does not list, 0–1: almost none. */
const LIFE_ELSEWHERE = 0.1

/** How much birdsong and insect noise a yard under the sky has, 0–1. */
const YARD_LIFE = 0.4

/** Where it freezes, nothing sings with less daylight than this, 0–1. */
const COLD_SILENT_BELOW_DAY = 0.5

/** Names of places below ground, where no weather is heard falling. */
const UNDERGROUND = /cavern|crypt/

/**
 * How much birdsong and insect noise a place has once the cold is counted: no crickets
 * sing where it freezes, so the cold country, and a yard in it, is silent after dark.
 *
 * @param {number} life - How much the place has in mild weather, 0–1.
 * @param {boolean} freezing - True where rain falls as snow.
 * @param {number} day - How much daylight there is, 0–1.
 * @returns {number} 0–1.
 */
function lifeInTheCold(life, freezing, day) {
  return freezing && day < COLD_SILENT_BELOW_DAY ? 0 : life
}

/**
 * How hard rain is heard falling: snow is silent, on the ground and on a roof alike.
 *
 * @param {number} fall - How hard rain or snow is coming down, 0–1.
 * @param {boolean} freezing - True where it falls as snow.
 * @returns {number} 0–1.
 */
function rainHeard(fall, freezing) {
  return freezing ? 0 : fall
}

/**
 * Describes what there is to hear out in the world, for the soundscape.
 *
 * @param {object} around
 * @param {import('/shared/world-sampler.mjs').WorldSampler} around.sampler - World lookups.
 * @param {import('../avatar.js').AvatarState} around.avatar - The avatar's state.
 * @param {number} around.tileSize - Tile size, in meters.
 * @param {number} around.seaLevel - Height of mean sea level, in tiles, from the world's
 *   manifest. Ground below it is the sea, whatever the tide is doing: the surf is heard
 *   from the same shore at high water and at low.
 * @param {string} around.terrain - ID of the terrain underfoot.
 * @param {boolean} around.freezing - True where rain falls as snow, which is silent.
 * @param {boolean} around.underwater - True while the listener is under the sea.
 * @param {import('../atmosphere.js').Air} around.air - The sky and weather.
 * @param {number} [around.fire] - How loud the nearest campfire is, 0–1.
 * @returns {import('./soundscape.js').Scene} What the soundscape should play.
 */
export function listenOutdoors(around) {
  const {
    sampler, avatar, tileSize, seaLevel, terrain, freezing, underwater, air, fire = 0,
  } = around
  const surf = SHORE_PROBES.some(([dx, dy]) =>
    sampler.heightAt(avatar.x + dx, avatar.y + dy) < seaLevel)

  return {
    speed: avatar.speed * tileSize,
    onFoot: !avatar.flying,
    surface: avatar.swimming ? 'water' : own(UNDERFOOT, terrain) ?? 'grass',
    rain: rainHeard(air.conditions.fall, freezing),
    wind: Math.min(1, 0.1 + air.conditions.wind + (avatar.flying ? 0.5 : 0)),
    surf: surf ? 1 : 0,
    underwater,
    sheltered: false,
    day: air.light.day,
    life: lifeInTheCold(own(LIVELY, terrain) ?? LIFE_ELSEWHERE, freezing, air.light.day),
    fire: underwater ? 0 : fire,
    frogs: terrain === 'swamp' && !freezing,
    // The dawn chorus peaks at half past six and is over within an hour and a half.
    chorus: Math.max(0, 1 - Math.abs(air.light.hour - 6.5) / 1.5),
  }
}

/**
 * Describes what there is to hear inside a place, for the soundscape.
 *
 * @param {import('../interiors/interior.js').Interior} room - The place.
 * @param {number} speed - How fast the avatar is walking, in meters per second.
 * @param {import('../atmosphere.js').Air} air - The sky and weather.
 * @param {boolean} freezing - True where rain falls as snow, which is silent on a roof
 *   and in a yard as it is in the open.
 * @param {boolean} hearth - True where the place's plan has a hearth, the only fire a
 *   roofed room is heard to have. A room without one has none to crackle.
 * @returns {import('./soundscape.js').Scene} What the soundscape should play.
 */
export function listenIndoors(room, speed, air, freezing, hearth) {
  const open = Boolean(room.outdoor)
  const underground = UNDERGROUND.test(room.title)

  return {
    speed,
    onFoot: true,
    surface: open ? 'dirt' : underground ? 'stone' : 'wood',
    // Below ground there is no roof for rain to drum on, and none is heard.
    rain: underground && !open ? 0 : rainHeard(air.conditions.fall, freezing),
    wind: open ? air.conditions.wind : 0,
    surf: 0,
    underwater: false,
    sheltered: !open,
    day: air.light.day,
    life: open ? lifeInTheCold(YARD_LIFE, freezing, air.light.day) : 0,
    // A hearth fills a room, and a room without one has no fire. Underground there are
    // only torches on the walls.
    fire: open
      ? 0
      : underground
        ? 0.25
        : hearth !== true
          ? 0
          // Where the household sleeps the fire is banked at night and only ticks over.
          : 0.8 * (/cottage|barracks/.test(room.title) ? 1 - 0.6 * abed(air.light.hour) : 1),
  }
}
