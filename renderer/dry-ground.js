// @ts-check

// The plain rule of what ground stays dry: ground the sea never reaches, whatever the
// tide and the swell. One rule for everything that must not stand in the water: the
// herds, the rabbits, a lighthouse keeper and a miller. Imported by relative paths, so
// this file loads under Node. `native/rules/src/dry_ground.rs` is the same rule in Rust.
import { TIDE_REACH } from './tide-height.js'
import { SWELL_MOST } from './water-surface.js'

/**
 * The highest the sea's surface is ever drawn above mean sea level, in meters: the tide
 * at its height (`TIDE_REACH`) with every wave of the swell at its crest at once
 * (`SWELL_MOST`). `seaSurfaceAt` never answers more.
 */
export const HIGHEST_SEA = TIDE_REACH + SWELL_MOST

/**
 * Says whether ground is dry: higher than the sea's surface is ever drawn.
 *
 * @param {number} height - Height of the ground, in tiles.
 * @param {number} seaLevel - Height of mean sea level, in tiles: the manifest's.
 * @param {number} tileSizeMeters - Side of a tile, in meters.
 * @returns {boolean} True where the sea never reaches. False for a height that is not a
 *   number.
 */
export function isDryGround(height, seaLevel, tileSizeMeters) {
  return (height - seaLevel) * tileSizeMeters > HIGHEST_SEA
}
