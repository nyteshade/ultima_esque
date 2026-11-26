// @ts-check

// The plain rule of a traveller's campfire: how it flares and gutters, how bright it is,
// where it burns beside its owner and how far off it is heard. `campfire.js` builds the
// camp and `travellers.js` tends it by this. No imports, so this file loads under Node
// and the rule can be tested there. `native/rules/src/people/campfire.rs` is the same
// rule in Rust.

/** How bright a well-fed fire's light is at rest, in three.js's units for a point light. */
export const FIRE_LIGHT = 15

/** Color of the fire's light, how far it reaches, in meters, and how fast it falls off. */
export const FIRE_LIGHT_COLOR = '#ff9a4a'
export const FIRE_LIGHT_REACH = 16
export const FIRE_LIGHT_DECAY = 1.7

/** Color of the flame. */
export const FLAME_COLOR = '#ffb347'

/** How far off a campfire can be heard, in meters. */
export const EARSHOT = 14

/** How far in front of its owner a fire burns, in meters. */
export const FIRE_AHEAD = 1.2

/**
 * A fire flares by up to `FLARE` of itself, to two rhythms at once, in radians per
 * second. Each fire is `FLARE_APART` radians out of step with the next in each rhythm:
 * the next by its owner's own number, which a fire keeps for as long as it burns.
 */
const FLARE = 0.18
const FLARE_RHYTHMS = Object.freeze([11, 6.3])
const FLARE_APART = Object.freeze([3, 1])

/** How much of itself a fire has burned down by once everyone is abed. */
const EMBERS = 0.6

/** How much of itself a fire loses in the hardest rain. */
const DOUSED = 0.55

/** A flame's height: this share of itself steady, and the rest by how it flares. */
const FLAME_STEADY = 0.8
const FLAME_LEAPS = 0.4

/**
 * Says how much a fire is flaring.
 *
 * @param {number} seconds - Time as the frames have counted it, in seconds.
 * @param {number} index - Which fire it is: its owner's own number, never its place in a
 *   list, so that a fire flares the same whoever else comes and goes.
 * @returns {number} What its size and light are multiplied by, about 1.
 */
export function fireFlare(seconds, index) {
  return 1 + FLARE
    * Math.sin(seconds * FLARE_RHYTHMS[0] + index * FLARE_APART[0])
    * Math.sin(seconds * FLARE_RHYTHMS[1] + index * FLARE_APART[1])
}

/**
 * Says how well a fire is burning. It is built up in the evening, burns down to embers
 * while its owner sleeps, and gutters in the rain.
 *
 * @param {number} abed - How much of everyone is abed, 0–1.
 * @param {number} fall - How hard rain or snow is falling, 0–1.
 * @returns {number} The share of a full fire that is burning, 0–1.
 */
export function fireFed(abed, fall) {
  return (1 - EMBERS * abed) * (1 - DOUSED * fall)
}

/**
 * @param {number} flare - How much the fire is flaring, from `fireFlare`.
 * @param {number} fed - How well it is burning, from `fireFed`.
 * @returns {number} How bright its light is, in three.js's units for a point light.
 */
export function fireLight(flare, fed) {
  return FIRE_LIGHT * flare * fed
}

/**
 * @param {number} flare - How much the fire is flaring, from `fireFlare`.
 * @param {number} fed - How well it is burning, from `fireFed`.
 * @returns {number[]} How large the flame is, as shares of the model's width, height and
 *   depth.
 */
export function flameSize(flare, fed) {
  return [flare * fed, (FLAME_STEADY + FLAME_LEAPS * flare) * fed, flare * fed]
}

/**
 * Says where a camper's fire burns: in front of them, the way they face.
 *
 * @param {number} x - Where the camper sits, in meters east.
 * @param {number} z - Where the camper sits, in meters south.
 * @param {number} turn - Which way the camper faces, in radians.
 * @returns {number[]} The fire's place, in meters east and south.
 */
export function firePlace(x, z, turn) {
  return [x + Math.sin(turn) * FIRE_AHEAD, z + Math.cos(turn) * FIRE_AHEAD]
}

/**
 * @param {number} away - How far off a burning fire is, in meters.
 * @returns {number} How loud it is from there, from 1 beside it to 0 at `EARSHOT`.
 */
export function fireHeard(away) {
  return Math.max(0, 1 - away / EARSHOT)
}
