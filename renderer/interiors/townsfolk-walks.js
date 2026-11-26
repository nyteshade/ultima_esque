// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rules can be tested there.
import { mulberry32 } from '../../shared/rng.mjs'
import { frameLength } from '../frame-step.js'

/** Colors townsfolk wear: tunics, hose and cloaks are all drawn from these. */
export const TUNICS = ['#7a4a3a', '#4a6a4a', '#8a7a4a', '#5a4a7a', '#8a5a2e', '#3f5f7a', '#6a6a6a']

/** Colors of their hair. */
export const HAIR = ['#2a2018', '#4a3324', '#7a5a34', '#b08a4a', '#8a8a8a']

/** Colors of their skin. */
export const SKIN = ['#d9a07a', '#c68a62', '#a8704a', '#e6b894', '#8a5a3c']

/** What they wear on their heads. Half go bareheaded. */
export const HATS = ['hood', 'straw', 'cap', '', '', '']

/** The share of townsfolk who wear a skirt. */
const SKIRTED = 0.45

/** The share of walks that end near a door or a stall, where there are any. */
const TO_A_HAUNT = 0.62

/** How far from a haunt a walk to it may end, across, in meters. */
const HAUNT_SPREAD = 2.2

/** How far inside the walls a walk to a haunt must end, in meters. */
const HAUNT_MARGIN = 3

/** How far inside the walls a walk to nowhere in particular ends, in meters. */
const WANDER_MARGIN = 4

/** How many places a person thinks of before giving up and going to stand by the gate. */
const TRIES = 30

/** How far inside the gate wall the place of last resort is, in meters. */
const BY_THE_GATE = 8

/** One person in this many keeps late hours, and carries a lantern. */
const LATE_ONE_IN = 4

/** How much daylight, 0–1, brings everyone else out of doors. */
const OUT_ABOVE = 0.35

/** A lantern is lit while there is less daylight than this, 0–1. */
const LANTERN_BELOW = 0.4

/** How near a visitor must come for a person to stop and face them, in meters. */
const MEETS_WITHIN = 2.1

/** How long, at least, someone who has been walked up to stays put, in seconds. */
const MEETING_PAUSE = 0.6

/** How near its end a walk counts as finished, in meters. */
const ARRIVED_WITHIN = 0.4

/** How long, in seconds, a person goes round something before going somewhere else. */
const STUCK_FOR = 5

/**
 * @typedef {object} Townsperson
 * @property {{ tunic: string, hose: string, hair: string, skin: string, cloak: string,
 *   skirt: boolean, hat: string | undefined, girth: number, height: number }} look - What
 *   they look like and wear.
 * @property {boolean} lantern - True for one who keeps late hours and carries a lantern.
 * @property {{ x: number, z: number }} at - Where they are, in meters.
 * @property {{ x: number, z: number }} goal - Where they are walking to, in meters.
 * @property {number} wait - How long they still stand where they are, in seconds.
 * @property {number} pace - How fast they walk, in meters per second.
 * @property {number} index - Which of the townsfolk they are, from 0.
 * @property {number} stuck - How long they have been going round something, in seconds.
 * @property {number} turn - Which way they face, in radians about the vertical axis.
 * @property {boolean} out - True while they are out in the streets.
 * @property {boolean} lit - True while their lantern is lit.
 * @property {number} speed - How fast they moved this frame, in meters per second.
 */

/**
 * Decides who the townsfolk of an open-air place are and where each one walks.
 *
 * Each one picks somewhere to go, walks straight there, waits a while and picks again. If
 * something is in the way they go round it, and give up and choose somewhere else if
 * that takes too long. Most go indoors after dark, so the streets empty at night.
 *
 * @param {number} count - How many people.
 * @param {number} halfW - Half the place's width, in meters.
 * @param {number} halfD - Half the place's depth, in meters.
 * @param {(x: number, z: number) => boolean} blocked - True where nobody can stand.
 * @param {{ x: number, z: number }[]} [haunts] - Places people have reason to go: doors
 *   and market stalls. Most walks end near one of them.
 * @returns {{ people: Townsperson[],
 *   update: (lasted: number, day: number, visitor: { x: number, z: number }) => void,
 *   abroad: () => { x: number, z: number }[] }} `people` is everyone, as they are now.
 *   Call `update` each frame with how long the frame lasted, in seconds (taken as
 *   `frameLength` takes it), how much daylight there is, 0–1, and
 *   where the visitor is. `abroad` gives the positions of everyone out in the streets.
 */
export function createTownsfolkWalks(count, halfW, halfD, blocked, haunts = []) {
  const rng = mulberry32(count * 977 + Math.round(halfW * 13))
  const pick = (/** @type {string[]} */ list) => list[Math.floor(rng() * list.length)]
  const somewhere = () => {
    // More often than not a person is going somewhere in particular: to a door, or to
    // look over what a stall is selling.
    if (haunts.length > 0 && rng() < TO_A_HAUNT) {
      const haunt = haunts[Math.floor(rng() * haunts.length)]
      const x = haunt.x + (rng() - 0.5) * HAUNT_SPREAD
      const z = haunt.z + (rng() - 0.5) * HAUNT_SPREAD

      if (!blocked(x, z) && Math.abs(x) < halfW - HAUNT_MARGIN
        && Math.abs(z) < halfD - HAUNT_MARGIN) {
        return { x, z }
      }
    }

    for (let tries = 0; tries < TRIES; tries++) {
      const x = (rng() * 2 - 1) * (halfW - WANDER_MARGIN)
      const z = (rng() * 2 - 1) * (halfD - WANDER_MARGIN)

      if (!blocked(x, z)) {
        return { x, z }
      }
    }

    return { x: 0, z: halfD - BY_THE_GATE }
  }
  /** @type {Townsperson[]} */
  const people = Array.from({ length: count }, (_, index) => {
    const look = {
      tunic: pick(TUNICS),
      hose: pick(TUNICS),
      hair: pick(HAIR),
      skin: pick(SKIN),
      cloak: pick(TUNICS),
      skirt: rng() < SKIRTED,
      hat: pick(HATS) || undefined,
      girth: 0.88 + 0.32 * rng(),
      height: 0.86 + 0.2 * rng(),
    }
    const at = somewhere()
    // One in four keeps late hours, and carries a lantern to see by.
    const lantern = index % LATE_ONE_IN === 0

    return {
      look,
      lantern,
      at,
      goal: somewhere(),
      wait: rng() * 6,
      pace: 1.1 + 0.5 * rng(),
      index,
      stuck: 0,
      turn: 0,
      out: true,
      lit: lantern,
      speed: 0,
    }
  })

  return {
    people,
    abroad: () => people.filter((person) => person.out).map((person) => person.at),
    update: (lasted, day, visitor) => {
      const dt = frameLength(lasted)

      for (const person of people) {
        const dx = person.goal.x - person.at.x
        const dz = person.goal.z - person.at.z
        const far = Math.hypot(dx, dz)

        person.out = day > OUT_ABOVE || person.index % LATE_ONE_IN === 0
        person.lit = person.lantern && day < LANTERN_BELOW
        person.speed = 0

        if (!person.out) {
          continue
        }

        // Someone the visitor walks up to stops and turns to face them.
        const met = Math.hypot(visitor.x - person.at.x, visitor.z - person.at.z) < MEETS_WITHIN

        if (met) {
          person.wait = Math.max(person.wait, MEETING_PAUSE)
          person.turn = Math.atan2(visitor.x - person.at.x, visitor.z - person.at.z)
        }

        if (person.wait > 0) {
          person.wait -= dt
        }
        else if (far < ARRIVED_WITHIN) {
          person.goal = somewhere()
          person.wait = 2 + rng() * 8
        }
        else {
          const stride = person.pace * dt
          const x = person.at.x + dx / far * stride
          const z = person.at.z + dz / far * stride

          // Something in the way is walked round: along whichever side of it is open,
          // for a few seconds at most before thinking of somewhere else to go.
          const ways = [
            [x, z],
            [person.at.x + Math.sign(dx || 1) * stride, person.at.z],
            [person.at.x, person.at.z + Math.sign(dz || 1) * stride],
          ]
          const way = ways.find(([wx, wz]) => !blocked(wx, wz))

          person.stuck = way === ways[0] ? 0 : person.stuck + dt

          if (!way || person.stuck > STUCK_FOR) {
            person.goal = somewhere()
            person.stuck = 0
          }
          else {
            person.turn = Math.atan2(way[0] - person.at.x, way[1] - person.at.z)
            person.at.x = way[0]
            person.at.z = way[1]
            person.speed = person.pace
          }
        }
      }
    },
  }
}
