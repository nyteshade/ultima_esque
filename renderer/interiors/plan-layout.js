// @ts-check

import { DOOR_WIDTH } from './room-sizes.js'
import { GATE_WIDTH } from './yard-sizes.js'

/** @typedef {import('./interior.js').RoomPlan} RoomPlan */

/** A thing at least this tall, in meters, makes the camera rise to look over it. */
const TALL = 2.5

/** How far round a tall thing the camera keeps above it, in meters. */
const TALL_MARGIN = 0.6

/** How far above a tall thing the camera keeps, in meters. */
const OVER_TALL = 0.8

/** The lowest the camera comes to the floor of a place, in meters. */
const CAMERA_FLOOR = 0.4

/** One townsperson walks the streets for each of this many square meters. */
const GROUND_PER_PERSON = 700

/** The most street lamps that cast light: a scene can afford only so many lights. */
const LIT_LAMPS = 6

/** How far the customer's side of a stall is from its keeper, along x and z, in meters. */
const CUSTOMER_X = -0.3
const CUSTOMER_Z = 3

/** How far a thing keeps the grass off beyond its own edge, in meters. */
const GRASS_CLEAR = 0.3

/** The least of the way from its subject a confined camera is ever drawn in to. */
const LEAST_KEPT = 0.12

/** How far inside a room's walls the camera stays, in meters. */
const CAMERA_WALL_CLEAR = 0.3

/**
 * Works out, from a place's plan, where its doors are, where its people have reason to
 * go, how many walk its streets, which of its lamps are lit and how the camera behaves.
 * Where the avatar may stand and where it appears is `standingRoom`'s.
 *
 * @param {RoomPlan} plan - The plan.
 * @returns {{ doors: import('./interior.js').Door[], haunts: { x: number, z: number }[],
 *   folk: number, lamps: { x: number, y: number, z: number }[],
 *   chimneys: { x: number, y: number, z: number }[], sleepers: boolean,
 *   covered: (x: number, z: number) => boolean,
 *   clearanceAt: (x: number, z: number) => number, maxDistance: number, pitch: number,
 *   confine: (position: { x: number, y: number, z: number },
 *   focus: { x: number, y: number, z: number }) => { x: number, y: number, z: number } }}
 *   `doors` are the ways out and further in, the way out first. `haunts` are doors and
 *   the customer's side of stalls. `folk` is how many townsfolk an open-air place has.
 *   `lamps` are the street lamps that cast light. `chimneys` are where smoke leaves.
 *   `sleepers` is true where someone has a bed. `covered` is true where no grass grows.
 *   `clearanceAt` is the lowest the camera may be over a point, `maxDistance` the
 *   farthest it may be from the avatar, both in meters, and `pitch` the angle it starts
 *   at, in radians. `confine` gives the place a camera at `position`, looking at
 *   `focus`, is drawn in to so that it stays inside a roofed room.
 */
export function planLayout(plan) {
  const outdoor = Boolean(plan.outdoor)
  const colliders = plan.items.flatMap((item) => (item.collider ? [item.collider] : []))
  const paved = plan.items.flatMap((item) => (item.paved ? [item.paved] : []))
  const tall = colliders.filter((collider) => (collider.h ?? 0) > TALL)
  const halfW = plan.w / 2
  const halfD = plan.d / 2
  const way = outdoor ? GATE_WIDTH : DOOR_WIDTH

  return {
    doors: [
      {
        x: 0,
        z: halfD - (outdoor ? 2.5 : 1.4),
        r: way / 2 + (outdoor ? 1.5 : 0.8),
        to: null,
        label: 'leave',
      },
      ...plan.items.flatMap((item) => (item.door ? [item.door] : [])),
    ],
    // People walk to doors, and to the customer's side of any stall with someone at it.
    haunts: plan.items.flatMap((item) => [
      ...(item.door ? [{ x: item.door.x, z: item.door.z }] : []),
      ...(item.person?.trade === 'trader'
        ? [{ x: item.person.x + CUSTOMER_X, z: item.person.z + CUSTOMER_Z }]
        : []),
    ]),
    folk: outdoor ? Math.round(plan.w * plan.d / GROUND_PER_PERSON) : 0,
    lamps: outdoor
      ? plan.items.flatMap((item) => (item.lamp ? [item.lamp] : [])).slice(0, LIT_LAMPS)
      : [],
    chimneys: plan.items.flatMap((item) => (item.smoke ? [item.smoke] : [])),
    sleepers: plan.items.some((item) => item.person?.bed),
    covered: (x, z) => [...paved, ...colliders].some((c) =>
      Math.abs(x - c.x) < c.hw + GRASS_CLEAR && Math.abs(z - c.z) < c.hd + GRASS_CLEAR),
    clearanceAt: (x, z) => {
      const over = tall.find((c) =>
        Math.abs(x - c.x) < c.hw + TALL_MARGIN && Math.abs(z - c.z) < c.hd + TALL_MARGIN)

      return over ? /** @type {number} */ (over.h) + OVER_TALL : CAMERA_FLOOR
    },
    maxDistance: outdoor ? 46 : Math.min(9, plan.d * 0.55),
    pitch: outdoor ? 0.62 : 0.7,
    confine: (position, focus) => {
      if (outdoor) {
        return { x: position.x, y: position.y, z: position.z }
      }

      const limits = [
        [position.x - focus.x, focus.x, halfW - CAMERA_WALL_CLEAR],
        [position.z - focus.z, focus.z, halfD - CAMERA_WALL_CLEAR],
        [position.y - focus.y, focus.y, plan.h * 1.5],
      ]
      let keep = 1

      for (const [step, from, limit] of limits) {
        if (Math.abs(from + step) > limit && step !== 0) {
          keep = Math.min(keep, Math.max(0, (Math.sign(step) * limit - from) / step))
        }
      }

      const kept = Math.max(LEAST_KEPT, keep)

      // The same sums as three.js's `Vector3.lerpVectors(focus, position, kept)`.
      return {
        x: focus.x + (position.x - focus.x) * kept,
        y: focus.y + (position.y - focus.y) * kept,
        z: focus.z + (position.z - focus.z) * kept,
      }
    },
  }
}
