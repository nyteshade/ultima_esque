// @ts-check

// The plain rule of the ships at sea: where one appears, how it sails and steers clear of
// shoals and ice, when it is left behind, and where its wake spreads. `ships.js` draws
// them. Imported by relative paths, so that this file loads under Node and the rule can
// be tested there. `native/rules/src/people/ships/` is the same rule in Rust.
import { mulberry32 } from '../../shared/rng.mjs'
import { nearestWrappedDelta } from '../../shared/wrap.mjs'
import { frameLength } from '../frame-step.js'
import { seaIceAt } from '../sea-ice.js'

/** Most ships at sea near the avatar at once. */
export const FLEET = 4

/** How far from the avatar ships are looked for and kept, in tiles. */
const HORIZON = 60

/** How deep the water must be for a ship to sail it, in tiles below sea level. */
const DRAUGHT = 0.55

/** Where the lantern hangs at a ship's stern, in meters right, up and forward of its middle. */
export const STERN_LANTERN = Object.freeze([0, 2.15, -3.1])

/** Seed of where ships appear and how they head. */
const SEED = 13579

/** Water with this much ice on it or more, 0–1, is no water for a ship. */
const ICEBOUND = 0.5

/** A ship appears only with this much open water on every side, in tiles. */
const SEAROOM = 2

/** How long between looks for a new ship, in seconds, and how many places a look tries. */
const LOOKOUT = 2
const TRIES = 40

/** A ship appears no nearer the avatar than this, in tiles. */
const HULL_DOWN = 18

/** A ship is dropped once this many times `HORIZON` from the avatar. */
const LEFT_BEHIND = 1.5

/** How far ahead of itself a ship looks for shoals, in tiles: far, and near. */
const SOUNDINGS = Object.freeze([3.5, 1.5])

/** A ship's speed in a calm, and how much a full wind adds, in tiles per second. */
const DRIFT = 0.12
const WIND_ON_SAILS = 0.2

/** The share of its way a ship keeps while it turns from a shoal. */
const WAY_IN_STAYS = 0.35

/** How fast a ship turns from a shoal, in radians per second. */
const HELM = 0.7

/** A ring of wake is left for every one part in this of a tile sailed. */
const WAKE_RINGS = 9

/** How far astern of a ship's middle its wake spreads from, in meters. */
const ASTERN = 3.2

/**
 * A ship pitches and rolls with the swell: `[radians per second, radians between one ship
 * and the next]` for each, how far it pitches, in radians, and how far it rolls in a calm
 * and how much further in a full wind. One ship and the next are told apart by their own
 * numbers (`id`), which a ship keeps for as long as it sails, not by their places among
 * the ships at sea, which change whenever one is left behind.
 */
const PITCHING = Object.freeze([0.7, 1])
const ROLLING = Object.freeze([0.5, 3])
const PITCH = 0.03
const ROLL = 0.04
const ROLL_IN_WIND = 0.05

/**
 * One ship: where it is, how it sails and how it shows.
 *
 * @typedef {object} Ship
 * @property {number} id - Its number, counted from 0 as ships appear, never used twice.
 * @property {number} x - Where it is, in tiles east.
 * @property {number} y - Where it is, in tiles south.
 * @property {number} heading - Which way it sails, in radians: 0 is south.
 * @property {number} helm - Which way it puts its helm over at a shoal: 1 or -1.
 * @property {number} trail - How much of the next ring of wake is still to sail, 0–1.
 * @property {number} px - Where it shows, in meters east: the copy of it nearest the avatar.
 * @property {number} py - How high its waterline shows, in meters: in the sea's surface.
 * @property {number} pz - Where it shows, in meters south.
 * @property {number} pitch - How far its bow is raised by the swell, in radians.
 * @property {number} roll - How far it heels, in radians.
 */

/**
 * Puts ships on the sea.
 *
 * A ship sails straight on until the water ahead shoals, then puts its helm over until
 * the way is clear again, so it follows coasts and rounds headlands without a chart.
 * Ships appear on open water near the avatar and are dropped once left far behind.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('../../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @returns {(dt: number, x: number, y: number, wind: number,
 *   sea: { riseAt: (x: number, z: number) => number }) =>
 *   { ships: Ship[], wakes: number[][] }} Call each frame with the frame time, the
 *   avatar's position in tiles, how hard the wind is blowing, 0–1, and the sea at this
 *   moment, in whose surface a ship floats. Gives the ships at sea, oldest first, and a
 *   point astern of each ship under way whose wake should spread a new ring this frame,
 *   in meters east and south.
 */
export function createShipCourses(manifest, sampler) {
  const { tileSizeMeters: ts, widthTiles, heightTiles, seaLevel } = manifest
  const rng = mulberry32(SEED)
  // Deep enough to float in, and not frozen over.
  const deep = (/** @type {number} */ x, /** @type {number} */ y) =>
    sampler.heightAt(x, y) < seaLevel - DRAUGHT
    && seaIceAt(x * ts, y * ts, widthTiles * ts, heightTiles * ts) < ICEBOUND
  const searoom = (/** @type {number} */ x, /** @type {number} */ y) =>
    deep(x, y) && deep(x + SEAROOM, y) && deep(x - SEAROOM, y)
    && deep(x, y + SEAROOM) && deep(x, y - SEAROOM)
  /** @type {Ship[]} */
  const fleet = []
  let search = 0
  let launched = 0
  // Time as the frames have counted it, in seconds: it stops while the picture does.
  let seconds = 0

  return (length, x, y, wind, sea) => {
    const dt = frameLength(length)
    /** @type {number[][]} */
    const wakes = []

    seconds += dt

    search -= dt

    if (search <= 0 && fleet.length < FLEET) {
      search = LOOKOUT

      for (let tries = 0; tries < TRIES; tries++) {
        const sx = x + (rng() * 2 - 1) * HORIZON
        const sy = y + (rng() * 2 - 1) * HORIZON

        if (searoom(sx, sy) && Math.hypot(sx - x, sy - y) > HULL_DOWN) {
          fleet.push({
            id: launched++,
            x: sx,
            y: sy,
            heading: rng() * Math.PI * 2,
            helm: rng() < 0.5 ? 1 : -1,
            trail: 0,
            px: 0,
            py: 0,
            pz: 0,
            pitch: 0,
            roll: 0,
          })
          break
        }
      }
    }

    for (let i = fleet.length - 1; i >= 0; i--) {
      const ship = fleet[i]
      const dx = nearestWrappedDelta(ship.x, x, widthTiles)
      const dy = nearestWrappedDelta(ship.y, y, heightTiles)

      if (Math.hypot(dx, dy) > HORIZON * LEFT_BEHIND) {
        fleet.splice(i, 1)
        continue
      }

      const bowX = Math.sin(ship.heading)
      const bowY = Math.cos(ship.heading)
      const clear = deep(ship.x + bowX * SOUNDINGS[0], ship.y + bowY * SOUNDINGS[0])
        && deep(ship.x + bowX * SOUNDINGS[1], ship.y + bowY * SOUNDINGS[1])
      const way = (DRIFT + WIND_ON_SAILS * wind) * (clear ? 1 : WAY_IN_STAYS)

      if (!clear) {
        ship.heading += ship.helm * dt * HELM
      }

      ship.x += bowX * way * dt
      ship.y += bowY * way * dt
      ship.trail -= dt * way * WAKE_RINGS

      ship.px = (x + dx) * ts
      ship.pz = (y + dy) * ts

      if (ship.trail <= 0) {
        ship.trail = 1
        wakes.push([ship.px - bowX * ASTERN, ship.pz - bowY * ASTERN])
      }

      // Borne by the water: the hull rises and falls with the tide and the swell where
      // it is, as the surface drawn round it does.
      ship.py = seaLevel * ts + sea.riseAt(ship.px, ship.pz)
      ship.pitch = Math.sin(seconds * PITCHING[0] + ship.id * PITCHING[1]) * PITCH
      ship.roll = Math.sin(seconds * ROLLING[0] + ship.id * ROLLING[1])
        * (ROLL + ROLL_IN_WIND * wind)
    }

    return { ships: fleet, wakes }
  }
}
