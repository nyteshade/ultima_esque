// @ts-check

import { float, floor, fract, select, sin, smoothstep, uniform, vec2 } from 'three/tsl'
import { ICE_FROM, ICE_FULL } from './sea-ice.js'
import { tide } from './tide.js'
import { SWELL_HEIGHT, swellWaves, waterGrid } from './water-surface.js'

/** A whole turn, in radians. */
const TURN = Math.PI * 2

/**
 * How far each of the swell's three waves has run, in radians. The water's surface, the
 * foam at its edge and the rings on it all read these, so they agree on where the surface
 * is. Set them every frame with `turnSwell`.
 */
export const swellPhases = swellWaves(1, 1).map(() => uniform(0))

/**
 * Sets the swell for a moment. Give it the same time the `Sea` of `sea.js` is given, so
 * that what is drawn and what is asked of the rules are the same sea.
 *
 * @param {number} seconds - How long the water has been moving, in seconds.
 * @param {number} widthOfMap - How far the map runs west to east, in meters.
 * @param {number} depthOfMap - How far the map runs north to south, in meters.
 */
export function turnSwell(seconds, widthOfMap, depthOfMap) {
  swellWaves(widthOfMap, depthOfMap).forEach((wave, index) => {
    // Kept within a turn, so the phase stays exact however long the page has run.
    swellPhases[index].value = (wave.rate * seconds) % TURN
  })
}

/**
 * How far the sea has frozen over at a place, on the GPU: `iceCover` of `sea-ice.js`.
 *
 * @param {any} south - The place, in meters south: a float node.
 * @param {number} depthOfMap - How far the map runs north to south, in meters.
 * @returns {any} A float node: 0 for no ice, 1 where the pack is solid.
 */
export function iceCoverNode(south, depthOfMap) {
  return smoothstep(ICE_FROM, ICE_FULL, fract(south.div(depthOfMap)).sub(0.5).abs().mul(2))
}

/**
 * How far the sea's surface stands above mean sea level at a place, on the GPU:
 * `seaRiseAt` of `water-surface.js`, by the tide and the swell as they were last turned.
 *
 * @param {any} place - The place, in meters east and south: a vec2 node.
 * @param {number} widthOfMap - How far the map runs west to east, in meters.
 * @param {number} depthOfMap - How far the map runs north to south, in meters.
 * @returns {any} A float node: the rise, in meters.
 */
export function seaRiseNode(place, widthOfMap, depthOfMap) {
  const swell = swellWaves(widthOfMap, depthOfMap)
    .map(({ east, south, weight }, index) =>
      sin(place.x.mul(east).add(place.y.mul(south)).add(swellPhases[index])).mul(weight))
    .reduce((sum, wave) => sum.add(wave))

  // The tide lifts the whole surface and the swell rides on it. Ice lies still.
  return swell.mul(SWELL_HEIGHT).add(tide).mul(iceCoverNode(place.y, depthOfMap).oneMinus())
}

/**
 * How far the sea's surface stands above mean sea level at a place as it is drawn, on the
 * GPU: `seaSurfaceAt` of `water-surface.js`. Between the corners of the surface's grid
 * this is where the mesh is, which `seaRiseNode` is not.
 *
 * @param {any} place - The place, in meters east and south: a vec2 node.
 * @param {number} widthOfMap - How far the map runs west to east, in meters.
 * @param {number} depthOfMap - How far the map runs north to south, in meters.
 * @returns {any} A float node: the rise, in meters.
 */
export function seaSurfaceNode(place, widthOfMap, depthOfMap) {
  const grid = waterGrid(widthOfMap, depthOfMap)
  const cell = vec2(grid.across, grid.along)
  const cells = place.div(cell)
  const corner = floor(cells)
  // How far into its cell the place is, 0-1 east and south.
  const within = cells.sub(corner)
  const rise = (/** @type {number} */ i, /** @type {number} */ j) =>
    seaRiseNode(corner.add(vec2(i, j)).mul(cell), widthOfMap, depthOfMap)
  const northWest = rise(0, 0)
  const northEast = rise(1, 0)
  const southWest = rise(0, 1)
  const southEast = rise(1, 1)

  // The north-west triangle of the cell, then the south-east one.
  return select(
    within.x.add(within.y).lessThanEqual(1),
    northWest.add(northEast.sub(northWest).mul(within.x))
      .add(southWest.sub(northWest).mul(within.y)),
    southEast.add(southWest.sub(southEast).mul(float(1).sub(within.x)))
      .add(northEast.sub(southEast).mul(float(1).sub(within.y))),
  )
}
