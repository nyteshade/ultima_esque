// @ts-check

import { access } from 'node:fs/promises'
import path from 'node:path'
import { loadWorld } from '../../../shared/world-loader.mjs'
import { diskReader } from '../../precompute/writer.mjs'
import { encodeValue } from '../encode.mjs'
import { ROOT, WORLD_DIR } from '../paths.mjs'
import { runWalks } from '../walk-script.mjs'

/** Length of a frame at the 120 frames a second the native program is built for. */
const FRAME = 1 / 120

/** Length of a frame on a display that shows 60 a second. */
const SLOW_FRAME = 1 / 60

/** Meridian's width and height, in tiles: walks over a seam end past these. */
const MAP_TILES = 512

/**
 * Scripted walks over the real Meridian world: the phase 2 done condition, "the same
 * walk in both versions ends at the same tile". Each is driven through the real avatar
 * in `renderer/avatar.js` with the real collision under it, at fixed frame lengths, and
 * `native/rules/tests/js_parity/meridian_walks.rs` replays the same keys.
 *
 * The places were found by looking at the built world: the island of Jorcote Keep (the
 * first landmark, where the browser version starts), hills at 165,101 that steepen past
 * what can be climbed, the mountains at 232,107, and open country over both seams.
 *
 * @type {import('../walk-script.mjs').WalkScript[]}
 */
const WALKS = [
  {
    name: "east over the level ground of the keep's island",
    start: [171.2, 176.8],
    exact: true,
    legs: [
      { steps: 60, dt: FRAME },
      { steps: 480, dt: FRAME, intent: [1, 0] },
      { steps: 200, dt: FRAME, intent: [1, 0], running: true },
      { steps: 60, dt: FRAME },
    ],
    proves: (end, seen) => end.x > 175 && !seen.has('swimming') && end.speed === 0,
  },
  {
    name: "north off the island's shore into the sea, a dive, and back up the beach",
    start: [173.0, 176.6],
    exact: true,
    legs: [
      { steps: 360, dt: FRAME, intent: [0, 1], running: true },
      { steps: 240, dt: FRAME, intent: [0, 1], depth: 1 },
      { steps: 240, dt: FRAME, depth: -1 },
      { steps: 480, dt: FRAME, intent: [0, -1], running: true },
    ],
    proves: (end, seen) =>
      seen.has('swimming') && seen.has('submerged') && !end.swimming && end.y > 175.5 && end.y < 184,
  },
  {
    name: 'east up the hills until the slope is too steep to climb',
    start: [161.5, 101.5],
    exact: true,
    legs: [
      { steps: 900, dt: FRAME, intent: [1, 0], running: true },
      { steps: 300, dt: FRAME, intent: [1, 1], running: true },
      { steps: 300, dt: FRAME, intent: [1, -1] },
    ],
    proves: (end, seen) => seen.has('too steep') && end.x > 163 && end.x < 167,
  },
  {
    name: 'east into the mountains, which are shut',
    start: [228, 107.5],
    exact: true,
    legs: [
      { steps: 900, dt: FRAME, intent: [1, 0], running: true },
      { steps: 300, dt: FRAME, intent: [1, 0] },
    ],
    proves: (end) => end.x > 230 && end.x < 232.5,
  },
  {
    name: 'east off the edge of the map and on over the seam',
    start: [509.5, 21],
    exact: true,
    legs: [
      { steps: 600, dt: FRAME, intent: [1, 0], running: true },
      { steps: 200, dt: SLOW_FRAME, intent: [1, 0], running: true },
    ],
    proves: (end) => end.x > MAP_TILES + 2,
  },
  {
    name: 'south off the edge of the map and on over the seam',
    start: [70.2, 509.2],
    exact: true,
    legs: [
      { steps: 700, dt: FRAME, intent: [0, -1], running: true },
      { steps: 200, dt: FRAME, intent: [-1, -1] },
    ],
    proves: (end) => end.y > MAP_TILES + 2,
  },
  {
    name: 'a flight from the island, boosted over the east seam, and a landing',
    start: [175.5, 179],
    exact: true,
    legs: [
      { steps: 240, dt: FRAME, intent: [0, 1], command: 'takeOff' },
      { steps: 420, dt: FRAME, intent: [1, 0], running: true },
      { steps: 120, dt: FRAME, command: 'land' },
      { steps: 600, dt: FRAME, intent: [0, -1] },
      { steps: 360, dt: FRAME, command: 'land' },
    ],
    proves: (end, seen) => seen.has('flying') && end.x > MAP_TILES,
  },
  {
    name: "round the keep's island with the camera turning",
    start: [173.5, 179.5],
    exact: false,
    legs: [
      { steps: 240, dt: FRAME, intent: [0, 1], yaw: 0.6 },
      { steps: 240, dt: FRAME, intent: [0, 1], running: true, yaw: 1.9 },
      { steps: 240, dt: FRAME, intent: [1, 1], running: true, yaw: -2.4 },
      { steps: 240, dt: FRAME, intent: [-1, 0], yaw: 3.7 },
      { steps: 480, dt: FRAME, intent: [0, 1], running: true, yaw: -0.9 },
      { steps: 240, dt: FRAME, intent: [0, -1], running: true, yaw: 0.6, depth: 1 },
    ],
    proves: (end) => Math.hypot(end.x - 173.5, end.y - 179.5) > 1,
  },
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/avatar.js',
  tracked: false,
  async build() {
    const dir = path.join(ROOT, WORLD_DIR)

    await access(path.join(dir, 'manifest.json')).catch(() => {
      throw new Error(`${WORLD_DIR} is missing. Run "npm run build:world" first.`)
    })

    const world = await loadWorld(diskReader(dir))

    return {
      worldDir: encodeValue(WORLD_DIR),
      worldFiles: encodeValue(Object.fromEntries(
        Object.entries(world.manifest.files).map(([name, file]) =>
          [name, /** @type {{ sha256: string }} */ (file).sha256]),
      )),
      ...runWalks(world, WALKS),
    }
  },
}
