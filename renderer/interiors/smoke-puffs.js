// @ts-check

/** Puffs in the air above each chimney at once. */
export const PUFFS = 22

/** How solid a puff looks with the fires below well made up. */
export const THICK = 0.12

/** How long a puff takes to rise and thin out, in seconds. */
export const LIFE = 7

/** How far apart in time neighboring chimneys send up their puffs, in seconds. */
const CHIMNEY_STAGGER = 1.7

/** The smallest a puff is drawn, in meters across: never nothing, which cannot be drawn. */
const SMALLEST = 0.001

/**
 * @param {number} fires - How well the fires below are burning, 0–1.
 * @returns {number} How solid the smoke looks, 0–1: banked for the night, fires give
 *   only a wisp.
 */
export function smokeOpacity(fires) {
  return THICK * fires
}

/**
 * Says where one puff of a chimney's smoke is at a moment and how big it has grown.
 *
 * Puffs leave each chimney in turn, rise, lean over as far as the wind is blowing, swell
 * and thin away. In still air smoke stands nearly straight up; in a gale it is laid over
 * flat and torn away.
 *
 * @param {{ x: number, y: number, z: number }} chimney - The top of the chimney.
 * @param {number} c - Which of the place's chimneys it is, from 0.
 * @param {number} puff - Which of the chimney's puffs, from 0 to `PUFFS - 1`.
 * @param {number} seconds - The time, in seconds.
 * @param {number} wind - How hard the wind is blowing, 0–1: the same wind that moves
 *   the leaves.
 * @param {{ x: number, z: number }} downwind - The way the wind blows, as a unit vector
 *   on the ground.
 * @returns {{ x: number, y: number, z: number, size: number }} The puff's middle and how
 *   far across it is, in meters.
 */
export function puffAt(chimney, c, puff, seconds, wind, downwind) {
  const drift = 2 + 15 * wind
  const rise = 7.5 - 4 * wind
  const age = ((seconds + c * CHIMNEY_STAGGER) / LIFE + puff / PUFFS) % 1
  const size = (0.35 + age * 1.9) * Math.sin(Math.min(1, age * 6) * Math.PI / 2)
    * (1 - Math.max(0, age - 0.7) / 0.3)

  return {
    x: chimney.x + age * age * drift * downwind.x
      + Math.sin(seconds * 0.7 + puff + c) * 0.25 * age,
    y: chimney.y + age * rise,
    z: chimney.z + age * age * drift * downwind.z,
    size: Math.max(SMALLEST, size),
  }
}
