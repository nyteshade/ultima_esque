// @ts-check

// How a settlement's small model is stretched over its true ground. The browser's town,
// village, keep and citadel were modelled to stand on one tile; the world now gives each
// the ground its true-scale layout covers (`widthTiles`, `depthTiles`, `riseTiles` in the
// manifest, from `metadata/site-footprints.json`), levelled and walled in the walk grid.
// Until the browser draws true-scale settlements, its model is stretched to that ground:
// its wall falls on the wall the walk grid holds and its gate on the gate the road leads
// to, so it is a stand-in of the right size in the right place, not a toy on a parade
// ground. No imports, so this file loads under Node and the rule can be tested there.

/**
 * @typedef {object} Fit
 * @property {number} across - How much the model is stretched across its front.
 * @property {number} up - How much it is stretched upward.
 * @property {number} deep - How much it is stretched from front to back.
 */

/** A model that is not stretched. */
export const AS_BUILT = Object.freeze({ across: 1, up: 1, deep: 1 })

/**
 * Works out how far a landmark's model must be stretched to cover its ground.
 *
 * Only a walled settlement is stretched: a lone landmark's model is already its true
 * size. The model is stretched about its own middle, where it stands.
 *
 * @param {{ min: { x: number, y: number, z: number },
 *   max: { x: number, y: number, z: number } }} box - The model's own extent, in meters.
 * @param {{ widthTiles?: number, depthTiles?: number, riseTiles?: number, gate?: object }}
 *   landmark - The landmark, from the manifest.
 * @param {number} tileSizeMeters - Side of a tile, in meters.
 * @returns {Fit} The stretch along each of the model's own axes.
 */
export function fitToGround(box, landmark, tileSizeMeters) {
  const { widthTiles, depthTiles, riseTiles, gate } = landmark
  const halfAcross = Math.max(-box.min.x, box.max.x)
  const halfDeep = Math.max(-box.min.z, box.max.z)

  if (!gate || !(Number(widthTiles) > 0) || !(Number(depthTiles) > 0)
    || !(Number(riseTiles) > 0) || !(halfAcross > 0) || !(halfDeep > 0) || !(box.max.y > 0)) {
    return AS_BUILT
  }

  return {
    across: Number(widthTiles) * tileSizeMeters / (2 * halfAcross),
    up: Number(riseTiles) * tileSizeMeters / box.max.y,
    deep: Number(depthTiles) * tileSizeMeters / (2 * halfDeep),
  }
}

/**
 * Moves a point that was placed for the unstretched model to where it is on the
 * stretched one: the top of a chimney, where its smoke rises.
 *
 * @param {{ x: number, y: number, z: number }} place - Where the model stands, in meters.
 * @param {{ x: number, y: number, z: number }} point - The point on the unstretched model.
 * @param {number} turn - How far the model is turned about the vertical, in radians.
 * @param {Fit} fit - The stretch, from `fitToGround`.
 * @returns {{ x: number, y: number, z: number }} The point on the stretched model.
 */
export function stretchedAbout(place, point, turn, fit) {
  const cos = Math.cos(turn)
  const sin = Math.sin(turn)
  const east = point.x - place.x
  const south = point.z - place.z
  // Into the model's own frame, stretched there, and back out.
  const across = (east * cos - south * sin) * fit.across
  const deep = (east * sin + south * cos) * fit.deep

  return {
    x: place.x + across * cos + deep * sin,
    y: place.y + (point.y - place.y) * fit.up,
    z: place.z - across * sin + deep * cos,
  }
}
