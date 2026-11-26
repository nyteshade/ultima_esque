// @ts-check

import { createHash } from 'node:crypto'
import { access } from 'node:fs/promises'
import path from 'node:path'
import { loadWorld } from '../../../shared/world-loader.mjs'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { diskReader } from '../../precompute/writer.mjs'
import { ROOT, WORLD_DIR } from '../paths.mjs'

/**
 * Bytes per sample in a row's digest: the height as a little-endian float64 (8), the
 * blocked value as a little-endian float64 (8), the speed class as one byte and the
 * terrain index as one byte.
 */
const SAMPLE_BYTES = 8 + 8 + 1 + 1

/** Byte offsets of the four answers inside one sample. */
const HEIGHT_OFFSET = 0
const BLOCKED_OFFSET = 8
const SPEED_OFFSET = 16
const TERRAIN_OFFSET = 17

/**
 * A sample's place in a pass's lists is `(column + row * ROW_STRIDE) % list.length`.
 * Three is coprime to the lengths of every list below (8 and 9), so each row starts at
 * a different entry and neighbours in both directions get different entries.
 */
const ROW_STRIDE = 3

/** A hair inside the far edge of a cell: 1 less 2 to the power -20. */
const NEARLY_ONE = 1 - 2 ** -20

/** A hair inside the near edge of a cell: 2 to the power -20. */
const NEARLY_ZERO = 2 ** -20

/**
 * Where inside its cell a sample sits, as fractions of one vertex step. Between them the
 * eight pairs put a point at the centre (0.5, where `Math.round` meets a tie on both
 * axes), on one axis's tie only, a hair inside each corner, and at thirds and tenths
 * that binary cannot hold exactly.
 */
const INTERIOR_FRACTIONS = [
  [0.5, 0.5], [NEARLY_ZERO, NEARLY_ONE], [NEARLY_ONE, NEARLY_ZERO], [0.25, 0.75],
  [1 / 3, 0.1], [0.9, 2 / 3], [0.5, 0.2], [0.7, 0.5],
]

/**
 * How many whole maps a sample is moved by, as `[across, down]`. Nine entries that leave
 * the map through every side and corner, up to three maps away.
 */
const BEYOND_SHIFTS = [
  [-1, 0], [1, 0], [0, -1], [0, 1], [-1, -1], [1, 1], [-3, 2], [2, -3], [1, -1],
]

/**
 * The three sweeps. Each visits every vertex cell of the map once, row by row.
 *
 * - `vertices`: exactly on each vertex, inside the map.
 * - `interiors`: one point strictly inside each cell, inside the map. The cells in the
 *   last column and row blend across the wrap seam.
 * - `beyond`: one point inside each cell (a different one from `interiors`), moved whole
 *   maps away, so every coordinate is negative or past the far edge.
 */
const PASSES = [
  { name: 'vertices', fractions: [[0, 0]], fractionPhase: 0, shifts: [[0, 0]] },
  { name: 'interiors', fractions: INTERIOR_FRACTIONS, fractionPhase: 0, shifts: [[0, 0]] },
  { name: 'beyond', fractions: INTERIOR_FRACTIONS, fractionPhase: 5, shifts: BEYOND_SHIFTS },
]

/**
 * Samples the real Meridian world with the JavaScript sampler at three points per vertex
 * cell and keeps a SHA-256 digest of each row's answers. `native/world/tests/
 * sampler_whole_map.rs` repeats the sweep with the Rust sampler and must arrive at the
 * same digests, which it only can if every answer has the same bits.
 *
 * The sample positions are not stored. Both sides derive them from the lists in this
 * file, which travel in the fixture: for column `ix` and row `iy`,
 *
 *     pick = ix + iy * rowStride
 *     [fx, fy] = fractions[(pick + fractionPhase) % fractions.length]
 *     [sx, sy] = shifts[pick % shifts.length]
 *     tx = (ix + fx) / verticesPerTile + sx * widthTiles
 *     ty = (iy + fy) / verticesPerTile + sy * heightTiles
 *
 * @type {import('../fixture-source.mjs').FixtureSource}
 */
export default {
  module: 'shared/world-sampler.mjs',
  tracked: false,
  async build() {
    const dir = path.join(ROOT, WORLD_DIR)

    await access(path.join(dir, 'manifest.json')).catch(() => {
      throw new Error(`${WORLD_DIR} is missing. Run "npm run build:world" first.`)
    })

    const world = await loadWorld(diskReader(dir))
    const sampler = createWorldSampler(world)
    const { vertexWidth, vertexHeight, verticesPerTile, widthTiles, heightTiles } = world.manifest
    const row = new DataView(new ArrayBuffer(vertexWidth * SAMPLE_BYTES))
    const passes = PASSES.map((pass) => {
      const rows = []

      for (let iy = 0; iy < vertexHeight; iy++) {
        for (let ix = 0; ix < vertexWidth; ix++) {
          const pick = ix + iy * ROW_STRIDE
          const [fx, fy] = pass.fractions[(pick + pass.fractionPhase) % pass.fractions.length]
          const [sx, sy] = pass.shifts[pick % pass.shifts.length]
          const tx = (ix + fx) / verticesPerTile + sx * widthTiles
          const ty = (iy + fy) / verticesPerTile + sy * heightTiles
          const at = ix * SAMPLE_BYTES

          row.setFloat64(at + HEIGHT_OFFSET, sampler.heightAt(tx, ty), true)
          row.setFloat64(at + BLOCKED_OFFSET, sampler.blockedAt(tx, ty), true)
          row.setUint8(at + SPEED_OFFSET, sampler.speedClassAt(tx, ty))
          row.setUint8(at + TERRAIN_OFFSET, sampler.terrainAt(tx, ty))
        }

        rows.push(createHash('sha256').update(row).digest('hex'))
      }

      return { ...pass, samples: vertexWidth * vertexHeight, rowDigests: rows }
    })

    return {
      worldDir: WORLD_DIR,
      worldFiles: Object.fromEntries(
        Object.entries(world.manifest.files).map(([name, file]) => [name, file.sha256]),
      ),
      vertexWidth,
      vertexHeight,
      verticesPerTile,
      widthTiles,
      heightTiles,
      rowStride: ROW_STRIDE,
      sampleBytes: SAMPLE_BYTES,
      sampleLayout: 'height float64 LE, blocked float64 LE, speed class uint8, terrain uint8',
      passes,
    }
  },
}
