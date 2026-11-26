// @ts-check

import {
  BIRD_LEVEL, BIRD_WAIT, BIRD_WAIT_RANGE, BIRDS_EARLIER, BIRDS_FROM_DAY,
  BIRDS_HUSHED_BY_RAIN, CALLS_FROM_LIFE, CHORUS_LOUDER, CHORUS_OFTENER, CRACKLE,
  CRACKLE_LEVEL, CRACKLE_WAIT, CRACKLE_WAIT_RANGE, createSoundEvents, CRICKET_LEVEL,
  FASTEST_STRIDES, FIRST_CALL_SECONDS, FIRST_CRACKLE_SECONDS, FROG_LEVEL, FROG_SHARE,
  METERS_PER_STRIDE, NIGHT_WAIT, NIGHT_WAIT_RANGE, NO_CALL_SECONDS, STEPS, STEPS_FROM_SPEED,
  STEPS_PER_STRIDE,
} from '../../../renderer/audio/soundscape-events.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { between } from '../inputs.mjs'
import { scriptedDraws } from '../scripted-draws.mjs'

/** @typedef {import('../../../renderer/audio/soundscape.js').Scene} Scene */

/** Frames in each long run, and how many frames a scene lasts before the next is drawn. */
const FRAMES = 3600
const SCENE_FRAMES = 120

/** Frame lengths a long run mixes, in seconds; none is taken as longer than 0.1. */
const FRAME_LENGTHS = [1 / 120, 1 / 60, 1 / 30, 0.1, 0]

/**
 * Frame lengths of the run a stalled page would give: none, long ones (each taken as the
 * longest step), and those no clock gives, backward, endless and not a number (each
 * taken as no length).
 */
const ROUGH_LENGTHS = [0, 0.016, 0.1, 2, 5, 60, 1e-9, -1, Infinity, NaN]

/** The surfaces underfoot, and levels of life from full to under what any call needs. */
const SURFACES = /** @type {Scene['surface'][]} */ (Object.keys(STEPS))
const LIVES = [1, 0.7, 0.6, 0.5, 0.3, 0.1, 0.04]

/** One draw that is plenty for any single frame: a step, five whistles and a crackle. */
const DRAWS_A_FRAME = 32

/**
 * @param {Partial<Scene>} parts - What differs from a walk over a meadow at noon.
 * @returns {Scene} The scene.
 */
const scene = (parts) => ({
  speed: 3, onFoot: true, surface: 'grass', rain: 0, wind: 0.2, surf: 0, underwater: false,
  sheltered: false, day: 1, life: 0.6, fire: 0, frogs: false, chorus: 0, ...parts,
})

/**
 * The kinds of long run: what a scene is in each, drawn from the run's script.
 *
 * @type {Record<string, (script: () => number) => Scene>}
 */
const KINDS = {
  'a walk by day': (script) => scene({
    speed: between(script, 0, 8), onFoot: script() < 0.9,
    surface: SURFACES[Math.floor(script() * SURFACES.length)], rain: script() < 0.5 ? 0 : script(),
    life: LIVES[Math.floor(script() * LIVES.length)], chorus: script() < 0.5 ? undefined : 0,
    frogs: undefined,
  }),
  'a night in the marsh': (script) => scene({
    speed: between(script, 0, 4), surface: script() < 0.5 ? 'water' : 'dirt', day: 0,
    life: script() < 0.8 ? 0.7 : 0.5,
    frogs: script() < 0.7 ? true : script() < 0.5 ? false : undefined,
    fire: script() < 0.3 ? script() : 0,
  }),
  'first light': (script) => scene({
    speed: between(script, 0, 2), day: between(script, 0.1, 0.7), chorus: script(),
    life: LIVES[Math.floor(script() * 4)], rain: script() < 0.7 ? 0 : script(),
    frogs: script() < 0.3,
  }),
  'in and out of doors and of the sea': (script) => scene({
    speed: between(script, 0, 5), surface: script() < 0.5 ? 'wood' : 'stone',
    sheltered: script() < 0.5, underwater: script() < 0.25, day: script() < 0.5 ? 1 : 0,
    fire: script() < 0.7 ? 0.8 : 0, life: script() < 0.5 ? 0.4 : 0,
  }),
}

/**
 * Plays a script of frames and records every sound that starts.
 *
 * @param {number} seed - Seed of the sounds' own draws.
 * @param {Scene[]} scenes - The scenes the frames name.
 * @param {[number, number][]} frames - Each frame's length, in seconds, and its scene.
 * @returns {import('../table.mjs').FixtureCase} The script, and for each frame in which
 *   a sound started its number, the sounds and where the timing then stood as `[stride,
 *   nextCall, nextCrackle]`; with where it stood at the end and the draw that follows
 *   the last taken.
 */
function played(seed, scenes, frames) {
  const random = mulberry32(seed)
  const events = createSoundEvents(random)
  const timers = () => Object.values(events.timers())
  const heard = frames.flatMap(([dt, at], frame) => {
    const sounds = events.update(dt, scenes[at])

    return sounds.length > 0 ? [[frame, sounds, timers()]] : []
  })

  return {
    args: /** @type {unknown[]} */ (encodeValue([seed, scenes, frames])),
    result: encodeValue({ heard, timers: timers(), next: random() }),
  }
}

/**
 * @param {number} seed - Seed of the run.
 * @param {(script: () => number) => Scene} draw - Draws one scene of the run's kind.
 * @param {number[]} lengths - The frame lengths the run mixes, in seconds.
 * @param {number} count - How many frames.
 * @returns {import('../table.mjs').FixtureCase} The run.
 */
function run(seed, draw, lengths, count) {
  const script = mulberry32(seed + 5000)
  const scenes = Array.from({ length: Math.ceil(count / SCENE_FRAMES) }, () => draw(script))
  const frames = Array.from({ length: count }, (_, frame) => /** @type {[number, number]} */ (
    [lengths[Math.floor(script() * lengths.length)], Math.floor(frame / SCENE_FRAMES)]))

  return played(seed, scenes, frames)
}

/**
 * A few frames from the start, with the draws written out, to sit a frame on each
 * threshold of the rule and a hair to either side.
 *
 * @param {[number, Partial<Scene>][]} frames - Each frame's length and what its scene
 *   differs in from a walk over a meadow at noon.
 * @param {number} [firstDraw] - The first draw, where a case turns on it.
 * @returns {import('../table.mjs').FixtureCase} What sounded in each frame and where
 *   the timing stood after it as `[stride, nextCall, nextCrackle]`, and how many draws
 *   were taken in all.
 */
function opening(frames, firstDraw = 0.3) {
  const fill = mulberry32(1269)
  const draws = [firstDraw, ...Array.from({ length: DRAWS_A_FRAME * frames.length }, fill)]
  const source = scriptedDraws(draws)
  const events = createSoundEvents(source.random)
  const script = frames.map(([dt, parts]) => /** @type {[number, Scene]} */ ([dt, scene(parts)]))
  const timers = /** @type {number[][]} */ ([])
  const sounds = script.map(([dt, at]) => {
    const started = events.update(dt, at)

    timers.push(Object.values(events.timers()))

    return started
  })

  return {
    args: /** @type {unknown[]} */ (encodeValue([script, draws])),
    result: encodeValue({ sounds, timers, taken: source.taken() }),
  }
}

/** A scene nobody is walking in, so only the calls and the fire sound. */
const still = { speed: 0 }
const night = { speed: 0, day: 0 }

/**
 * Frame lengths under the longest step that add up exactly, in seconds: a sixteenth, and
 * a thirty-second for the fastest walk, five of which are exactly one step.
 */
const SIXTEENTH = 1 / 16
const THIRTY_SECOND = 1 / 32

/**
 * Frames that add up to a stretch of time, since no one frame is taken as longer than the
 * longest step: as many whole frames as fit, then one of what is left.
 *
 * @param {number} seconds - How long the stretch is, in seconds.
 * @param {Partial<Scene>} parts - What its scene differs in from a walk over a meadow.
 * @param {number} [frame] - Each whole frame's length, in seconds.
 * @returns {[number, Partial<Scene>][]} The frames.
 */
function spell(seconds, parts, frame = SIXTEENTH) {
  const whole = Math.floor(seconds / frame)
  const left = seconds - whole * frame
  /** @type {[number, Partial<Scene>][]} */
  const frames = Array.from({ length: whole }, () => [frame, parts])

  return left > 0 ? [...frames, [left, parts]] : frames
}

/** The cases of the opening frames, each named for the threshold it sits on. */
const OPENINGS = [
  // Footsteps start above 0.3 meters per second, and a stride is whole at exactly 1.
  opening([...spell(3, { speed: 0.3, life: 0 })]),
  opening([...spell(3, { speed: 0.30000000000000004, life: 0 })]),
  opening([...spell(0.5, { speed: 1.5 })]),
  opening([...spell(0.49999999999999994, { speed: 1.5 })]),
  opening([...spell(0.5, { speed: 1.5, onFoot: false })]),
  // However fast the avatar goes there are no more than 3.2 strides a second.
  opening([...spell(0.15625, { speed: 6 }, THIRTY_SECOND)]),
  opening([...spell(0.15625, { speed: 4.7 }, THIRTY_SECOND)]),
  opening([...spell(0.15625, { speed: Infinity }, THIRTY_SECOND),
    ...spell(0.15625, { speed: Infinity }, THIRTY_SECOND)]),
  opening([...spell(0.1, { speed: NaN }), ...spell(1, { speed: NaN })]),
  ...SURFACES.map((surface) => opening([...spell(0.5, { speed: 2, surface })])),
  // A long frame is taken as the longest step, which is 0.64 of a step at the fastest
  // walk: no foot falls in it, and none is owed in the frames after.
  opening([[5, { speed: 6, life: 0 }], [0, { speed: 6, life: 0 }], [0, { speed: 6, life: 0 }],
    [0.1, { speed: 6, life: 0 }], [0.1, { speed: 6, life: 0 }]]),
  // The first call may come two seconds in, and no sooner.
  opening([...spell(2, still)]),
  opening([...spell(1.9999999999999998, still), ...spell(1e-15, still)]),
  opening([...spell(1, still), ...spell(1, still)]),
  // Nothing calls where there is no life to speak of, under a roof or under water, and
  // the next look is a second later.
  opening([
    ...spell(2, { ...still, life: 0.05 }), ...spell(0.9999999999999999, still),
    ...spell(1e-15, still),
  ]),
  opening([...spell(2, { ...still, life: 0.05000000000000001 })]),
  opening([...spell(2, { ...still, sheltered: true }), ...spell(0.5, still), ...spell(0.5, still)]),
  opening([...spell(2, { ...still, underwater: true }), ...spell(1, still)]),
  opening([...spell(2, { ...still, life: NaN }), ...spell(1, still)]),
  // Birds sing in more than half daylight, and from three tenths less in the chorus.
  opening([...spell(2, { ...still, day: 0.5 })]),
  opening([...spell(2, { ...still, day: 0.5000000000000001 })]),
  opening([...spell(2, { ...still, day: 0.2, chorus: 1 })]),
  opening([...spell(2, { ...still, day: 0.20000000000000004, chorus: 1 })]),
  opening([...spell(2, { ...still, day: 0.4, chorus: undefined })]),
  opening([...spell(2, { ...still, day: 0.6, chorus: undefined, rain: 1 })]),
  opening([...spell(2, { ...still, day: NaN })]),
  opening([...spell(2, { ...still, chorus: NaN })]),
  // In the marsh six calls in ten are frogs; elsewhere no draw is spent on asking.
  opening([...spell(2, { ...night, frogs: true })], 0.5999999999999999),
  opening([...spell(2, { ...night, frogs: true })], 0.6),
  opening([...spell(2, { ...night, frogs: true })], 0),
  opening([...spell(2, { ...night, frogs: false })], 0),
  opening([...spell(2, { ...night, frogs: undefined })], 0.1),
  // A fire crackles from three tenths of a second in, and only while it burns.
  opening([...spell(0.3, { ...still, fire: 0.5 })]),
  opening([
    ...spell(0.29999999999999993, { ...still, fire: 0.5 }),
    ...spell(1e-15, { ...still, fire: 0.5 }),
  ]),
  opening([...spell(0.3, { ...still, fire: 0 }), ...spell(0, { ...still, fire: 1 })]),
  opening([...spell(0.3, { ...still, fire: -0.5 }), ...spell(0.3, { ...still, fire: NaN })]),
  opening([...spell(0.3, { ...still, fire: 1 }), ...spell(0.03, { ...still, fire: 1 }),
    ...spell(0.3, { ...still, fire: 1 }), ...spell(0.33, { ...still, fire: 1 })], 0),
  // Everything at once, and a clock that has stopped, run backwards or broken: each of
  // those is a frame of no length, and a frame of whole seconds is the longest step.
  opening([
    ...spell(2, { speed: 6, fire: 1 }),
    ...spell(2, { speed: 6, fire: 1, day: 0, frogs: true }),
  ]),
  // A foot falls every sixteen frames at this walk, the first call comes in the
  // thirty-second and the fire, lit in that frame, crackles at once: three in one frame.
  opening([
    ...spell(2 - SIXTEENTH, { speed: 0.75, fire: 0 }), [SIXTEENTH, { speed: 0.75, fire: 1 }],
  ]),
  opening([[0, {}], [0, {}], [-1, {}], [-Infinity, {}], [3, {}]]),
  opening([
    [NaN, { fire: 1 }], [1, { fire: 1 }], [5, { fire: 1 }], ...spell(0.5, { fire: 1 }),
  ]),
  opening([
    [Infinity, { fire: 1 }], [1, { fire: 1 }], [5, { fire: 1 }], ...spell(0.5, { fire: 1 }),
  ]),
]

/**
 * @param {string} kind - A kind of sound.
 * @returns {(answer: any) => number} How many of that kind a long run played.
 */
const count = (kind) => (answer) => answer.heard.reduce(
  (/** @type {number} */ sum, /** @type {any} */ [, sounds]) =>
    sum + sounds.filter((/** @type {any} */ sound) => sound.kind === `str:${kind}`).length, 0)

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/audio/soundscape-events.js',
  tracked: true,
  build() {
    const runs = [
      ...Object.values(KINDS).map((draw, index) => run(1261 + index, draw, FRAME_LENGTHS, FRAMES)),
      run(1266, KINDS['a walk by day'], ROUGH_LENGTHS, 1200),
      run(1267, KINDS['a night in the marsh'], ROUGH_LENGTHS, 1200),
    ]
    const total = (/** @type {string} */ kind) =>
      runs.reduce((sum, entry) => sum + count(kind)(entry.result), 0)
    const stepsOn = (/** @type {string} */ surface) => runs.flatMap((entry) => {
      const [, scenes, frames] = /** @type {any[]} */ (entry.args)
      const heard = /** @type {any} */ (entry.result).heard

      return heard.filter((/** @type {any} */ [frame, sounds]) =>
        scenes[frames[frame][1]].surface === `str:${surface}`
        && sounds.some((/** @type {any} */ sound) => sound.kind === 'str:step'))
    }).length

    for (const [kind, fewest] of Object.entries(
      { step: 300, bird: 60, cricket: 60, frog: 60, crackle: 200 })) {
      if (total(kind) < fewest) {
        throw new Error(`sound events: ${total(kind)} of kind ${kind}, and it needs ${fewest}`)
      }
    }

    for (const surface of SURFACES) {
      if (stepsOn(surface) < 5) {
        throw new Error(`sound events: ${stepsOn(surface)} steps on ${surface}, and it needs 5`)
      }
    }

    return {
      constants: encodeValue({
        STEPS, STEPS_FROM_SPEED, METERS_PER_STRIDE, FASTEST_STRIDES, STEPS_PER_STRIDE,
        FIRST_CALL_SECONDS, NO_CALL_SECONDS, CALLS_FROM_LIFE, BIRDS_FROM_DAY, BIRDS_EARLIER,
        BIRD_LEVEL, BIRDS_HUSHED_BY_RAIN, CHORUS_LOUDER, BIRD_WAIT, BIRD_WAIT_RANGE,
        CHORUS_OFTENER, FROG_SHARE, FROG_LEVEL, CRICKET_LEVEL, NIGHT_WAIT, NIGHT_WAIT_RANGE,
        FIRST_CRACKLE_SECONDS, CRACKLE, CRACKLE_LEVEL, CRACKLE_WAIT, CRACKLE_WAIT_RANGE,
      }),
      surfaces: encodeValue(SURFACES),
      groups: {
        runs,
        openings: covering('openings', OPENINGS, {
          'a foot falls': [12, (answer) => answer.sounds.some((/** @type {any[]} */ frame) =>
            frame.some((sound) => sound.kind === 'str:step'))],
          'nothing sounds at all': [5, (answer) =>
            answer.sounds.every((/** @type {any[]} */ frame) => frame.length === 0)],
          'a bird calls': [6, (answer) => answer.sounds.some((/** @type {any[]} */ frame) =>
            frame.some((sound) => sound.kind === 'str:bird'))],
          'a frog croaks': [2, (answer) => answer.sounds.some((/** @type {any[]} */ frame) =>
            frame.some((sound) => sound.kind === 'str:frog'))],
          'a cricket chirps': [5, (answer) => answer.sounds.some((/** @type {any[]} */ frame) =>
            frame.some((sound) => sound.kind === 'str:cricket'))],
          'the fire crackles': [5, (answer) => answer.sounds.some((/** @type {any[]} */ frame) =>
            frame.some((sound) => sound.kind === 'str:crackle'))],
          'three sounds start in one frame': [1, (answer) =>
            answer.sounds.some((/** @type {any[]} */ frame) => frame.length === 3)],
        }),
      },
    }
  },
}
