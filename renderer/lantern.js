// @ts-check

import * as THREE from 'three'
import {
  LANTERN_COLOR, LANTERN_DECAY, LANTERN_REACH, lanternPlace, lanternStrength,
} from './lantern-light.js'

/**
 * Creates the light of the lantern at the avatar's belt.
 *
 * It goes wherever the avatar goes, from the open world into a yard or down into a
 * dungeon, and its flame is never quite steady. Where it is and how bright is the rule
 * in `lantern-light.js`.
 *
 * @returns {(stage: THREE.Scene, x: number, y: number, z: number, need: number,
 *   now: number) => void} Call each frame with the scene the avatar is in, where its feet
 *   are in meters, how much the light is needed, 0–1, and the time in milliseconds.
 */
export function createLantern() {
  const light = new THREE.PointLight(LANTERN_COLOR, 0, LANTERN_REACH, LANTERN_DECAY)

  return (stage, x, y, z, need, now) => {
    if (light.parent !== stage) {
      stage.add(light)
    }

    light.position.set(...lanternPlace(x, y, z))
    light.intensity = lanternStrength(need, now)
  }
}
