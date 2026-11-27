// @ts-check

/** How far the tide rises above and falls below mean sea level, in meters. */
export const TIDE_REACH = 0.14

/** The hour of the first high water: half past one, morning and afternoon. */
const HIGH_WATER_HOUR = 1.5

/** Hours in a day. */
const HOURS_IN_A_DAY = 24

/**
 * Gives the height of the tide at an hour of the day: two high waters and two low in each
 * day, with high water at half past one, morning and afternoon.
 *
 * @param {number} hour - The hour of the day, 0–24.
 * @returns {number} How far the sea stands above mean sea level, in meters.
 */
export function tideAt(hour) {
  return TIDE_REACH * Math.cos((hour - HIGH_WATER_HOUR) / HOURS_IN_A_DAY * Math.PI * 4)
}
