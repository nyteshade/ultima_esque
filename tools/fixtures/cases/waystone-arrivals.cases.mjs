// @ts-check

import { access } from 'node:fs/promises'
import path from 'node:path'
import { createCollision } from '../../../renderer/collision.js'
import { arrivalGround, arrivalSpot } from '../../../renderer/gate-crossing.js'
import { LUNAR_DAYS } from '../../../renderer/moon.js'
import { createSea } from '../../../renderer/sea.js'
import { gateDestination, gateRings } from '../../../renderer/waystone-gates.js'
import { loadWorld } from '../../../shared/world-loader.mjs'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { diskReader } from '../../precompute/writer.mjs'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { cross } from '../inputs.mjs'
import { ROOT, WORLD_DIR } from '../paths.mjs'
import { table } from '../table.mjs'

/** How many ways a traveller is brought to each stone, evenly round it. */
const SIDES = 24

/**
 * The gates of the real Meridian world: its waystones in their rings, where each leads on
 * each night of the month, and where a traveller is set down beside every one of them
 * arriving from every side, with the real collision deciding where they can stand.
 *
 * @type {import('../fixture-source.mjs').FixtureSource}
 */
export default {
  module: 'renderer/gate-crossing.js',
  tracked: false,
  async build() {
    const dir = path.join(ROOT, WORLD_DIR)

    await access(path.join(dir, 'manifest.json')).catch(() => {
      throw new Error(`${WORLD_DIR} is missing. Run "npm run build:world" first.`)
    })

    const world = await loadWorld(diskReader(dir))
    const sampler = createWorldSampler(world)
    const { manifest } = world
    const collision = createCollision(world, sampler, createSea(manifest))
    const rings = gateRings(manifest.landmarks, LUNAR_DAYS)
    const stones = rings.stones.map((_, stone) => stone)
    const standable = (/** @type {number} */ x, /** @type {number} */ y) =>
      arrivalGround(manifest, sampler, x, y) && !collision.blocked(x, y)

    return {
      worldDir: encodeValue(WORLD_DIR),
      worldFiles: encodeValue(Object.fromEntries(
        Object.entries(manifest.files).map(([name, file]) =>
          [name, /** @type {{ sha256: string }} */ (file).sha256]),
      )),
      month: LUNAR_DAYS,
      groups: {
        stones: table(() => rings.stones.map((stone) => stone.name), [[]]),
        gateDestination: table(
          (stone, night) => gateDestination(rings, stone, night),
          cross(stones, Array.from({ length: LUNAR_DAYS }, (_, night) => night)),
        ),
        arrivalSpot: covering('arrivalSpot', table(
          (stone, side) =>
            arrivalSpot(manifest, rings.stones[stone], side / SIDES * Math.PI * 2, standable),
          cross(stones, Array.from({ length: SIDES }, (_, side) => side)),
        ), {
          'a traveller can be set down': [rings.stones.length * SIDES, (spot) => spot !== null],
        }),
      },
    }
  },
}
