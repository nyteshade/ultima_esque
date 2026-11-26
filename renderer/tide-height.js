// @ts-check

/** How far the tide rises above and falls below mean sea level, in meters. */
export const TIDE_REACH = 0.14

/**
 * Gives the height of the tide at an hour of the day: two high waters and two low in each
 * day, with high water at half past one, morning and afternoon.
 *
 * @param {number} hour - The hour of the day, 0–24.
 * @returns {number} How far the sea stands above mean sea level, in meters.
 */
export function tideAt(hour) {
  return TIDE_REACH * Math.cos((hour - 1.5) / 24 * Math.PI * 4)
}
