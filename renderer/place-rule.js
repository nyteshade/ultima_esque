// @ts-check

// The plain rule of moving between places: which landmark's entrance the avatar stands
// at, which door or person inside a place it is near enough to use, what pressing E then
// does, and the way back out that is remembered. `places.js` keeps the places themselves
// and moves the avatar and the camera. Imported by a relative path, so this file loads
// under Node and the rule can be tested there. `native/rules/src/place_rule/` is the same
// rule in Rust.

import { nearestWrappedDelta } from '../shared/wrap.mjs'

/** How far beyond a landmark's own girth its entrance reaches, in tiles. */
export const DOORWAY_REACH = 0.8

/** How near someone must be to be spoken to, in meters. */
export const SPEAKING_REACH = 2.1

/**
 * How far in front of the door it left by the avatar is put on coming back out of a
 * place, in meters toward +z, so it does not stand on the spot that would take it
 * straight back in.
 */
export const BACK_FROM_DOOR = 0.6

/** What stands between the names of nested places in the HUD: "town › cottage". */
export const PATH_BETWEEN = ' › '

/**
 * Finds the landmark the avatar is standing at the entrance of, out in the world.
 *
 * @template {{ x: number, y: number, collisionRadiusTiles: number }} L
 * @param {{ widthTiles: number, heightTiles: number, landmarks: L[] }} manifest - The
 *   world manifest.
 * @param {(landmark: L) => unknown} enterable - Truthy for a landmark that can be entered.
 * @param {number} x - Where the avatar is across the map, in tiles. Need not be wrapped.
 * @param {number} y - Where it is down the map, in tiles.
 * @param {boolean} flying - True while the avatar flies: nothing is entered from the air.
 * @returns {L | undefined} The first landmark in the manifest's order that can be entered
 *   and is near enough, measured the nearest way round the map.
 */
export function doorwayOf(manifest, enterable, x, y, flying) {
  return flying
    ? undefined
    : manifest.landmarks.find((landmark) => enterable(landmark) && Math.hypot(
      nearestWrappedDelta(landmark.x, x, manifest.widthTiles),
      nearestWrappedDelta(landmark.y, y, manifest.heightTiles),
    ) < landmark.collisionRadiusTiles + DOORWAY_REACH)
}

/**
 * Finds the door the avatar is standing at, inside a place.
 *
 * @template {{ x: number, z: number, r: number }} D
 * @param {D[] | undefined} doors - The place's doors; none out in the world.
 * @param {number} x - Where the avatar is, in meters.
 * @param {number} z - Where the avatar is, in meters.
 * @returns {D | undefined} The first door it is within reach of.
 */
export function doorAt(doors, x, z) {
  return doors?.find((door) => Math.hypot(door.x - x, door.z - z) < door.r)
}

/**
 * Finds the person the avatar is standing close enough to speak to, inside a place. A
 * guard standing by a gate can still be spoken to: whichever of the person and the door
 * is nearer is the one E acts on.
 *
 * @template {{ x: number, z: number }} P
 * @param {P[] | undefined} people - Where the place's people are now; none out in the
 *   world.
 * @param {{ x: number, z: number, r: number }[] | undefined} doors - The place's doors.
 * @param {number} x - Where the avatar is, in meters.
 * @param {number} z - Where the avatar is, in meters.
 * @returns {P | undefined} The first person within reach, unless a door is at hand and
 *   no farther off than they are.
 */
export function personAt(people, doors, x, z) {
  const away = (/** @type {{ x: number, z: number }} */ spot) =>
    Math.hypot(spot.x - x, spot.z - z)
  const person = people?.find((candidate) => away(candidate) < SPEAKING_REACH)
  const door = doorAt(doors, x, z)

  return person && (!door || away(person) < away(door)) ? person : undefined
}

/**
 * @param {{ x: number, z: number }} person - Someone spoken to, where they are, in meters.
 * @returns {number} The number `smallTalk` picks their words by.
 */
export function talkKey(person) {
  return person.x * 13 + person.z * 7
}

/**
 * Says what pressing E does.
 *
 * @param {boolean} inside - True inside a place, false out in the world.
 * @param {{ to: string | null } | undefined} door - Inside: what `doorAt` found.
 * @param {unknown} person - Inside: what `personAt` found.
 * @param {unknown} air - The state of the sky, which what people say depends on. Without
 *   it nobody is spoken to.
 * @param {unknown} landmark - Out in the world: what `doorwayOf` found.
 * @returns {'speak' | 'enter' | 'leave' | 'none'} Speak to the person; go through the
 *   door or the entrance into another place; go back out the way the avatar came; or
 *   nothing.
 */
export function useOf(inside, door, person, air, landmark) {
  if (!inside) {
    return landmark ? 'enter' : 'none'
  }

  if (person && air) {
    return 'speak'
  }

  if (door?.to) {
    return 'enter'
  }

  return door ? 'leave' : 'none'
}

/**
 * Remembers the way back out. Places nest: a town holds houses, a dungeon holds deeper
 * levels. Going in remembers where the avatar stood, so coming back out puts it at the
 * same door.
 *
 * @template P
 * @returns {{ enter: (from: P | null, x: number, z: number) => void,
 *   leave: () => { place: P, x: number, z: number } | undefined,
 *   places: () => P[] }} `enter` is told the place the avatar is leaving for a deeper
 *   one, or `null` out in the world, and where it stood there, in meters. `leave` gives
 *   the place it goes back out to and where it is put there, a step in front of the door,
 *   or nothing when the way back leads out into the world. `places` lists the places
 *   passed through, outermost first.
 */
export function createTrail() {
  /** @type {{ place: P, x: number, z: number }[]} */
  const trail = []

  return {
    enter: (from, x, z) => {
      if (from) {
        trail.push({ place: from, x, z })
      }
    },
    leave: () => {
      const back = trail.pop()

      return back && { place: back.place, x: back.x, z: back.z + BACK_FROM_DOOR }
    },
    places: () => trail.map((step) => step.place),
  }
}

/**
 * @param {string[]} titles - The names of the places walked through, outermost first.
 * @param {string | undefined} title - The name of the place the avatar is in, if any.
 * @returns {string} The way here for the HUD, such as "town › cottage"; empty out in the
 *   world.
 */
export function pathOf(titles, title) {
  return [...titles, title ?? ''].join(PATH_BETWEEN)
}
