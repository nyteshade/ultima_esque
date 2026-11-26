// @ts-check

// The sea at one moment: where its surface stands, for whatever floats in it or stands on
// its ice. Plain, so that it loads under Node and the rules that ask it can be tested
// there. `native/rules/src/water_surface/sea.rs` is the same in Rust.
import { seaSurfaceAt } from './water-surface.js'

/**
 * @typedef {object} Sea
 * @property {number} seconds - How long the water has been moving, in seconds.
 * @property {number} tide - How far the tide stands above mean sea level, in meters.
 * @property {(x: number, z: number) => number} riseAt - How far the drawn surface stands
 *   above mean sea level at a point given in meters east and south, at this moment, in
 *   meters: the tide with the swell on it, less where the sea is frozen.
 */

/**
 * Creates the sea of a world as the frame loop keeps it: set `seconds` and `tide` once a
 * frame, before anything asks where the surface is, and the avatar, the camera, the
 * floes, the rings and the picture then all take the same moment.
 *
 * @param {{ widthTiles: number, heightTiles: number, tileSizeMeters: number }} manifest -
 *   The world manifest, for the size of the map.
 * @returns {Sea} The sea, at the start: no time gone and the tide at mean level.
 */
export function createSea(manifest) {
  const widthOfMap = manifest.widthTiles * manifest.tileSizeMeters
  const depthOfMap = manifest.heightTiles * manifest.tileSizeMeters
  /** @type {Sea} */
  const sea = {
    seconds: 0,
    tide: 0,
    riseAt: (x, z) => seaSurfaceAt(x, z, sea.seconds, sea.tide, widthOfMap, depthOfMap),
  }

  return sea
}
