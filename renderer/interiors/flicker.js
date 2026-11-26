// @ts-check

/** The share of its steady brightness a flame keeps on average. */
const STEADY = 0.88

/** How much of its brightness goes with the quick waver, and how much with the slow. */
const QUICK = 0.09
const SLOW = 0.05

/**
 * @param {number} seconds - The time, in seconds.
 * @param {number} index - Which of the place's flames it is, from 0.
 * @returns {number} The share of its steady brightness a flame gives at a moment: each
 *   wavers a little out of step with the others.
 */
export function flickerLevel(seconds, index) {
  const fast = Math.sin(seconds * 13.7 + index * 2.1) * Math.sin(seconds * 7.3 + index)
  const slow = Math.sin(seconds * 2.3 + index * 1.7)

  return STEADY + QUICK * fast + SLOW * slow
}

/**
 * Makes a set of flame lights waver, each a little out of step with the others.
 *
 * @param {import('three').PointLight[]} lights - Lights to animate. Their current
 *   intensity is taken as their steady brightness.
 * @returns {(seconds: number, level?: number) => void} Call each frame with the time and,
 *   if the fires are burning low, how much of their light is left, 0–1.
 */
export function createFlicker(lights) {
  const steady = lights.map((light) => light.intensity)

  return (seconds, level = 1) => {
    lights.forEach((light, index) => {
      light.intensity = steady[index] * flickerLevel(seconds, index) * level
    })
  }
}
