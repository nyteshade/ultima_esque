// @ts-check

import * as THREE from 'three'
import {
  FLAME, GLASS_DAY, GLASS_NIGHT, lampGlow, windowGlow,
} from '../../../renderer/models/lamp-glow.js'
import { abed } from '../../../renderer/interiors/hours.js'
import { cross } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Daylight, 0–1, with its ends, beyond them and not a number. */
const DAYS = [0, -0, 0.1, 0.3125, 0.5, 0.6875, 0.9, 1, 1.2, -0.2, NaN]

/** Hours of the day at which a settlement is up, going to bed, abed and rising. */
const HOURS = [0, 0.5, 1, 1.5, 3, 5, 5.5, 12, 24]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/models/lamp-glow.js',
  tracked: true,
  build() {
    const day = new THREE.Color(GLASS_DAY)
    const night = new THREE.Color(GLASS_NIGHT)
    const flame = new THREE.Color(FLAME)
    const glass = new THREE.Color()

    return {
      groups: {
        lampGlow: table(lampGlow, DAYS.map((share) => [share])),
        windowGlow: table(
          (share, hour) => windowGlow(lampGlow(share), abed(hour)),
          cross(DAYS, HOURS),
        ),
        // The glass's colour is worked out as `glass.js` does, by three.js.
        glassColor: table((share) => {
          glass.lerpColors(night, day, share)

          return [glass.r, glass.g, glass.b]
        }, DAYS.map((share) => [share])),
        flame: table(() => [flame.r, flame.g, flame.b], [[]]),
      },
    }
  },
}
