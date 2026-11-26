// @ts-check

import * as THREE from 'three'
import { createDaylight } from '../../../renderer/daylight.js'
import { createSky, HORIZON_COLOR, OVERCAST_COLOR } from '../../../renderer/sky.js'
import { covering } from '../coverage.mjs'
import { fakeDocument } from '../fake-canvas.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn moments, and how many are drawn. */
const SEED_LOOKS = 901
const DRAWN = 120

/** Hours in a day, and the step the day is swept in: half an hour. */
const DAY = 24
const STEP = 0.5

/**
 * How overcast the sky is, 0–1: clear, either side of where the veil shows (0.01), where
 * the haze moves in front of it (0.3) and where the sun and moon are hidden (0.4), and
 * fully overcast.
 */
const GRAYS = [0, 0.009, 0.011, 0.3, 0.31, 0.39, 0.4, 0.97, 1]

/**
 * Hours to run the clock on that put the sun just under the horizon, either side of where
 * its disc stops being drawn (its direction 0.06 below level): after sunset and before
 * sunrise.
 */
const SUN_LEAVING = [8.2, 8.22, 8.24, 8.25, 8.26, 8.28, 19.72, 19.74, 19.75, 19.76, 19.78, 19.8]

/** One star in this many is recorded, besides the first and last few. */
const STAR_STRIDE = 8

/** Stars recorded at each end of the list whatever the stride. */
const STAR_ENDS = 32

/** Saturation of every star, as sky.js writes it into its `hsl()` color, 0–1. */
const STAR_SATURATION = 0.4

/** @param {THREE.Vector3} vector @returns {number[]} Its three parts. */
const xyz = (vector) => [vector.x, vector.y, vector.z]

/** @param {THREE.Color} color @returns {number[]} Its three channels, in linear light. */
const rgb = (color) => [color.r, color.g, color.b]

/**
 * The opacity a canvas color stop was given.
 *
 * @param {string} color - `rgb(255 255 255 / 45%)` or `rgba(255, 255, 255, 0.22)`.
 * @returns {number} Its opacity, 0–1.
 */
function opacityOf(color) {
  const percent = /\/\s*([\d.]+)%\)/.exec(color)
  const share = /,\s*([\d.]+)\)$/.exec(color)

  if (percent) {
    return Number(percent[1]) / 100
  }

  if (!share) {
    throw new Error(`no opacity in the color stop ${color}`)
  }

  return Number(share[1])
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/sky.js',
  tracked: true,
  build() {
    const fake = fakeDocument()
    const sky = createSky()
    const [starCanvas, glowCanvas, , hazeCanvas] = fake.canvases

    fake.remove()

    const [dome, stars, band, glow, disc, moon, veil] = /** @type {any[]} */ (sky.group.children)
    const radius = dome.geometry.parameters.radius
    const camera = new THREE.PerspectiveCamera()
    const lightDirection = new THREE.Vector3()
    const haze = new THREE.Color()

    /**
     * Sets the sky for a moment and reads back everything `update` set.
     *
     * @param {number} skip - Hours to run a fresh clock on from its start.
     * @param {number} gray - How overcast it is, 0–1.
     * @returns {{ hour: number, days: number, look: object }} When it is and the sky then.
     */
    const lookAfter = (skip, gray) => {
      const daylight = createDaylight(lightDirection)

      daylight.skip(skip)

      const light = daylight.update(0)

      haze.copy(light.horizon)
      sky.update(camera, light, gray, haze)

      return {
        hour: light.hour,
        days: light.days,
        look: {
          domeTint: rgb(dome.material.color),
          starOpacity: stars.material.opacity,
          starsVisible: stars.visible,
          bandColor: rgb(band.material.color),
          bandInFront: band.renderOrder > veil.renderOrder,
          veilOpacity: veil.material.opacity,
          veilColor: rgb(veil.material.color),
          veilVisible: veil.visible,
          sunVisible: disc.visible,
          sunAt: xyz(disc.position),
          glowColor: rgb(glow.material.color),
          glowOpacity: glow.material.opacity,
          moonVisible: moon.visible,
          moonAt: xyz(moon.position),
        },
      }
    }
    const moments = /** @type {number[][]} */ ([
      ...cross(Array.from({ length: DAY / STEP }, (_, index) => index * STEP), GRAYS),
      ...cross(SUN_LEAVING, [0, 0.39, 0.4]),
      ...seeded(SEED_LOOKS, DRAWN, (random) => [between(random, 0, DAY * 9), random()]),
    ]).map(([skip, gray]) => ({ gray, ...lookAfter(skip, gray) }))
    const looks = new Map(
      moments.map((moment) => [`${moment.hour} ${moment.days} ${moment.gray}`, moment.look]),
    )

    // The dome's color is worked out once per vertex. One vertex of each ring is read.
    const position = dome.geometry.getAttribute('position')
    const color = dome.geometry.getAttribute('color')
    const perRing = dome.geometry.parameters.widthSegments + 1
    const rings = Array.from(
      { length: dome.geometry.parameters.heightSegments + 1 },
      (_, ring) => ring * perRing,
    )
    const domeColors = new Map(rings.map((vertex) => [
      Math.max(0, position.getY(vertex) / radius),
      [color.getX(vertex), color.getY(vertex), color.getZ(vertex)],
    ]))

    // The first rectangle painted is the night sky itself; every one after it is a star.
    const painted = starCanvas.rects.slice(1).map((rect) => {
      const parts = /^hsl\(([\d.e+-]+) ([\d.]+)% ([\d.e+-]+)%\)$/.exec(String(rect.fillStyle))

      if (!parts) {
        throw new Error(`a star was painted with ${rect.fillStyle}, not an hsl() color`)
      }

      return {
        x: rect.x,
        y: rect.y,
        size: rect.width,
        hue: Number(parts[1]),
        saturation: Number(parts[2]) / 100,
        lightness: Number(parts[3]),
        opacity: rect.globalAlpha,
      }
    })
    const recorded = painted
      .map((_, index) => index)
      .filter((index) => index < STAR_ENDS || index >= painted.length - STAR_ENDS
        || index % STAR_STRIDE === 0)

    if (painted.some((star) => star.saturation !== STAR_SATURATION)) {
      throw new Error(`a star is not ${STAR_SATURATION} saturated, which the star colors assume`)
    }

    return {
      constants: {
        HORIZON_COLOR: `str:${HORIZON_COLOR}`,
        OVERCAST_COLOR: `str:${OVERCAST_COLOR}`,
        radius,
        // Sizes and distances below are shares of the dome's radius.
        bodyDistance: disc.position.length() / radius,
        discRadius: disc.geometry.parameters.radius / radius,
        glowRadius: glow.geometry.parameters.radius / radius,
        moonSide: moon.geometry.parameters.width / radius,
        bandRadius: band.geometry.parameters.radiusTop / radius,
        bandHeight: band.geometry.parameters.height / radius,
        bandCenter: band.position.y / radius,
        discColor: rgb(disc.material.color),
        starCount: painted.length,
        starSaturation: STAR_SATURATION,
        starCanvas: [starCanvas.width, starCanvas.height],
        nightStops: starCanvas.gradients[0].stops.map(([offset, stop]) => [offset, `str:${stop}`]),
        glowStops: glowCanvas.gradients[0].stops.map(([offset, stop]) => [offset, opacityOf(stop)]),
        hazeStops: hazeCanvas.gradients[0].stops.map(([offset, stop]) => [offset, opacityOf(stop)]),
      },
      groups: {
        look: covering('look', table(
          (hour, days, gray) => looks.get(`${hour} ${days} ${gray}`),
          moments.map((moment) => [moment.hour, moment.days, moment.gray]),
        ), {
          'the stars are out': [60, (look) => look.starsVisible],
          'the stars are hidden': [60, (look) => !look.starsVisible],
          'the sun is in the sky': [60, (look) => look.sunVisible],
          'the moon is in the sky': [60, (look) => look.moonVisible],
          'neither is shown': [20, (look) => !look.sunVisible && !look.moonVisible],
          'the dome is tinted by the glow': [30, (look) => look.domeTint[2] < look.domeTint[0]],
          'the haze is in front of the veil': [60, (look) => look.bandInFront],
        }),
        dome: table((up) => domeColors.get(up), [...domeColors.keys()].map((up) => [up])),
        stars: table((index) => painted[index], recorded.map((index) => [index])),
        starColor: table(
          (hue, lightness) => rgb(new THREE.Color().setHSL(
            hue / 360,
            STAR_SATURATION,
            lightness / 100,
            THREE.SRGBColorSpace,
          )),
          recorded.map((index) => [painted[index].hue, painted[index].lightness]),
        ),
      },
    }
  },
}
