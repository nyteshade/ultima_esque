// @ts-check

import * as THREE from 'three'
import { createDaylight } from './daylight.js'
import { foliageWind } from './models/foliage.js'
import { createSky, OVERCAST_COLOR } from './sky.js'
import { auroraStrength } from './weather/aurora-curtains.js'
import { createAurora } from './weather/aurora.js'
import { createBolt } from './weather/bolt.js'
import { cloudLayerHeight } from './weather/cloud-look.js'
import { cloudShadeLayer, cloudShadeReach, cloudShadeStrength } from './weather/cloud-shade.js'
import { cloudShadowReach, cloudShadowStrength } from './weather/cloud-shadow.js'
import { cloudTileSize } from './weather/cloud-map.js'
import { cloudTiles } from './weather/cloud-pattern.js'
import { createClouds } from './weather/clouds.js'
import { FLASH_LIFT, flashSky } from './weather/flash-light.js'
import { createLightning } from './weather/lightning.js'
import { createMeteors } from './weather/meteors.js'
import { outlook } from './weather/outlook.js'
import { createPrecipitation } from './weather/precipitation.js'
import { bowStrength, showersAfter } from './weather/rainbow-bow.js'
import { whatFalls } from './weather/rainfall.js'
import { createRainbow } from './weather/rainbow.js'
import { starryNight } from './weather/shooting-star.js'
import { createWeather } from './weather/weather.js'
import { createBirds } from './wildlife/birds.js'

/** Color the air takes on when the wind fills it with sand. */
const DUST_COLOR = '#cdb98c'

/**
 * @typedef {object} Air
 * @property {import('./daylight.js').Daylight} light - The time of day's light.
 * @property {import('./weather/weather.js').Conditions} conditions - The weather.
 * @property {THREE.Vector3} direction - Unit vector toward the sun or moon, whichever is
 *   lighting the world.
 * @property {THREE.Color} haze - Color of the horizon and of distant haze right now.
 * @property {number} flash - How bright lightning is right now, 0–1.
 * @property {number} dust - How much blown sand is in the air, 0–1.
 * @property {number} dim - How bright the daylight is overall, from a little at night to
 *   1 by day. Things that have their own color, such as clouds, are scaled by it.
 * @property {number} sunLevel - Sunlight or moonlight right now, as a share of clear noon,
 *   after the weather and passing cloud.
 * @property {number} skyLevel - Sky light right now, as a share of clear noon.
 */

/**
 * @typedef {object} View
 * @property {THREE.Scene} stage - The scene being drawn.
 * @property {number} dt - Frame time, in seconds.
 * @property {number} now - The time, in milliseconds.
 * @property {number} seaHeight - Height of mean sea level in the scene being drawn, in
 *   meters, which the cloud layer hangs above: the world's out in the world, and the
 *   floor's, which is 0, in a walled yard.
 * @property {boolean} [hidden] - True to hide the whole sky, as under the sea.
 * @property {boolean} [freezing] - True where what falls is snow.
 * @property {number} [latitude] - How far toward a pole the viewer is, 0–1, which decides
 *   whether the aurora shows.
 * @property {number} [coast] - 1 near the sea, where the birds overhead are gulls.
 */

/**
 * Creates everything overhead: the clock, the weather, and the sky, clouds, rain or snow,
 * lightning and birds they produce. One atmosphere serves the world outside and every
 * open-air place within it, so walking through a town gate doesn't change the weather.
 *
 * @param {object} parts
 * @param {THREE.Vector3} parts.lightDirection - Kept pointing toward the sun or moon.
 * @param {import('./camera.js').CameraRig} parts.rig - The camera.
 * @param {(delay: number) => void} parts.onThunder - Called at each lightning strike with
 *   the delay before its thunder should be heard, in seconds.
 * @param {{ width: number, depth: number }} parts.map - How far the map runs before it
 *   repeats, east and south, in meters: the birds follow a camera that may be handed
 *   over a whole map from where it last was.
 * @returns {{ air: Air, weather: ReturnType<typeof createWeather>,
 *   daylight: ReturnType<typeof createDaylight>,
 *   advance: (dt: number, now: number, dry?: number) => Air,
 *   dress: (view: View) => void }} `advance` moves the clock and weather on by a frame;
 *   `dry` is how arid the country here is, 0–1. `dress` then sets the sky, clouds,
 *   precipitation and birds in the scene being drawn.
 */
export function createAtmosphere({ lightDirection, rig, onThunder, map }) {
  const sky = createSky()

  // The cloud pattern fits the map a whole number of times, so it does not jump where the
  // map wraps.
  cloudTileSize.fromArray(cloudTiles(map.width, map.depth))

  const clouds = createClouds()
  const precipitation = createPrecipitation()
  const birds = createBirds(map)
  const aurora = createAurora()
  const rainbow = createRainbow()
  const meteors = createMeteors()
  let showers = 0
  const weather = createWeather()
  const daylight = createDaylight(lightDirection)
  const bolt = createBolt()
  const lightning = createLightning((delay) => {
    bolt.strike(rig.camera, delay)
    onThunder(delay)
  })
  const dullSky = new THREE.Color()
  const sandSky = new THREE.Color()
  const flashWhite = new THREE.Color('#dfe6ff')
  /** @type {Air} */
  const air = {
    light: daylight.update(0),
    conditions: weather.update(0),
    direction: lightDirection,
    haze: new THREE.Color(),
    flash: 0,
    dim: 1,
    dust: 0,
    sunLevel: 1,
    skyLevel: 1,
  }

  return {
    air,
    weather,
    daylight,
    advance: (dt, now, dry = 0) => {
      const light = daylight.update(dt)
      const conditions = weather.update(dt, dry)

      air.dim = 0.06 + 0.94 * light.day
      air.flash = lightning(dt, conditions.storm)
      air.sunLevel = light.lightLevel * conditions.sun
      cloudShadeStrength.value = cloudShadowStrength(light.day, conditions.gray)
      cloudShadeReach.fromArray(
        cloudShadowReach(lightDirection.x, lightDirection.y, lightDirection.z),
      )
      // A flash is bright against the light already there, and takes the light and the
      // haze the same share of the way to a clear noon's (flash-light.js).
      const skyLevel = light.ambient * conditions.ambient
      air.skyLevel = skyLevel + flashSky(air.flash, air.sunLevel, skyLevel)
      dullSky.set(OVERCAST_COLOR).multiplyScalar(air.dim)
      air.haze.lerpColors(light.horizon, dullSky, conditions.gray)
        .lerp(flashWhite, air.flash * FLASH_LIFT)

      // In dry country a rising wind lifts sand off the ground, and the air turns the
      // color of it.
      air.dust = Math.max(0, conditions.wind - 0.3) * dry * 0.9
      air.haze.lerp(sandSky.set(DUST_COLOR).multiplyScalar(air.dim), air.dust * 0.75)
      foliageWind.value = conditions.wind
      outlook.fall = conditions.fall

      return air
    },
    dress: ({
      stage, dt, now, seaHeight, hidden = false, freezing = false, latitude = 0, coast = 0,
    }) => {
      const { light, conditions } = air

      const dusty = freezing ? 0 : air.dust

      if (sky.group.parent !== stage) {
        stage.add(
          sky.group,
          clouds.mesh,
          precipitation.mesh,
          birds.group,
          aurora.group,
          rainbow.mesh,
          meteors.mesh,
          bolt.mesh,
        )
      }

      // Under a roof or under ground the flash is seen but not the bolt.
      bolt.update(hidden ? 0 : air.flash)

      meteors.update(rig.camera, dt, starryNight(light.day, conditions.cover, hidden))

      // A rainbow needs rain in the air and the sun out at once, which mostly happens
      // as a shower is passing: rain still falling yonder for a minute or so after the
      // cloud here has broken.
      showers = showersAfter(showers, conditions.fall, dt)
      rainbow.update(
        rig.camera,
        light.sun,
        bowStrength(showers, conditions.sun, light.day, light.sun.y, hidden || freezing),
      )

      aurora.update(
        rig.camera,
        now / 1000,
        auroraStrength(light.day, conditions.cover, latitude, hidden),
      )

      birds.update(
        dt,
        rig.camera,
        // Birds fly by day in fair weather. Rain grounds them, and so does blowing dust.
        hidden || freezing ? 0 : light.day * (1 - conditions.fall) * (1 - Math.min(1, dusty * 2.5)),
        coast,
      )
      sky.group.visible = !hidden
      sky.update(rig.camera, light, conditions.gray, air.haze)
      clouds.mesh.visible = !hidden
      // The shadows are thrown from the layer of the scene being drawn.
      cloudShadeLayer.value = cloudLayerHeight(seaHeight)
      clouds.update(
        rig.camera, seaHeight, now / 1000, conditions.cover, conditions.gray, air.dim,
      )
      const falling = whatFalls(conditions.fall, air.dust, freezing, hidden)

      precipitation.update(
        dt, rig.camera, rig.yaw(), falling.kind, falling.amount, conditions.wind,
      )
    },
  }
}
