// @ts-check

import { createAvatar } from '../../../renderer/avatar.js'
import { clothWind, createCharacter, SITTING_DROP } from '../../../renderer/character/character.js'
import { encodeValue } from '../encode.mjs'

/** Length of a frame at 120 frames a second, at 60, and of one that ran long, in seconds. */
const FRAME = 1 / 120
const SLOW_FRAME = 1 / 60
const LONG_FRAME = 0.3

/**
 * What `Math.random` answers while a figure is made, so that the moment its idle sway
 * starts from (20 times this, in seconds) is the same every run.
 */
const IDLE_DRAW = 0.3

/** Speeds, in meters a second: still, a walk, a slow run, a run and a boosted flight. */
const STILL = 0
const WALK = 5
const JOG = 13.5
const RUN = 30
const BOOST = 1000

/**
 * The limbs of the figure by where they are in its body's list of children, which is
 * the order character.js adds them in: both legs, then both arms. In each pair the first
 * is on the figure's -x side.
 */
const LIMBS = ['hip0', 'hip1', 'shoulder0', 'shoulder1']

/** What the bend half-way down each limb is called, by the limb's name. */
const BENDS = { hip0: 'knee0', hip1: 'knee1', shoulder0: 'elbow0', shoulder1: 'elbow1' }

/** Which of the body's children is the cloak: after the four limbs and seven pieces. */
const CLOAK_CHILD = 11

/**
 * Sequences of frames to pose the figure through: each `[frames, dt, speed, pose, wind]`.
 * Between them they stand, set off, walk, run, stop, swim, fly and sit, in frames of
 * every length, in still air and in a gale.
 *
 * @type {Record<string, [number, number, number, string, number][]>}
 */
const SEQUENCES = {
  'standing, then a walk, a run and a stop': [
    [40, FRAME, STILL, 'ground', 0], [120, FRAME, WALK, 'ground', 0],
    [120, FRAME, RUN, 'ground', 0.4], [30, FRAME, JOG, 'ground', 0.4],
    [40, FRAME, STILL, 'ground', 0],
  ],
  'into the water and swimming': [
    [30, SLOW_FRAME, WALK, 'ground', 0.2], [90, SLOW_FRAME, WALK * 0.6, 'swimming', 0.2],
    [20, SLOW_FRAME, STILL, 'swimming', 0], [30, SLOW_FRAME, WALK, 'ground', 0],
  ],
  'taking off, a boosted flight and landing': [
    [20, FRAME, STILL, 'ground', 1], [60, FRAME, 50, 'flying', 1],
    [60, FRAME, BOOST, 'flying', 1], [40, FRAME, STILL, 'ground', 1],
  ],
  'sitting down and getting up': [
    [10, FRAME, STILL, 'ground', 0], [80, FRAME, STILL, 'sitting', 0.5],
    [20, FRAME, WALK, 'ground', 0],
  ],
  'sitting down on the ground and getting up': [
    [10, FRAME, STILL, 'ground', 0], [80, FRAME, STILL, 'sitting-on-ground', 0.5],
    [20, FRAME, WALK, 'ground', 0],
  ],
  'frames that ran long, and one of no length': [
    [6, LONG_FRAME, RUN, 'ground', 0.7], [1, 0, RUN, 'ground', 0.7],
    [6, LONG_FRAME, WALK, 'swimming', 0], [4, 1.5, STILL, 'flying', 0],
  ],
  // Each is taken through `frameLength`: as a frame of no length, which moves nothing.
  'frames of lengths no clock should give': [
    [10, FRAME, RUN, 'ground', 0.7], [2, NaN, RUN, 'ground', 0.7], [2, Infinity, RUN, 'ground', 0.7],
    [2, -Infinity, WALK, 'swimming', 0], [2, -FRAME, WALK, 'swimming', 0],
    [4, FRAME, WALK, 'swimming', 0],
  ],
}

/**
 * Seats and builds to sit figures at: `[seat, height]`, the seat's height in meters
 * (the ground itself, a stool, a bench, a bed) and the figure's height as a share of the
 * usual, from the shortest townsfolk to the tallest and with a height left out.
 *
 * @type {[number, number | undefined][]}
 */
const SEATS = [
  [0, undefined], [0, 1], [0.45, 1], [0.45, 0.86], [0.45, 1.06], [0.62, 0.9],
  [12.5, 1], [-3.25, 1.02], [0.3, 0.5],
]

/**
 * Describes one mesh of the figure: what it hangs from, its shape, where it is and what
 * it is made of.
 *
 * @param {any} mesh - The mesh.
 * @param {string} joint - The name of what it hangs from.
 * @returns {object} The description.
 */
function describe(mesh, joint) {
  const { type, parameters } = mesh.geometry
  const size = {
    CapsuleGeometry: () => [
      parameters.radius, parameters.height, parameters.capSegments, parameters.radialSegments,
    ],
    CylinderGeometry: () => [
      parameters.radiusTop, parameters.radiusBottom, parameters.height,
      parameters.radialSegments,
    ],
    SphereGeometry: () => [
      parameters.radius, parameters.widthSegments, parameters.heightSegments,
      parameters.thetaLength,
    ],
    BoxGeometry: () => [parameters.width, parameters.height, parameters.depth],
    ConeGeometry: () => [parameters.radius, parameters.height, parameters.radialSegments],
  }[/** @type {'BoxGeometry'} */ (type)]()

  return {
    joint,
    shape: type.replace('Geometry', ''),
    size,
    position: mesh.position.toArray(),
    turnY: mesh.rotation.y,
    color: mesh.material.color.getHexString(),
    roughness: mesh.material.roughness,
  }
}

/**
 * Makes a figure whose idle sway starts at a known moment.
 *
 * @template T
 * @param {() => T} make - Makes the figure.
 * @returns {T} What it made.
 */
function withKnownIdle(make) {
  const random = Math.random

  Math.random = () => IDLE_DRAW

  try {
    return make()
  }
  finally {
    Math.random = random
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/character/character.js',
  tracked: true,
  build() {
    // The avatar is the traveller's figure with a satchel and a lantern at its belt, and
    // is made without a world to stand in: the three things it reads when made are here.
    const manifest = { tileSizeMeters: 10, speedClasses: [], seaLevel: 0 }
    const avatar = withKnownIdle(() => createAvatar(
      /** @type {any} */ ({ manifest }),
      /** @type {any} */ (null),
      /** @type {any} */ ({ groundAt: () => 0 }),
      { x: 0, y: 0 },
      /** @type {any} */ ({ riseAt: () => 0 }),
    ))
    const body = /** @type {any} */ (avatar.mesh.children[0])
    const joints = [{ name: 'body', parent: '', pivot: body.position.toArray() }]
    const parts = []

    for (const [index, child] of body.children.entries()) {
      if (index < LIMBS.length) {
        const [upper, bend] = child.children
        const name = LIMBS[index]

        joints.push({ name, parent: 'body', pivot: child.position.toArray() })
        joints.push({ name: BENDS[name], parent: name, pivot: bend.position.toArray() })
        parts.push(describe(upper, name))
        parts.push(...bend.children.map((/** @type {any} */ mesh) => describe(mesh, BENDS[name])))
      }
      else if (index === CLOAK_CHILD) {
        // The cloak swings about its own middle, so it is a joint with its mesh at it.
        joints.push({ name: 'cloak', parent: 'body', pivot: child.position.toArray() })
        parts.push({ ...describe(child, 'cloak'), position: [0, 0, 0] })
      }
      else {
        parts.push(describe(child, 'body'))
      }
    }

    const now = performance.now
    /** @type {Record<string, import('../table.mjs').FixtureCase[]>} */
    const groups = {
      joints: joints.map((joint, index) => ({ args: [index], result: encodeValue(joint) })),
      parts: parts.map((part, index) => ({ args: [index], result: encodeValue(part) })),
    }

    // A figure moves by the frames' lengths alone. Reading the clock while posing one
    // stops the run, so nothing here can come to depend on when it was run.
    performance.now = () => {
      throw new Error('a figure read the clock while it was posed')
    }

    try {
      for (const [name, stretches] of Object.entries(SEQUENCES)) {
        const character = withKnownIdle(() => createCharacter())
        const figure = /** @type {any} */ (character.group.children[0])
        const cases = []

        for (const [frames, dt, speed, pose, wind] of stretches) {
          for (let frame = 0; frame < frames; frame++) {
            clothWind.value = wind
            character.animate(dt, speed, /** @type {any} */ (pose))
            cases.push({
              args: /** @type {unknown[]} */ (encodeValue([dt, speed, pose, wind])),
              result: encodeValue({
                bodyLean: figure.rotation.x,
                bodySway: figure.rotation.z,
                bodyLift: figure.position.y,
                legs: [0, 1].map((leg) => {
                  const hip = figure.children[leg]

                  return [hip.rotation.x, hip.children[1].rotation.x]
                }),
                arms: [2, 3].map((arm) => {
                  const shoulder = figure.children[arm]

                  return [shoulder.rotation.x, shoulder.rotation.z, shoulder.children[1].rotation.x]
                }),
                cloak: figure.children[CLOAK_CHILD].rotation.x,
              }),
            })
          }
        }

        groups[`pose: ${name}`] = cases
      }
    }
    finally {
      performance.now = now
      clothWind.value = 0
    }

    groups['seated at'] = SEATS.map(([seat, height]) => ({
      args: /** @type {unknown[]} */ (encodeValue([seat, height ?? null])),
      result: encodeValue(createCharacter(height === undefined ? {} : { height }).seatedAt(seat)),
    }))

    return {
      constants: { IDLE_START: IDLE_DRAW * 20, SITTING_DROP },
      groups,
    }
  },
}
