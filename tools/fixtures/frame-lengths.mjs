// @ts-check

/**
 * Frame lengths no clock should give, in seconds: not a number, without end either way,
 * and a clock that ran backwards. `frameLength` in `renderer/frame-step.js` takes each as
 * a frame of no length, and a scripted run mixes them in so that the port is held to it.
 */
export const NO_LENGTHS = Object.freeze([NaN, Infinity, -Infinity, -1 / 60])
