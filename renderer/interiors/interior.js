// @ts-check

import { buildPlan } from './build-plan.js'
import { buildDungeon } from './dungeon/dungeon.js'
import { PLANS } from './plans.js'
import { entryFor, readPlaceKey } from './place-key.js'
import { own } from '/shared/own.mjs'

/**
 * @typedef {object} RoomPlan
 * @property {string} title - What the HUD calls the place.
 * @property {boolean} [outdoor] - True for an open-air place such as a town, lit by the
 *   sun and ringed by a wall with a gate. Otherwise it is a roofed room with a door.
 * @property {number} w - Width along x, in meters.
 * @property {number} d - Depth along z, in meters.
 * @property {number} h - Wall height, in meters.
 * @property {string} wall - Wall color.
 * @property {string} floor - Floor or ground color.
 * @property {boolean} [planks] - True for a room floored with timber planks.
 * @property {boolean} [bare] - True for an open-air place where no grass grows.
 * @property {boolean} [cold] - True for a place cold enough that rain falls as snow.
 * @property {boolean} [livestock] - True for an open-air place with hens and sheep.
 * @property {import('./furniture.js').Item[]} items - Everything in the place.
 */

/**
 * @typedef {object} Door
 * @property {number} x - Where to stand to use it, in meters.
 * @property {number} z - Where to stand to use it, in meters.
 * @property {number} r - How near the avatar must be, in meters.
 * @property {string | null} to - Key of the place it leads into, or `null` to go back out
 *   to wherever the avatar came from.
 * @property {string} label - What using it does, phrased to follow "Press E to".
 */

/**
 * @typedef {object} Interior
 * @property {string} title - What the HUD calls the place.
 * @property {import('three').Scene} scene - The place, lit and ready to draw.
 * @property {{ x: number, z: number }} spawn - Where the avatar appears on entering.
 * @property {(x: number, z: number) => boolean} blocked - True where the avatar can't
 *   stand.
 * @property {Door[]} doors - Ways out and ways further in.
 * @property {boolean} [outdoor] - True for an open-air place, which shows the sky and the
 *   weather.
 * @property {boolean} [cold] - True for a place cold enough that rain falls as snow.
 * @property {boolean} [hearth] - True where the place's plan has a hearth: its fire is
 *   heard, and a roofed place without one has none.
 * @property {(seconds: number, dt: number, air: Air) => void} [animate] - Called each
 *   frame with the time, the frame time and the state of the sky, for whatever in the
 *   place moves or changes with the light: flames, townsfolk, windows, the sun.
 * @property {() => { x: number, z: number, trade?: string }[]} [people] - Where the
 *   people who can be spoken to are right now, in meters, and the post each keeps.
 * @property {(x: number, z: number) => void} [onMove] - Called with the avatar's position
 *   each frame, for places with something that follows it.
 * @property {import('../camera.js').CameraEnvironment} camera - How the camera behaves
 *   here.
 */

/** @typedef {import('../atmosphere.js').Air} Air */

/**
 * Builds places on demand and keeps each one, so going back in finds it as it was.
 *
 * @returns {{ entryFor: (landmark: any, climate?: string) => string | null,
 *   get: (key: string) => Interior }}
 *   `entryFor` gives the key of the place a landmark opens into, or `null` if it can't be
 *   entered. `get` returns the place for a key.
 */
export function createInteriors() {
  /** @type {Map<string, Interior>} */
  const built = new Map()

  return {
    entryFor,
    get: (key) => {
      if (!built.has(key)) {
        const place = readPlaceKey(key)

        if ('dungeon' in place) {
          built.set(key, buildDungeon(
            /** @type {'cave' | 'crypt'} */ (place.dungeon), place.seed, place.level,
          ))
        }
        else {
          const plan = /** @type {any} */ (own(PLANS, place.plan))

          built.set(key, buildPlan(plan(place.seed, place.climate)))
        }
      }

      return /** @type {Interior} */ (built.get(key))
    },
  }
}
