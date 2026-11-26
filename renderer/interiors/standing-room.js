// @ts-check

/** @typedef {import('./interior.js').RoomPlan} RoomPlan */

/** How close to something solid the avatar's center may come, in meters. */
export const AVATAR_RADIUS = 0.42

/**
 * How far inside the wall of an open-air place the avatar must stay, in meters: the
 * wall's own thickness and the walk along its foot.
 */
const YARD_EDGE = 1.2

/** How far in from the door of a roofed room the avatar appears, in meters. */
const ROOM_ENTRY = 2.4

/** How far in from the gate of an open-air place the avatar appears, in meters. */
const YARD_ENTRY = 5

/**
 * Where the avatar may stand in a planned place, and where it appears on entering.
 *
 * The place is centered on the origin and its door or gate is in the wall at positive z.
 * The avatar appears on the center line, a little way in from that door.
 *
 * A plan that puts something solid where the avatar appears is refused: an avatar that
 * starts inside a thing can step neither way out of it.
 *
 * @param {RoomPlan} plan - The plan.
 * @returns {{ blocked: (x: number, z: number) => boolean, spawn: { x: number, z: number } }}
 *   `blocked` is true where the avatar can't stand. `spawn` is where it appears.
 * @throws {RangeError} If the avatar would appear inside something solid.
 */
export function standingRoom(plan) {
  const colliders = plan.items.flatMap((item) => (item.collider ? [item.collider] : []))
  const halfW = plan.w / 2
  const halfD = plan.d / 2
  const edge = plan.outdoor ? YARD_EDGE : AVATAR_RADIUS
  const blocked = (/** @type {number} */ x, /** @type {number} */ z) =>
    Math.abs(x) > halfW - edge || Math.abs(z) > halfD - edge
    || colliders.some((c) =>
      Math.abs(x - c.x) < c.hw + AVATAR_RADIUS && Math.abs(z - c.z) < c.hd + AVATAR_RADIUS)
  const spawn = { x: 0, z: halfD - (plan.outdoor ? YARD_ENTRY : ROOM_ENTRY) }

  if (blocked(spawn.x, spawn.z)) {
    throw new RangeError(
      `The ${plan.title} has something solid at ${spawn.x},${spawn.z}, where the avatar `
      + 'appears on entering',
    )
  }

  return { blocked, spawn }
}
