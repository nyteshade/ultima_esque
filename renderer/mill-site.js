// @ts-check

// Imported by a relative path, so this file loads under Node as well.
import { groundHalves } from '../shared/landmark-ground.mjs'

/**
 * How far to one side of its village's footprint a mill may stand, and how far behind
 * it, in tiles: a tile and a half aside at most, and 13.5 m off the back wall, which
 * clears the sails (8 m) with a cart's way between.
 */
const SIDE_REACH = 1.5
const BEHIND = 1.35

/**
 * Works out where a village's windmill stands: a little way behind the village, on the
 * side away from its gate and so from its road, if the ground there is dry and open. A
 * village that covers no ground to speak of and faces south has it a little way north.
 *
 * Both the picture of the mill and the collision against it ask here, so they agree.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @returns {{ x: number, y: number } | null} The mill's place in tiles, or `null` if the
 *   landmark isn't a village or has nowhere to put one.
 */
export function millSite(manifest, sampler, landmark) {
  if (landmark.kind !== 'village') {
    return null
  }

  const { halfX, halfY } = groundHalves(landmark)
  const side = Math.cos(landmark.x * 7.3)
  const { facing = 'south' } = landmark
  // Behind is away from the gate: north of a village whose gate looks south.
  const x = facing === 'east'
    ? landmark.x - (BEHIND + halfX)
    : facing === 'west' ? landmark.x + (BEHIND + halfX) : landmark.x + side * (SIDE_REACH + halfX)
  const y = facing === 'east' || facing === 'west'
    ? landmark.y + side * (SIDE_REACH + halfY)
    : facing === 'north' ? landmark.y + (BEHIND + halfY) : landmark.y - (BEHIND + halfY)
  const dry = sampler.heightAt(x, y) > manifest.seaLevel + 0.04

  return dry && sampler.blockedAt(x, y) < 0.5 ? { x, y } : null
}
