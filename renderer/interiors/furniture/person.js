// @ts-check

/** @typedef {import('./common.js').Item} Item */

/**
 * Someone who lives or works in the room. They stand, or sit, where they are put, and
 * go to bed at night if they have one.
 *
 * @param {number} x - Position, in meters.
 * @param {number} z - Position, in meters.
 * @param {number} turn - Which way they face, in radians. 0 faces the door.
 * @param {Parameters<typeof import('../../character/character.js').createCharacter>[0]}
 *   [palette] - What they look like and wear.
 * @param {number} [seat] - Height of the seat they are sitting on, in meters. Leave it
 *   out for someone standing.
 * @param {object} [habits] - How they keep their day.
 * @param {{ x: number, z: number }} [habits.bed] - Middle of the bed they sleep in, in
 *   meters, with its head toward -z. After dark they are found there, asleep.
 * @param {[number, number]} [habits.hours] - The hours of the day between which they are
 *   here at all, such as `[17, 1]` for someone who comes in of an evening.
 * @param {string} [habits.trade] - Their post, which decides what they talk about:
 *   `guard`, `innkeeper`, `keeper` or `lord`.
 * @returns {Item} The person. Others walk round them.
 */
export function person(x, z, turn, palette = {}, seat, habits = {}) {
  return {
    parts: [],
    collider: { x, z, hw: 0.25, hd: 0.25 },
    person: { x, z, turn, palette, seat, ...habits },
  }
}
