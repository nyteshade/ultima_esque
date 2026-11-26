// @ts-check

import { climateAround } from './interiors/climate.js'
import { createInteriors } from './interiors/interior.js'
import { smallTalk } from './interiors/small-talk.js'
import {
  createTrail, doorAt, doorwayOf, pathOf, personAt, talkKey, useOf,
} from './place-rule.js'

/**
 * @typedef {object} Places
 * @property {() => import('./interiors/interior.js').Interior | null} current - The place
 *   the avatar is inside, or `null` out in the world.
 * @property {() => string} path - The places walked through to get here, outermost first,
 *   such as "town › cottage".
 * @property {() => any} doorway - Out in the world: the landmark the avatar is standing
 *   at the entrance of, if it can be entered and the avatar is on foot.
 * @property {() => import('./interiors/interior.js').Door | undefined} doorHere - Inside
 *   a place: the door the avatar is standing at.
 * @property {() => { x: number, z: number } | undefined} personHere - Inside a place: the
 *   person the avatar is standing close enough to speak to, unless a door is nearer.
 * @property {(air?: import('./atmosphere.js').Air) => string} use - Goes through whatever
 *   door or entrance the avatar is at. With no door at hand but a person near, speaks to
 *   them, and returns what they say.
 */

/**
 * Keeps track of which place the avatar is in and moves it between them.
 *
 * Places nest: a town holds houses, a dungeon holds deeper levels. Going in remembers
 * where the avatar stood, so coming back out puts it at the same door.
 *
 * @param {object} parts
 * @param {any} parts.manifest - The world manifest, for its landmarks.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} parts.sampler - World lookups,
 *   for the country round a settlement, which decides how it is built.
 * @param {import('./avatar.js').Avatar} parts.avatar - The avatar.
 * @param {ReturnType<typeof import('./interiors/indoor-walk.js').createIndoorWalk>}
 *   parts.walk - The avatar's movement inside places.
 * @param {import('./camera.js').CameraRig} parts.rig - The camera.
 * @param {import('three').Scene} parts.overworld - The scene of the world outside.
 * @returns {Places} The places.
 */
export function createPlaces({ manifest, sampler, avatar, walk, rig, overworld }) {
  const interiors = createInteriors()
  /** @type {import('./interiors/interior.js').Interior | null} */
  let room = null
  /** @type {ReturnType<typeof createTrail<import('./interiors/interior.js').Interior>>} */
  const trail = createTrail()

  const doorway = () => doorwayOf(
    manifest, interiors.entryFor, avatar.state.x, avatar.state.y, avatar.state.flying,
  )

  const doorHere = () => doorAt(room?.doors, walk.position.x, walk.position.z)

  const personHere = () =>
    personAt(room?.people?.(), room?.doors, walk.position.x, walk.position.z)

  /**
   * Moves the avatar into a place, remembering the way back.
   *
   * @param {string} key - Key of the place to enter.
   */
  const enter = (key) => {
    trail.enter(room, walk.position.x, walk.position.z)
    room = interiors.get(key)
    room.scene.add(avatar.mesh)
    walk.moveTo(room.spawn.x, room.spawn.z)
    rig.setEnvironment(room.camera)
  }

  /** Moves the avatar back out to wherever it came in from. */
  const leave = () => {
    const back = trail.leave()

    if (back) {
      room = back.place
      room.scene.add(avatar.mesh)
      walk.moveTo(back.x, back.z)
      rig.setEnvironment(room.camera)
    }
    else {
      room = null
      overworld.add(avatar.mesh)
      rig.setEnvironment(null)
    }
  }

  return {
    current: () => room,
    path: () => pathOf(trail.places().map((place) => place.title), room?.title),
    doorway,
    doorHere,
    personHere,
    use: (air) => {
      const door = room ? doorHere() : undefined
      const person = room ? personHere() : undefined
      const landmark = room ? undefined : doorway()
      const act = useOf(room !== null, door, person, air, landmark)

      if (act === 'speak' && person && air) {
        return smallTalk(talkKey(person), air, person.trade)
      }

      if (act === 'enter' && door?.to) {
        enter(door.to)
      }
      else if (act === 'enter' && landmark) {
        const climate = climateAround(manifest, sampler, landmark.x, landmark.y)

        enter(/** @type {string} */ (interiors.entryFor(landmark, climate)))
      }
      else if (act === 'leave') {
        leave()
      }

      return ''
    },
  }
}
