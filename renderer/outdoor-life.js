// @ts-check

import { createBreath } from './breath.js'
import { createBubbles } from './bubbles.js'
import { createDustPuffs } from './dust-puffs.js'
import { createFallingLeaves } from './falling-leaves.js'
import { createFootprints } from './footprints.js'
import {
  BATS_OVERHEAD, batsOut, breathEffort, breathShows, createFishRises, createRainRings,
  dustDryness, fishCanRise, HEAD_ABOVE_FEET, insectCountry, insectsCalm, leafCountry,
  MOUTH_ABOVE_FOCUS, onFoot, rabbitsOut, RISE_RINGS, runnerSpeed, WAKE_SIZE,
} from './outdoor-life-rule.js'
import { createShips } from './people/ships.js'
import { createRipples } from './ripples.js'
import { createSwimmerRings, isWading } from './swimmer-rings.js'
import { createTravellers } from './people/travellers.js'
import { createFish } from './wildlife/fish.js'
import { createBats } from './wildlife/bats.js'
import { createHerds } from './wildlife/herds.js'
import { createRabbits } from './wildlife/rabbits.js'
import { createInsects } from './wildlife/insects.js'

/**
 * @typedef {object} Moment
 * @property {number} dt - Frame time, in seconds.
 * @property {import('three').Camera} camera - The camera.
 * @property {import('./avatar.js').AvatarState} avatar - The avatar's state.
 * @property {import('three').Vector3} target - The point the camera looks at, in meters.
 * @property {string} terrain - ID of the terrain under the avatar.
 * @property {boolean} underwater - True while the camera is under the sea.
 * @property {boolean} freezing - True where what falls is snow, which leaves water
 *   unmarked.
 * @property {import('./atmosphere.js').Air} air - The sky and weather.
 */

/**
 * Creates everything that lives and moves in the open world besides the avatar, and the
 * marks the avatar leaves on it: herds, travellers and their mules, ships, fish, insects,
 * footprints, the dust a runner raises, a diver's bubbles and the rings a swimmer spreads
 * on the water.
 *
 * Each is its own module. This one only makes them and passes each what it needs every
 * frame, so the main loop has one call to make. What each is passed, and where fish rise
 * and rain falls on the water, are the rules in `outdoor-life-rule.js`.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {import('three').Scene} scene - The scene of the world outside.
 * @param {import('./collision.js').Collision} collision - Collision checks.
 * @param {import('./sea.js').Sea} sea - The sea at this moment, for whatever floats in
 *   its surface: the rings, a diver's bubbles and the ships.
 * @returns {{ update: (moment: Moment) => void,
 *   travellerNear: (x: number, y: number) => { x: number, y: number } | undefined,
 *   fireside: (x: number, y: number) => number }} Call `update` each frame while the
 *   avatar is outdoors. `travellerNear` gives the traveller within speaking distance of a
 *   point, in tiles, if there is one. `fireside` says how loud the nearest campfire is
 *   from a point, 0–1.
 */
export function createOutdoorLife(world, sampler, scene, collision, sea) {
  const { tileSizeMeters: ts, seaLevel, widthTiles, heightTiles } = world.manifest
  // How far the map runs before it repeats, in meters: what stays in the air or on the
  // ground from frame to frame keeps to the copy of itself nearest the avatar.
  const mapMeters = { width: widthTiles * ts, depth: heightTiles * ts }
  const groundMeters = (/** @type {number} */ x, /** @type {number} */ z) =>
    sampler.heightAt(x / ts, z / ts) * ts
  const fish = createFish(mapMeters)
  const herds = createHerds(world, sampler, scene)
  const rabbits = createRabbits(world, sampler, scene, collision.blocked)
  const bats = createBats(scene, mapMeters)
  const travellers = createTravellers(world, sampler, scene, collision.groundAt)
  // What there is to stand on: the ground, or a bridge's deck or a floe of sea ice.
  const footingMeters = (/** @type {number} */ x, /** @type {number} */ z) =>
    collision.groundAt(x / ts, z / ts) * ts
  const footprints = createFootprints(scene, footingMeters, mapMeters)
  const insects = createInsects(scene, groundMeters, mapMeters)
  const bubbles = createBubbles(scene, seaLevel * ts, sea, mapMeters)
  const dust = createDustPuffs(scene, groundMeters, mapMeters)
  const leaves = createFallingLeaves(scene, groundMeters, mapMeters)
  const breath = createBreath(scene, mapMeters)
  const ripples = createRipples(scene, world.manifest)
  const ships = createShips(world, sampler, scene, (x, z) => ripples.emit(x, z, WAKE_SIZE), sea)
  const swimmerRings = createSwimmerRings()
  const fishRises = createFishRises(Math.random)
  const rainRings = createRainRings(Math.random)

  scene.add(fish.group)

  const update = (/** @type {Moment} */ moment) => {
    const { dt, camera, avatar, target, terrain, underwater, freezing, air } = moment
    const { conditions, light } = air

    herds(dt, avatar.x, avatar.y, light.day)
    rabbits(dt, target.x, target.z, rabbitsOut(light.day, conditions.fall, freezing))
    // Bats fly from dusk to dawn in fair weather, over country with insects in it, and
    // not where it is freezing.
    bats(
      dt,
      target.x,
      target.y + BATS_OVERHEAD,
      target.z,
      batsOut(light.day, conditions.fall, terrain, freezing, underwater),
    )

    // Travellers keep to the road in the rain, hooded and cloaked. Only night stops them.
    travellers.update(dt, avatar.x, avatar.y, light.day)
    ships(dt, avatar.x, avatar.y, conditions.wind)
    fish.update(dt, camera, underwater, groundMeters)
    footprints(target.x, target.z, terrain, onFoot(avatar.flying, avatar.swimming))
    bubbles(dt, target.x, avatar.altitude + HEAD_ABOVE_FEET, target.z, avatar.submerged)
    leaves(dt, target.x, target.z, leafCountry(terrain, underwater, freezing), conditions.wind)
    breath(
      dt,
      target.x,
      // The camera's focus is at the avatar's chest: the mouth is a little above it.
      target.y + MOUTH_ABOVE_FOCUS,
      target.z,
      avatar.heading ?? 0,
      breathShows(freezing, avatar.flying, avatar.swimming),
      breathEffort(avatar.speed),
    )
    dust(
      dt,
      target.x,
      target.z,
      terrain,
      runnerSpeed(avatar.speed, ts, avatar.flying, avatar.swimming),
      dustDryness(conditions.fall, freezing),
    )

    // A swimmer at the surface leaves a ring with every stroke, and one now and then
    // while treading water. Wading in the shallows does the same. Breaking the surface,
    // going under or coming up, sends out a burst of rings.
    const wading = isWading(
      avatar,
      groundMeters(target.x, target.z),
      footingMeters(target.x, target.z),
      seaLevel * ts + sea.riseAt(target.x, target.z),
    )

    for (const size of swimmerRings(dt, avatar, wading)) {
      ripples.emit(target.x, target.z, size)
    }

    // A fish rises now and then on any water near by, and leaves a ring or two. They
    // rise most in the calm of morning and evening, and not at all through ice.
    const rise = fishRises(dt, target.x, target.z, light.day, conditions.wind)

    if (rise
      && fishCanRise(groundMeters(rise.x, rise.z), footingMeters(rise.x, rise.z), seaLevel * ts)) {
      for (const size of RISE_RINGS) {
        ripples.emit(rise.x, rise.z, size)
      }
    }

    // Rain pocks any water near the avatar with small rings.
    for (const ring of rainRings(
      dt, target.x, target.z, conditions.fall, freezing, groundMeters, seaLevel * ts,
    )) {
      ripples.emit(ring.x, ring.z, ring.size)
    }

    ripples.update(dt, target.x, target.z)
    insects(
      dt,
      camera,
      target.x,
      target.z,
      insectCountry(terrain, underwater),
      light.day,
      insectsCalm(conditions.fall, conditions.wind),
    )
  }

  return { update, travellerNear: travellers.near, fireside: travellers.fireside }
}
