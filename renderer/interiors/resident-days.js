// @ts-check

import { frameLength } from '../frame-step.js'
import { DRIVEN_IN } from '../weather/outlook.js'
import { withinHours } from './hours.js'

/** Height at which someone lying in a bed rests, in meters: half sunk in the blanket. */
export const BED_TOP = 0.62

/** How far toward the foot of the bed from its middle a sleeper's feet are, in meters. */
const BED_FOOT = 0.9

/** How dark it must be, 0–1, before someone with a bed is in it. */
const ABED_ABOVE = 0.8

/** The hour of the day after which rain brings those with a seat to it early. */
const SHELTER_AFTER = 8

/** How near a visitor must come for someone to turn and face them, in meters. */
const NOTICES_WITHIN = 4.5

/** How far to either side someone sitting can turn, in radians. */
const SEATED_TURN = 0.7

/** How fast someone turns toward what they look at: the share of the way per second. */
const TURN_RATE = 3

/** The half width given to the floor someone has left: a negative size can't be hit. */
export const NOT_THERE = -9

/**
 * @typedef {object} ResidentPlan
 * @property {number} x - Where they stand or sit, in meters.
 * @property {number} z - Where they stand or sit, in meters.
 * @property {number} turn - Which way they face when left alone, in radians.
 * @property {number} [seat] - Height of the seat they sit on, in meters.
 * @property {{ x: number, z: number }} [bed] - Middle of the bed they sleep in.
 * @property {[number, number]} [hours] - The hours between which they are here at all.
 * @property {string} [trade] - Their post.
 * @property {number} girth - Half the width of floor they take up, in meters.
 */

/**
 * @typedef {object} ResidentDay
 * @property {number} x - Where they stand or sit, in meters.
 * @property {number} z - Where they stand or sit, in meters.
 * @property {string} [trade] - Their post.
 * @property {boolean} seated - True for someone who sits.
 * @property {boolean} away - True while they are somewhere else.
 * @property {boolean} asleep - True while they are in bed.
 * @property {boolean} lying - True while they are drawn lying in their bed.
 * @property {{ x: number, y: number, z: number } | null} bedAt - Where they lie while
 *   `lying`, in meters; `null` for someone with no bed.
 * @property {number} facing - Which way they face, in radians about the vertical axis.
 * @property {number} hw - Half the width of floor they block now, in meters: their girth,
 *   or `NOT_THERE` while they are away or abed.
 */

/**
 * Decides how the people a place's plan puts in it keep their day.
 *
 * Each stands or sits where the plan says. They notice company: one turns to face a
 * visitor who comes close and turns back to what it was doing when the visitor moves
 * off. Some are only there for part of the day, and some go to bed at night. Nobody is
 * in the way, or can be spoken to, while they are away or asleep.
 *
 * @param {ResidentPlan[]} plans - The people.
 * @returns {{ residents: ResidentDay[],
 *   update: (lasted: number, air: { light: { day: number, hour: number },
 *   conditions: { fall: number } }, visitor: { x: number, z: number }) => void,
 *   awake: () => { x: number, z: number, trade?: string }[] }} `residents` is everyone,
 *   as they are now. Call `update` each frame with how long the frame lasted, in seconds (taken as
 *   `frameLength` takes it), the sky and where the
 *   visitor is. `awake` lists where the people who can be spoken to are, in meters, and
 *   the post each keeps.
 */
export function createResidentDays(plans) {
  const residents = plans.map((plan) => ({
    x: plan.x,
    z: plan.z,
    trade: plan.trade,
    seated: plan.seat !== undefined,
    away: false,
    asleep: false,
    lying: false,
    bedAt: plan.bed ? { x: plan.bed.x, y: BED_TOP, z: plan.bed.z + BED_FOOT } : null,
    facing: plan.turn,
    hw: plan.girth,
    home: plan.turn,
    hours: plan.hours,
    girth: plan.girth,
  }))

  return {
    residents,
    update: (lasted, air, visitor) => {
      const dt = frameLength(lasted)
      const night = 1 - air.light.day
      const { hour } = air.light

      for (const resident of residents) {
        const { home, x, z, seated, hours } = resident
        const abed = Boolean(resident.bedAt) && night > ABED_ABOVE

        // Some people are only here for part of the day. Rain brings those with a seat
        // to come to in early: nobody waits for evening to get out of the wet.
        const sheltering = seated && air.conditions.fall > DRIVEN_IN && hour > SHELTER_AFTER

        resident.away = !withinHours(hour, hours) && !sheltering
        // Nobody is in the way where nobody is standing.
        resident.hw = !resident.away && !abed ? resident.girth : NOT_THERE

        if (resident.away) {
          continue
        }

        // After dark, someone with a bed is in it: flat on their back, head on the
        // pillow, and not to be disturbed.
        resident.asleep = abed
        resident.lying = abed

        if (abed) {
          resident.facing = 0

          continue
        }

        const near = Math.hypot(visitor.x - x, visitor.z - z) < NOTICES_WITHIN
        const toward = near ? Math.atan2(visitor.x - x, visitor.z - z) : home
        const aside = Math.atan2(Math.sin(toward - home), Math.cos(toward - home))

        // Someone sitting only turns as far as the seat allows.
        const wanted = home
          + (seated ? Math.max(-SEATED_TURN, Math.min(SEATED_TURN, aside)) : aside)
        const now = resident.facing
        const turn = Math.atan2(Math.sin(wanted - now), Math.cos(wanted - now))

        resident.facing = now + turn * Math.min(1, dt * TURN_RATE)
      }
    },
    awake: () => residents.filter(({ asleep, away }) => !asleep && !away)
      .map(({ x, z, trade }) => ({ x, z, trade })),
  }
}
