// @ts-check

import { uniform } from 'three/tsl'
import { TIDE_REACH, tideAt } from './tide-height.js'

export { TIDE_REACH }

/**
 * How far the sea stands above mean sea level right now, in meters. The water's surface
 * and the line of foam on the shore both follow it. Set it every frame with `turnTide`.
 */
export const tide = uniform(0)

/**
 * Sets the tide for the time of day: two high waters and two low in each day, with high
 * water a little after noon and after midnight.
 *
 * @param {number} hour - The hour of the day, 0–24.
 * @returns {number} The height of the tide, in meters.
 */
export function turnTide(hour) {
  tide.value = tideAt(hour)

  return tide.value
}
