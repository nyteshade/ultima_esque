// @ts-check

/**
 * Says how far a landmark's ground reaches from its middle along the map's two axes.
 *
 * A landmark's `widthTiles` runs across its front and its `depthTiles` from front to
 * back, so a place whose front looks east or west lies with its depth along the map's x.
 * A landmark that names no size covers no ground to speak of, and one that names no
 * facing looks south, as every model is built.
 * `Landmark::half_extent_on_map` in `native/world/src/manifest/landmark.rs` is the same.
 *
 * @param {{ widthTiles?: number, depthTiles?: number, facing?: string }} landmark - A
 *   landmark from the manifest.
 * @returns {{ halfX: number, halfY: number }} Half its ground along x and along y, in
 *   tiles. A place turned an eighth of a turn is taken as it lies unturned.
 */
export function groundHalves(landmark) {
  const { widthTiles = 0, depthTiles = 0, facing = 'south' } = landmark

  return facing === 'east' || facing === 'west'
    ? { halfX: depthTiles / 2, halfY: widthTiles / 2 }
    : { halfX: widthTiles / 2, halfY: depthTiles / 2 }
}
