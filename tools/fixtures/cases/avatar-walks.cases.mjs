// @ts-check

import { runWalks } from '../walk-script.mjs'
import { createWalkWorld } from '../walk-world.mjs'

/** Length of a frame on a display that shows 60 a second. */
const FRAME = 1 / 60

/** Length of a frame at the 120 frames a second the native program is built for. */
const FAST_FRAME = 1 / 120

/** Length of a frame at 30 frames a second: a slow machine, and a step four times as long. */
const SLOW_FRAME = 1 / 30

/**
 * Frame lengths no clock should give, and an hour: not a number, without end either way,
 * backwards, and far longer than the longest step.
 */
const NO_CLOCK = [NaN, Infinity, -Infinity, -FRAME, 3600]

/**
 * Scripted walks over the made-up walking world. Each is driven through `update`,
 * `takeOff` and `land` of the real avatar in `renderer/avatar.js`, with the real collision
 * under it, at fixed frame lengths. A walk's `proves` says what it is there to show, and
 * the run stops if a change to the world or the rules means it no longer shows it.
 *
 * @type {import('../walk-script.mjs').WalkScript[]}
 */
const WALKS = [
  {
    // Each is taken through `frameLength`: the first four as frames of no length, which
    // move nothing and leave the speed what it was, the last as the longest step.
    name: 'east over level ground through frames of lengths no clock should give',
    start: [0.6, 12.3],
    exact: true,
    legs: [
      { steps: 30, dt: FRAME, intent: [1, 0] },
      ...NO_CLOCK.map((dt) => ({ steps: 3, dt, intent: /** @type {[number, number]} */ ([1, 0]) })),
      { steps: 30, dt: FRAME, intent: [1, 0], running: true },
      ...NO_CLOCK.map((dt) => ({ steps: 2, dt })),
      { steps: 5, dt: FRAME },
    ],
    proves: (end) => end.x > 1.2 && end.speed === 0,
  },
  {
    name: 'east over level ground',
    start: [0.6, 12.3],
    exact: true,
    legs: [
      { steps: 15, dt: FAST_FRAME },
      { steps: 180, dt: FAST_FRAME, intent: [1, 0] },
      { steps: 120, dt: FAST_FRAME, intent: [1, 0], running: true },
      { steps: 10, dt: FAST_FRAME },
    ],
    proves: (end, seen) => end.x > 2 && !seen.has('swimming') && end.speed === 0,
  },
  {
    name: 'west down the shore into the sea, a dive and back up',
    start: [7.5, 6.5],
    exact: true,
    // Low water: the swimmer floats 14 cm under mean sea level, less the swell.
    tide: -0.14,
    legs: [
      { steps: 150, dt: FRAME, intent: [-1, 0], running: true },
      { steps: 100, dt: FRAME, intent: [-1, 0], running: true, depth: 1 },
      { steps: 60, dt: FRAME, depth: 1 },
      { steps: 75, dt: FRAME, depth: -1 },
      { steps: 100, dt: FRAME, intent: [-1, 1] },
    ],
    proves: (end, seen) =>
      seen.has('swimming') && seen.has('submerged') && !end.submerged && end.x < 6,
  },
  {
    name: 'south up a mountain, slower as it steepens',
    start: [16.4, 19.6],
    exact: true,
    legs: [
      { steps: 450, dt: FRAME, intent: [0, -1], running: true },
      { steps: 100, dt: FRAME, intent: [1, -1], running: true },
    ],
    proves: (end) => end.altitude > 8 && end.y > 21,
  },
  {
    // A floe's top is 3 cm above the sea and the deck half a meter: getting from one
    // onto the side of the other is a step up, which is not a slope and is not refused.
    name: 'south off the ice up onto the side of a bridge and over its deck',
    start: [7.0, 0.08],
    exact: true,
    legs: [
      { steps: 100, dt: FRAME, intent: [0, -1], running: true },
      { steps: 50, dt: FRAME, intent: [1, -1] },
      { steps: 150, dt: FRAME },
    ],
    proves: (end, seen) => !seen.has('too steep') && end.y > 0.25,
  },
  {
    // The made-up hills are nowhere steeper than 0.6; the crag is the one slope that is.
    name: 'east over open ground to the foot of the crag, which is too steep',
    start: [6.6, 20.0],
    exact: true,
    legs: [
      { steps: 120, dt: FRAME, intent: [1, 0], running: true },
      { steps: 60, dt: FRAME, intent: [1, 0] },
      { steps: 150, dt: FRAME },
    ],
    proves: (end, seen) => seen.has('too steep') && end.notice === '' && end.x < 8,
  },
  {
    name: 'east off the edge of the map and on over the seam',
    start: [22.6, 11.6],
    exact: true,
    legs: [
      { steps: 350, dt: FRAME, intent: [1, 0], running: true },
      { steps: 100, dt: SLOW_FRAME, intent: [1, 0], running: true },
    ],
    proves: (end) => end.x > 24.5,
  },
  {
    name: 'east into a wall of blocked ground, which stops it or turns it along',
    start: [3.0, 13.2],
    exact: true,
    legs: [
      { steps: 200, dt: FRAME, intent: [1, 0], running: true },
      { steps: 150, dt: FRAME, intent: [1, -1], running: true },
      { steps: 100, dt: FRAME, intent: [1, 1] },
    ],
    proves: (end) => end.x > 3.5 && end.x < 4.6,
  },
  {
    name: 'north round a patch of blocked ground',
    start: [1.1, 11.75],
    exact: true,
    legs: [
      { steps: 150, dt: FRAME, intent: [0, 1], running: true },
      { steps: 150, dt: FRAME, intent: [1, 1], running: true },
      { steps: 100, dt: FRAME, intent: [-1, 1] },
    ],
    proves: (end) => end.y < 10.5,
  },
  {
    name: 'a flight over the hills, a landing refused and a landing made',
    start: [2.2, 12.6],
    exact: true,
    legs: [
      { steps: 60, dt: FRAME, intent: [0, 1], command: 'takeOff' },
      { steps: 30, dt: FRAME, command: 'land' },
      { steps: 3, dt: FRAME, intent: [1, 0], running: true },
      { steps: 3, dt: FRAME, intent: [-1, 0], running: true },
      { steps: 60, dt: FRAME, intent: [0, -1] },
      { steps: 120, dt: FRAME, command: 'land' },
      { steps: 30, dt: FRAME, intent: [0, -1], command: 'land' },
    ],
    proves: (end, seen) => seen.has("can't land here") && seen.has('flying') && !end.flying,
  },
  {
    name: 'frames of every length, some of no length at all',
    start: [8.3, 3.7],
    exact: true,
    legs: [
      { steps: 3, dt: 0, intent: [0, 1] },
      { steps: 40, dt: SLOW_FRAME, intent: [1, 1], running: true },
      { steps: 6, dt: 0.25, intent: [-1, -1], running: true },
      { steps: 2, dt: 0 },
      { steps: 30, dt: 0.011, intent: [-1, 0], depth: 1 },
      { steps: 4, dt: 1.5, intent: [0, -1], running: true },
    ],
    proves: (end) => Number.isFinite(end.x) && Number.isFinite(end.altitude)
      && Number.isFinite(end.speed),
  },
  {
    name: 'round a meadow with the camera turning',
    start: [1.4, 12.9],
    exact: false,
    legs: [
      { steps: 75, dt: FAST_FRAME, intent: [0, 1], yaw: 0.6 },
      { steps: 75, dt: FAST_FRAME, intent: [0, 1], running: true, yaw: 1.9 },
      { steps: 75, dt: FAST_FRAME, intent: [1, 1], running: true, yaw: -2.4 },
      { steps: 75, dt: FAST_FRAME, intent: [-1, 0], yaw: 3.7 },
      { steps: 75, dt: FAST_FRAME, intent: [0, -1], running: true, yaw: 0.6 },
    ],
    proves: (end) => Math.hypot(end.x - 1.4, end.y - 12.9) > 0.3,
  },
  {
    name: 'into the sea aslant with the camera turning',
    start: [7.5, 6.5],
    exact: false,
    // High water.
    tide: 0.14,
    legs: [
      { steps: 150, dt: FRAME, intent: [0, 1], running: true, yaw: 1.8 },
      { steps: 100, dt: FRAME, yaw: 0.4, depth: 1 },
      { steps: 100, dt: FRAME, intent: [1, 0], running: true, yaw: 2.9 },
    ],
    proves: (end, seen) => seen.has('swimming') && seen.has('submerged'),
  },
  {
    // Ten seconds afloat with nothing held: the swell's quickest wave turns once in seven,
    // so the swimmer is carried up and down by all of it.
    name: 'afloat off the shore while the swell passes under',
    start: [5.2, 6.5],
    exact: true,
    tide: 0.14,
    legs: [
      { steps: 600, dt: FRAME },
      { steps: 300, dt: FAST_FRAME, intent: [0, 1] },
    ],
    // Set down on the bed, it is under at first and floats up.
    proves: (end, seen) => seen.has('swimming') && end.swimming && !end.submerged,
  },
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/avatar.js',
  tracked: true,
  build() {
    return runWalks(createWalkWorld(), WALKS)
  },
}
