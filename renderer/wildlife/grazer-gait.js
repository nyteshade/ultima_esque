// @ts-check

// The plain rule of how a grazing animal moves its legs and its neck: walking, standing
// with its head to the grass, lying down, and plodding along on a lead. `grazer.js`
// builds the animal; `herds.js` and the pack mules of `people/travellers.js` pose it by
// this. Imported by a relative path, so this file loads under Node and the rule can be
// tested there. `native/rules/src/wildlife/grazer.rs` is the same rule in Rust.
import { frameLength } from '../frame-step.js'

/**
 * How many legs a grazer has. Their order is the order `grazer.js` hinges them in, and the
 * order of `LEG_BEATS`: front left, front right, hind left, hind right.
 */
export const GRAZER_LEGS = 4

/** How far a walking animal's legs swing each way, in radians. */
export const WALK_SWING = 0.45

/** How far the legs are folded under an animal lying down, in radians: forelegs forward. */
export const LYING_FOLD = 1.45

/** A whole stride, in radians. */
const STRIDE = Math.PI * 2

/**
 * How long after the hind foot of its own side a fore foot is set down, as a share of a
 * stride. A grazing animal walks in four beats, one foot at a time: left hind, left fore,
 * right hind, right fore. At a quarter the four beats are even; at a half each fore foot
 * lands with the hind foot opposite and the walk has become a trot. A cow or a deer at a
 * walk is between the two, nearer the even walk, so that a hind foot and the fore foot
 * opposite it come down close together (here a fifth of a stride apart) without ever
 * landing at once.
 */
const FORE_AFTER_HIND = 0.3

/** The two hind feet, and so the two fore feet, are set down half a stride apart. */
const SIDE_AFTER_SIDE = 0.5

/**
 * When in the stride each leg is furthest forward, as a share of a stride, in the order
 * of the legs: front left, front right, hind left, hind right. The left hind leg leads
 * the count; the right hind follows it by `SIDE_AFTER_SIDE` and each fore leg follows the
 * hind leg of its own side by `FORE_AFTER_HIND`. No two are alike, so no two legs swing
 * together.
 */
export const LEG_BEATS = Object.freeze([
  FORE_AFTER_HIND, SIDE_AFTER_SIDE + FORE_AFTER_HIND, 0, SIDE_AFTER_SIDE,
])

/** The first of the hind legs: legs before it fold forward, the rest back. */
const FIRST_HIND_LEG = 2

/**
 * How far the neck is lowered, in radians: carried level at a walk, half down while the
 * animal is lying, and right down to the grass while it stands and grazes.
 */
const NECK_WALKING = 0.1
const NECK_LYING = 0.45
const NECK_GRAZING = 1.25

/** An animal more than this far down, 0–1, holds its neck as one lying. */
const LYING_FROM = 0.5

/** The share of the way to where it should be the neck goes in a second. */
const NECK_EASE = 2

/** How far a mule's legs swing at a full plod, in radians. */
const PLOD_SWING = 0.4

/**
 * A mule's legs swing in full once it is pulled along one part in this of a tile in a
 * frame, and less for less.
 */
const PLOD_FULL = 400

/** How far a mule on a lead carries its neck lowered, in radians. */
export const MULE_NECK = 0.25

/**
 * Says how far a leg is swung in a stride.
 *
 * @param {number} stride - How far through its stride the animal is, in radians.
 * @param {number} index - Which leg, from 0: front left, front right, hind left, hind
 *   right.
 * @param {number} swing - How far the legs swing each way, in radians.
 * @returns {number} The leg's turn about its hip, in radians, forward above zero: each
 *   leg swings as the others do, as much later in the stride as `LEG_BEATS` sets it. Not
 *   a number for an index that is no leg.
 */
export function legSwing(stride, index, swing) {
  return Math.sin(stride - LEG_BEATS[index] * STRIDE) * swing
}

/**
 * Says how one leg of a grazer in a herd is held.
 *
 * @param {number} index - Which leg, from 0.
 * @param {boolean} walking - True while the animal is walking.
 * @param {number} stride - How far through its stride it is, in radians.
 * @param {number} down - How far it has lain down, 0–1.
 * @returns {number} The leg's turn about its hip, in radians: swinging at a walk, and
 *   otherwise folded under the animal as far as it has lain down.
 */
export function grazerLeg(index, walking, stride, down) {
  return walking
    ? legSwing(stride, index, WALK_SWING)
    : (index < FIRST_HIND_LEG ? LYING_FOLD : -LYING_FOLD) * down
}

/**
 * Moves a grazer's neck a frame nearer to where it should be.
 *
 * @param {number} neck - How far the neck is lowered now, in radians.
 * @param {boolean} walking - True while the animal is walking.
 * @param {number} down - How far it has lain down, 0–1.
 * @param {number} dt - The frame's length, in seconds, taken as `frameLength` has it.
 * @returns {number} How far the neck is lowered after the frame, in radians.
 */
export function grazerNeck(neck, walking, down, dt) {
  const wanted = walking ? NECK_WALKING : down > LYING_FROM ? NECK_LYING : NECK_GRAZING

  return neck + (wanted - neck) * Math.min(1, frameLength(dt) * NECK_EASE)
}

/**
 * Says how far a pack mule's legs swing as it is led.
 *
 * @param {number} pull - How far the lead pulled the mule along this frame, in tiles.
 * @returns {number} How far its legs swing each way, in radians: nothing while it
 *   stands, and no more than a full plod.
 */
export function muleSwing(pull) {
  return PLOD_SWING * Math.min(1, pull * PLOD_FULL)
}
