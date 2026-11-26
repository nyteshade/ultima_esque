// @ts-check

// The plain rule of a village's people at work in its fields: what each wears, which way
// each faces, and how each bends to the hoe. Where they stand is `farmhandsOf` in
// `bystanders.js`; `chunk-farmhands.js` draws them. No imports, so this file loads under
// Node and the rule can be tested there. `native/rules/src/farmhand_work.rs` is the same
// rule in Rust.

/** The colours a farmhand's smock and cloak are picked from. */
export const SMOCKS = ['#8a7a4a', '#7a6a52', '#6a7a5a', '#9a8a6a']

/** The colour of every farmhand's hose. */
export const FARMHAND_HOSE = '#4a3f34'

/** One farmhand in this many wears a skirt. */
const SKIRT_EVERY = 3

/** The slimmest farmhand's girth, how many girths there are and the step between them. */
const GIRTH_SLIM = 0.95
const GIRTHS = 5
const GIRTH_STEP = 0.05

/**
 * A farmhand's number picks one of this many facings, each this many to the radian: a
 * full turn in hundredths of a radian, to the whole number below.
 */
const FACINGS = 628
const FACINGS_PER_RADIAN = 100

/** How far apart in their stroke two farmhands of one village are, in radians. */
export const BEAT_APART = 1.7

/** How fast the hoe rises and falls, in radians of the stroke a second. */
const STROKE_RATE = 1.9

/** How far a farmhand leans standing, in radians, and how much farther at full stroke. */
const LEAN_STANDING = 0.12
const LEAN_STROKE = 0.3

/**
 * Where the hoe is held, in meters in the figure's own frame, how far it is tipped
 * forward, in radians, and its length and thickness, in meters.
 */
export const HOE = { x: 0.22, y: 0.95, z: 0.42, tilt: 0.9, length: 1.5, radius: 0.018 }

/**
 * Says what a farmhand looks like.
 *
 * @param {number} key - The farmhand's own number, from `farmhandsOf`: a whole number
 *   from 0 up to 2 to the power 32.
 * @returns {{ tunic: string, hose: string, cloak: string, hat: 'straw', skirt: boolean,
 *   girth: number }} The palette and build `createCharacter` takes.
 */
export function farmhandLook(key) {
  return {
    tunic: SMOCKS[key % SMOCKS.length],
    hose: FARMHAND_HOSE,
    // Shifted as an unsigned number: a signed shift makes the upper half of the keys
    // negative, and a negative place in the list is no colour at all.
    cloak: SMOCKS[(key >>> 3) % SMOCKS.length],
    hat: 'straw',
    skirt: key % SKIRT_EVERY === 0,
    girth: GIRTH_SLIM + (key % GIRTHS) * GIRTH_STEP,
  }
}

/**
 * @param {number} key - The farmhand's own number.
 * @returns {number} The way the farmhand faces, in radians about the vertical, from 0
 *   up to 6.27.
 */
export function farmhandHeading(key) {
  return (key % FACINGS) / FACINGS_PER_RADIAN
}

/**
 * Says how far through a stroke of the hoe a farmhand is: bend to the stroke, straighten,
 * and stand a moment before the next.
 *
 * @param {number} seconds - The frame's time, in seconds.
 * @param {number} index - Which of the village's farmhands this is, from 0.
 * @returns {{ stroke: number, lean: number }} The stroke, 0 standing to 1 at its lowest,
 *   and how far the figure leans forward, in radians.
 */
export function hoeStroke(seconds, index) {
  const stroke = Math.max(0, Math.sin(seconds * STROKE_RATE + index * BEAT_APART))

  return { stroke, lean: LEAN_STANDING + LEAN_STROKE * stroke * stroke }
}
