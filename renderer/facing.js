// @ts-check

// Which way a thing faces that is going somewhere. One rule for everything that turns to
// face the way it moves: bats, birds, fish, herds, rabbits, travellers and their mules.
// Imported by a relative path, so this file loads under Node.
// `native/rules/src/facing.rs` is the same in Rust.
import { nearestCopy } from '../shared/wrap.mjs'

/**
 * Says which way something faces that is going `east` and `south` at once.
 *
 * A heading worked out from two places close together is only as good as the places: a
 * place a hair off turns the heading by far more than a hair. So the fixtures hold this
 * rule to the steps the JavaScript took, and each creature's place to its own.
 *
 * @param {number} east - How far it goes east, in any unit.
 * @param {number} south - How far it goes south, in the same unit.
 * @returns {number} The heading, in radians: 0 is south and a quarter turn is east, as a
 *   model that faces +z is turned about the upright axis. 0 for one going nowhere.
 */
export function facing(east, south) {
  return Math.atan2(east, south)
}

/**
 * Says how far something went along one axis since it was last placed, on a map that
 * repeats. What follows a viewer is placed afresh each frame, and the viewer may be
 * handed over a whole map from where it last was: the same place. The step is then
 * measured from the copy of the last place nearest the new one, not across the map.
 *
 * @param {number} now - Where it is, in meters.
 * @param {number} before - Where it was last placed, in meters.
 * @param {number} period - How far the map runs along this axis before it repeats, in
 *   meters.
 * @returns {number} How far it went, in meters: `now - before` exactly, unless that is
 *   more than half the map.
 */
export function stepAcross(now, before, period) {
  return now - nearestCopy(before, now, period)
}
