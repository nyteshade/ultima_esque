// @ts-check

// The plain rule of the glass that carries a flame behind it, and of window panes: how
// dark the glass is and how strongly it glows for the time of day. `glass.js` sets the
// materials by it. No imports, so this file loads under Node and the rule can be tested
// there. `native/rules/src/models/lamp_glow.rs` is the same rule in Rust.

/** The colour of lamp glass by day and by night, as the sRGB hex text a page would show. */
export const GLASS_DAY = '#27384a'
export const GLASS_NIGHT = '#3a2c1c'

/** The colour of the flame behind the glass. */
export const FLAME = '#ffc46a'

/** How strongly a lamp glows in full dark. */
export const LAMP_FULL = 1.6

/** How much of its glow a window loses once the whole household is abed. */
export const WINDOW_ABED_LOSS = 0.8

/**
 * Says how strongly a lamp glows.
 *
 * @param {number} day - How much daylight there is, 0–1.
 * @returns {number} The glow: 0 in full daylight, `LAMP_FULL` in full dark.
 */
export function lampGlow(day) {
  return (1 - day) * LAMP_FULL
}

/**
 * Says how strongly a window pane glows with lamplight from inside. Windows go dark in
 * the small hours.
 *
 * @param {number} glow - How strongly the lamps glow, from `lampGlow`.
 * @param {number} asleep - How much of the settlement is abed, 0–1, from `abed`.
 * @returns {number} The pane's glow.
 */
export function windowGlow(glow, asleep) {
  return glow * (1 - WINDOW_ABED_LOSS * asleep)
}
