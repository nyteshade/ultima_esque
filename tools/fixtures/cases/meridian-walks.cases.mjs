// @ts-check

import { access } from 'node:fs/promises'
import path from 'node:path'
import { loadWorld } from '../../../shared/world-loader.mjs'
import { diskReader } from '../../precompute/writer.mjs'
import { encodeValue } from '../encode.mjs'
import { ROOT, WORLD_DIR } from '../paths.mjs'
import { runWalks } from '../walk-script.mjs'
import { blockedEast, levelFor, placeWalks, steepEastWithin } from '../walk-starts.mjs'

/** Length of a frame at the 120 frames a second the native program is built for. */
const FRAME = 1 / 120

/** The least height above the sea of ground a walk to the mountains crosses, in meters. */
const DRY = 0.3

/** Length of a frame on a display that shows 60 a second. */
const SLOW_FRAME = 1 / 60

/**
 * How far from the map's edge the walks over a seam begin, in tiles, as they did on the
 * first Meridian, and how far past it they must end.
 */
const BEFORE_SEAM = 2.5
const PAST_SEAM = 2

/**
 * How far west of the east seam the flight takes off, in tiles: as far as it did on the
 * first Meridian (from 175.5 on a map of 512), which a boosted flight crosses, and how
 * much farther west or east it may begin.
 */
const FLIGHT_FROM_SEAM = 336.5
const FLIGHT_SPREAD = 12

/** How far east the walks to the hills and the mountains look for them, in tiles. */
const HILLS_WITHIN = 5
const MOUNTAINS_WITHIN = 4.5
const MOUNTAINS_FROM = 2

/** How near the sea the shore walks begin, in tiles. */
const SEA_WITHIN = 3

/** Open country a walk on the level runs over, in tiles. */
const LEVEL_FOR = 8

/**
 * Scripted walks over the real Meridian world: the phase 2 done condition, "the same
 * walk in both versions ends at the same tile". Each is driven through the real avatar
 * in `renderer/avatar.js` with the real collision under it, at fixed frame lengths, and
 * `native/rules/tests/js_parity/meridian_walks.rs` replays the same keys.
 *
 * Each walk finds where it begins by a rule about the ground (`walk-starts.mjs`), so a
 * new survey of the world keeps every walk on the ground it is for, and stops the
 * fixture if one no longer does what it says.
 *
 * @type {import('../walk-starts.mjs').FoundWalk[]}
 */
const WALKS = [
  {
    name: 'east over level open ground',
    exact: true,
    legs: [
      { steps: 60, dt: FRAME },
      { steps: 480, dt: FRAME, intent: [1, 0] },
      { steps: 200, dt: FRAME, intent: [1, 0], running: true },
      { steps: 60, dt: FRAME },
    ],
    starts: (look) => look.places(levelFor(look, LEVEL_FOR)),
    proves: (end, seen, [x]) => end.x > x + 3.8 && !seen.has('swimming') && end.speed === 0,
  },
  {
    name: 'off a shore into the sea, a dive, and back up the beach',
    exact: true,
    legs: [
      { steps: 360, dt: FRAME, intent: [0, 1], running: true },
      { steps: 240, dt: FRAME, intent: [0, 1], depth: 1 },
      { steps: 240, dt: FRAME, depth: -1 },
      { steps: 480, dt: FRAME, intent: [0, -1], running: true },
    ],
    starts: (look) => look.places((x, y) => look.open(x, y)
      && [1, 2, SEA_WITHIN].some((t) => look.meters(x, y - t) < -1)),
    proves: (end, seen, [, y]) => seen.has('swimming') && seen.has('submerged')
      && !end.swimming && Math.abs(end.y - y) < 8,
  },
  {
    name: 'east up the hills until the slope is too steep to climb',
    exact: true,
    legs: [
      { steps: 900, dt: FRAME, intent: [1, 0], running: true },
      { steps: 300, dt: FRAME, intent: [1, 1], running: true },
      { steps: 300, dt: FRAME, intent: [1, -1] },
    ],
    starts: (look) => look.places(steepEastWithin(look, HILLS_WITHIN)),
    proves: (end, seen, [x]) => seen.has('too steep') && end.x > x + 1 && end.x < x + HILLS_WITHIN + 1,
  },
  {
    name: 'east into the mountains, which are shut',
    exact: true,
    legs: [
      { steps: 900, dt: FRAME, intent: [1, 0], running: true },
      { steps: 300, dt: FRAME, intent: [1, 0] },
    ],
    starts: (look) => look.places((x, y) => {
      const edge = blockedEast(look, x, y, MOUNTAINS_WITHIN)

      return look.open(x, y) && edge >= MOUNTAINS_FROM && edge <= MOUNTAINS_WITHIN
        && look.along(x, y, 1, 0, edge - 0.5, (px, py) => look.meters(px, py) > DRY)
    }),
    proves: (end, seen, [x, y], look) => {
      const edge = x + blockedEast(look, x, y, MOUNTAINS_WITHIN)

      return end.x > x + 1 && end.x < edge + 0.5
    },
  },
  {
    name: 'east off the edge of the map and on over the seam',
    exact: true,
    legs: [
      { steps: 600, dt: FRAME, intent: [1, 0], running: true },
      { steps: 200, dt: SLOW_FRAME, intent: [1, 0], running: true },
    ],
    starts: (look) => look.places((x, y) =>
      look.along(look.width - BEFORE_SEAM, y, 1, 0, LEVEL_FOR, look.walkable))
      .map(([, y]) => [look.width - BEFORE_SEAM, y]),
    proves: (end, seen, start, look) => end.x > look.width + PAST_SEAM,
  },
  {
    name: 'south off the edge of the map and on over the seam',
    exact: true,
    legs: [
      { steps: 700, dt: FRAME, intent: [0, -1], running: true },
      { steps: 200, dt: FRAME, intent: [-1, -1] },
    ],
    starts: (look) => look.places((x) =>
      look.along(x, look.height - BEFORE_SEAM, 0, 1, LEVEL_FOR, look.walkable))
      .map(([x]) => [x, look.height - BEFORE_SEAM]),
    proves: (end, seen, start, look) => end.y > look.height + PAST_SEAM,
  },
  {
    name: 'a flight boosted over the east seam, and a landing',
    exact: true,
    legs: [
      { steps: 240, dt: FRAME, intent: [0, 1], command: 'takeOff' },
      { steps: 420, dt: FRAME, intent: [1, 0], running: true },
      { steps: 120, dt: FRAME, command: 'land' },
      { steps: 600, dt: FRAME, intent: [0, -1] },
      { steps: 360, dt: FRAME, command: 'land' },
    ],
    starts: (look) => look.places((x, y) => look.open(x, y)
      && Math.abs(x - (look.width - FLIGHT_FROM_SEAM)) <= FLIGHT_SPREAD),
    proves: (end, seen, start, look) => seen.has('flying') && end.x > look.width,
  },
  {
    name: 'along a shore with the camera turning',
    exact: false,
    legs: [
      { steps: 240, dt: FRAME, intent: [0, 1], yaw: 0.6 },
      { steps: 240, dt: FRAME, intent: [0, 1], running: true, yaw: 1.9 },
      { steps: 240, dt: FRAME, intent: [1, 1], running: true, yaw: -2.4 },
      { steps: 240, dt: FRAME, intent: [-1, 0], yaw: 3.7 },
      { steps: 480, dt: FRAME, intent: [0, 1], running: true, yaw: -0.9 },
      { steps: 240, dt: FRAME, intent: [0, -1], running: true, yaw: 0.6, depth: 1 },
    ],
    starts: (look) => look.places((x, y) => look.open(x, y)
      && [SEA_WITHIN, SEA_WITHIN + 2].some((t) => look.meters(x + t, y) < -1)),
    proves: (end, seen, [x, y]) => Math.hypot(end.x - x, end.y - y) > 1,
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
      ...runWalks(world, placeWalks(world, WALKS)),
    }
  },
}
