// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rules can be tested there.
import { mulberry32 } from '../../shared/rng.mjs'
import { frameLength } from '../frame-step.js'
import { GRAZER_LEGS, legSwing } from '../wildlife/grazer-gait.js'

/**
 * How fast a hen pecks, in radians of its nod a second: about one peck a second (a full
 * nod is 2π radians). It was `performance.now() / 160`: a thousand milliseconds over 160.
 */
const PECK_RATE = 6.25

/** How many animals a village keeps, and how many of them are hens; the rest are sheep. */
export const ANIMALS = 12
export const HENS = 8

/** The colors hens come in. A hen's is `FEATHERS[index % FEATHERS.length]`. */
export const FEATHERS = ['#e6dfcf', '#8a5a34', '#3a3028', '#c9a86a']

/** How fast a hen scuttles and a sheep ambles, in meters per second. */
const HEN_PACE = 1.3
const SHEEP_PACE = 0.6

/** Below this much daylight, 0–1, the hens are shut in and the sheep lie down. */
const NIGHT_BELOW = 0.22

/** How far inside the walls the animals keep, in meters. */
const MARGIN = 3

/** How far a sheep's body sinks when it lies down, in meters. */
const LIES_LOW = 0.34

/** How far a lying sheep's legs fold, in radians: the front pair forward, the hind back. */
const FOLDED = 1.45

/** How far a sheep's neck is lowered walking, lying down and grazing, in radians. */
const NECK_WALKING = 0.1
const NECK_LYING = 0.5
const NECK_GRAZING = 1.25

/**
 * How far through its walk a sheep's legs go for each radian of its step, and how far
 * they swing each way, in radians: a sheep is a small grazer and ambles, so its legs go
 * slower and less far than a grazer's in a herd (`WALK_SWING`, 0.45), in the same order
 * (`legSwing` in `wildlife/grazer-gait.js`, the one rule of how four legs walk).
 */
const LEG_RATE = 0.6
const LEG_SWING = 0.4

/**
 * @typedef {object} YardAnimal
 * @property {boolean} hen - True for a hen, false for a sheep.
 * @property {number} x - Where it is, in meters.
 * @property {number} z - Where it is, in meters.
 * @property {number} y - How high it is drawn, in meters: below 0 for a sheep lying down.
 * @property {number} turn - Which way it faces, in radians about the vertical axis.
 * @property {number} rest - How long it still stands where it is, in seconds.
 * @property {number} pace - How fast it walks, in meters per second.
 * @property {number} stride - How far through its step it is, in radians.
 * @property {number} down - How far a sheep has lain down, 0–1.
 * @property {boolean} shown - False for a hen shut in for the night.
 * @property {boolean} walking - True in a frame it walks.
 * @property {number} nod - How far a hen's body tips forward as it pecks, in radians.
 * @property {number[]} legs - How far each of a sheep's legs swings, in radians.
 * @property {number} neck - How far a sheep's neck is lowered, in radians.
 */

/**
 * Decides what a village's animals do: hens that peck and scuttle about, and a few sheep
 * that drift across the green. At night the hens go in to roost and the sheep lie down.
 *
 * @param {number} halfW - Half the place's width, in meters.
 * @param {number} halfD - Half the place's depth, in meters.
 * @param {(x: number, z: number) => boolean} blocked - True where nothing can stand.
 * @param {() => number} [random] - Gives a number from 0 up to 1 each time it is called:
 *   what decides when an animal turns and how long it rests.
 * @returns {{ animals: YardAnimal[], update: (lasted: number, day?: number) => void }} The
 *   animals as they are now. Call `update` each frame with how long the frame lasted, in
 *   seconds (taken as `frameLength` takes it), and how much
 *   daylight there is, 0–1.
 */
export function createYardFlock(halfW, halfD, blocked, random = Math.random) {
  const rng = mulberry32(Math.round(halfW * 7 + halfD * 3))
  /** @type {YardAnimal[]} */
  const animals = []

  for (let i = 0; i < ANIMALS; i++) {
    const hen = i < HENS

    animals.push({
      hen,
      x: (rng() - 0.5) * halfW,
      z: (rng() - 0.5) * halfD,
      y: 0,
      turn: rng() * 6,
      rest: rng() * 4,
      pace: hen ? HEN_PACE : SHEEP_PACE,
      stride: 0,
      down: 0,
      shown: true,
      walking: false,
      nod: 0,
      legs: hen ? [] : Array.from({ length: GRAZER_LEGS }, () => 0),
      neck: 0,
    })
  }

  // Time as the frames have counted it, in seconds: it stops while the picture does.
  let seconds = 0

  return {
    animals,
    update: (lasted, day = 1) => {
      const dt = frameLength(lasted)

      seconds += dt

      // After dark the hens are shut in to roost and the sheep lie down where they are.
      const night = day < NIGHT_BELOW

      for (const animal of animals) {
        animal.shown = !animal.hen || !night
        animal.down = Math.min(1, Math.max(0, animal.down + (night ? dt : -dt * 2)))

        const walking = animal.rest <= 0 && animal.down <= 0

        animal.walking = walking

        if (walking) {
          const x = animal.x + Math.sin(animal.turn) * animal.pace * dt
          const z = animal.z + Math.cos(animal.turn) * animal.pace * dt
          const stopped = Math.abs(x) > halfW - MARGIN || Math.abs(z) > halfD - MARGIN
            || blocked(x, z)

          if (stopped || random() < dt * 0.5) {
            animal.turn += stopped ? Math.PI * (0.6 + random() * 0.8) : (random() - 0.5) * 2
            animal.rest = random() < 0.6 ? 0.5 + random() * (animal.hen ? 3 : 9) : 0
          }
          else {
            animal.x = x
            animal.z = z
            animal.stride += dt * 9
          }
        }
        else {
          animal.rest -= dt
        }

        animal.y = animal.hen ? 0 : -LIES_LOW * animal.down

        if (animal.hen) {
          const peck = Math.max(0, Math.sin(seconds * PECK_RATE + animal.turn))

          animal.nod = walking ? 0 : peck * 0.5
        }
        else {
          animal.legs = animal.legs.map((_, index) => (walking
            ? legSwing(animal.stride * LEG_RATE, index, LEG_SWING)
            : (index < 2 ? FOLDED : -FOLDED) * animal.down))
          animal.neck += ((walking ? NECK_WALKING : animal.down > 0.5 ? NECK_LYING : NECK_GRAZING)
            - animal.neck)
            * Math.min(1, dt * 2)
        }
      }
    },
  }
}
