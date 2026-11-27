// @ts-check

import { FACINGS } from '../../shared/manifest-check.mjs'

/**
 * The eight ways a landmark's front can look, in order of the turn that carries a front
 * that looks south round to them: an eighth of a turn each, toward the east first. A
 * landmark's `rotation` in the world's manifest is its place in this list times a
 * quarter of pi. The list itself is kept with the manifest's check, in
 * `shared/manifest-check.mjs`; `native/world/src/manifest/facing.rs` is the same list.
 */
export { FACINGS }

/** The four ways a settlement's gate can look: its walls stand square to the map. */
export const GATE_FACINGS = Object.freeze(['south', 'east', 'north', 'west'])

/**
 * @param {string} facing - One of `FACINGS`.
 * @returns {number} The turn about the vertical that looks that way, in radians.
 * @throws {Error} For a word that is no facing.
 */
export function facingTurn(facing) {
  const eighths = FACINGS.indexOf(facing)

  if (eighths < 0) {
    throw new Error(`"${facing}" is no facing; expected one of ${FACINGS.join(', ')}`)
  }

  return eighths * (Math.PI / 4)
}

/**
 * @param {string} facing - One of `FACINGS`.
 * @returns {{ x: number, y: number }} One step that way on the map, where x runs east and
 *   y south. A diagonal facing steps on both axes.
 */
export function facingStep(facing) {
  const turn = facingTurn(facing)

  // Adding 0 makes a rounded-down -0 a plain 0.
  return { x: Math.round(Math.sin(turn)) + 0, y: Math.round(Math.cos(turn)) + 0 }
}

/**
 * Turns a point of a landmark's own frame into steps east and south on the map. In its
 * own frame x runs across its front (east, when it faces south) and z out through its
 * front, as in the model library.
 *
 * @param {number} turn - The landmark's rotation, in radians.
 * @param {number} x - Along its own x.
 * @param {number} z - Along its own z.
 * @returns {{ x: number, y: number }} East and south of its middle, in the same unit.
 */
export function toMap(turn, x, z) {
  const cos = Math.cos(turn)
  const sin = Math.sin(turn)

  return { x: x * cos + z * sin, y: -x * sin + z * cos }
}

/**
 * The reverse of `toMap`: where a point east and south of a landmark's middle is in the
 * landmark's own frame.
 *
 * @param {number} turn - The landmark's rotation, in radians.
 * @param {number} east - East of its middle.
 * @param {number} south - South of its middle.
 * @returns {{ x: number, z: number }} Along its own x and z.
 */
export function toOwn(turn, east, south) {
  const cos = Math.cos(turn)
  const sin = Math.sin(turn)

  return { x: east * cos - south * sin, z: east * sin + south * cos }
}
