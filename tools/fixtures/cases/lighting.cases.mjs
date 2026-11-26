// @ts-check

import * as THREE from 'three'
import { createLighting } from '../../../renderer/lighting.js'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn lights and camera distances, and how many of each are drawn. */
const SEED_LIGHTS = 881
const SEED_DISTANCES = 882
const DRAWN = 120

/**
 * Shares of a clear noon for the sun and for the sky: none, a moonlit night, dusk, full,
 * and, for the sky, more than full (a full moon's night sky by day and a lightning flash),
 * where the sky's color stops changing.
 */
const LEVELS = [0, 0.072, 0.2, 0.36, 0.5, 0.9999, 1, 1.0001, 1.08, 4]

/** Light colors, as linear red, green and blue: white, moonlight-like and sunset-like. */
const COLORS = [[1, 1, 1], [0.34, 0.46, 1], [1, 0.32, 0.1]]

/**
 * Distances from the camera to the avatar, in meters: either side of where the shadowed
 * square stops shrinking (50 / 1.15) and stops growing (560 / 1.15), and the three zooms.
 */
const DISTANCES = [0, 1, 43.4, 43.5, 48, 132.8, 486.9, 487, 772.5, 5000]

/** @param {THREE.Color} color @returns {number[]} Its three channels, in linear light. */
const rgb = (color) => [color.r, color.g, color.b]

/**
 * Makes the lights as main.js does and hands back the two it adds to the scene. The
 * renderer is only told to switch shadows on, so a bare object stands in for it.
 *
 * @returns {{ lighting: import('../../../renderer/lighting.js').Lighting,
 *   sun: THREE.DirectionalLight, sky: THREE.HemisphereLight }} The controls and the lights.
 */
function lights() {
  const scene = new THREE.Scene()
  const lighting = createLighting(scene, { shadowMap: {} })
  const sun = /** @type {THREE.DirectionalLight} */ (
    scene.children.find((child) => /** @type {any} */ (child).isDirectionalLight))
  const sky = /** @type {THREE.HemisphereLight} */ (
    scene.children.find((child) => /** @type {any} */ (child).isHemisphereLight))

  return { lighting, sun, sky }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/lighting.js',
  tracked: true,
  build() {
    const { lighting, sun, sky } = lights()

    return {
      constants: { shadowMapSize: sun.shadow.mapSize.x, shadowBias: sun.shadow.bias },
      groups: {
        setLight: table((red, green, blue, sunLevel, skyLevel) => {
          lighting.setLight(new THREE.Color(red, green, blue), sunLevel, skyLevel)

          return {
            sunColor: rgb(sun.color),
            sunIntensity: sun.intensity,
            skyColor: rgb(sky.color),
            groundColor: rgb(sky.groundColor),
            skyIntensity: sky.intensity,
          }
        }, [
          ...cross(COLORS, LEVELS, LEVELS).map(([color, sunLevel, skyLevel]) =>
            [.../** @type {number[]} */ (color), sunLevel, skyLevel]),
          ...seeded(SEED_LIGHTS, DRAWN, (random) =>
            [random(), random(), random(), between(random, 0, 1), between(random, 0, 1.2)]),
        ]),
        shadow: table((distance) => {
          const target = new THREE.Vector3(0, 0, 0)

          lighting.update(target, distance)

          const camera = sun.shadow.camera

          return {
            half: camera.right,
            square: [camera.left, camera.right, camera.bottom, camera.top],
            near: camera.near,
            far: camera.far,
            normalBias: sun.shadow.normalBias,
          }
        }, [
          ...DISTANCES.map((distance) => [distance]),
          ...seeded(SEED_DISTANCES, DRAWN, (random) => [between(random, 0, 900)]),
        ]),
      },
    }
  },
}
