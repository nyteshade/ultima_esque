// @ts-check

import { createWorldSampler } from '../../shared/world-sampler.mjs'
import { wrapCoord } from '../../shared/wrap.mjs'
import { createAvatar } from '../../renderer/avatar.js'
import { createCollision } from '../../renderer/collision.js'
import { frameLength } from '../../renderer/frame-step.js'
import { createSea } from '../../renderer/sea.js'
import { encodeValue } from './encode.mjs'

/**
 * One stretch of a scripted walk: the same keys held for a number of frames.
 *
 * @typedef {object} Leg
 * @property {number} steps - How many frames the stretch lasts.
 * @property {number} dt - Length of each frame, in seconds. Fixed, never measured.
 * @property {[number, number]} [intent] - Movement keys: right and forward, each -1 to 1.
 *   Left out, nothing is held.
 * @property {boolean} [running] - True while Shift is held.
 * @property {number} [yaw] - The camera's orbit angle, in radians, which "forward" is
 *   measured from. Left out, 0: forward is north.
 * @property {number} [depth] - 1 to dive, -1 to rise, otherwise 0.
 * @property {'takeOff' | 'land'} [command] - A key pressed once, before the stretch's
 *   first frame.
 */

/**
 * A scripted walk.
 *
 * @typedef {object} WalkScript
 * @property {string} name - What the walk is, in a few words. Names its group.
 * @property {[number, number]} start - Where the avatar is set down, in tiles.
 * @property {boolean} exact - True when every yaw is 0, so the direction of travel has
 *   no sine or cosine in it that is not exactly 0 or 1 and the positions can be compared
 *   bit for bit. False when the camera turns: then positions go through `Math.sin` and
 *   `Math.cos` and are compared within the one tolerance.
 * @property {Leg[]} legs - The stretches, in order.
 * @property {number} [tide] - How far the tide stands above mean sea level throughout the
 *   walk, in meters. Left out, `TIDE`. The sea's clock starts at 0 and runs on by each
 *   frame's length, as `frameLength` takes it, before the frame, so the swell moves under the walk.
 * @property {(end: import('../../renderer/avatar.js').AvatarState, seen: Set<string>) =>
 *   boolean} proves - Whether the walk did what it is for, given how it ended and every
 *   notice and state it passed through (`swimming`, `submerged`, `flying`, and each
 *   notice's text). The run stops if it did not.
 */

/**
 * The tide of a walk that names none, in meters above mean sea level: most of the way to
 * high water (0.14), so that a walk which took mean sea level for the sea's surface would
 * float, wade and stand on ice a hand lower than it should.
 */
const TIDE = 0.1

/**
 * Walks every script with the JavaScript avatar and collision, and records each frame.
 *
 * Each walk becomes three groups. `<name>` holds one case a frame: what was held, and the
 * avatar's state after it without its heading and its height. `<name>: heading` holds the
 * heading after each frame, which goes through `Math.atan2`, and `<name>: altitude` the
 * height of its feet, which follows the sea's surface through `Math.sin`: those two are
 * always compared within the one tolerance.
 *
 * @param {import('../../shared/world-loader.mjs').World} world - The world to walk in.
 * The run stops if any number of the avatar's state is ever not finite: no frame, of
 * whatever length, may leave the avatar's speed or place something that is not a number.
 *
 * @param {WalkScript[]} scripts - The walks.
 * @returns {import('./fixture-source.mjs').FixtureBody} The groups, and a `walks` entry
 *   listing each walk's name, start, number of frames, its tide, whether it is exact, and
 *   the tile it ends on.
 */
export function runWalks(world, scripts) {
  const sampler = createWorldSampler(world)
  const sea = createSea(world.manifest)
  const collision = createCollision(world, sampler, sea)
  const { widthTiles, heightTiles } = world.manifest
  /** @type {Record<string, import('./table.mjs').FixtureCase[]>} */
  const groups = {}
  const walks = scripts.map((script) => {
    const [x, y] = script.start

    sea.seconds = 0
    sea.tide = script.tide ?? TIDE

    const avatar = createAvatar(world, sampler, collision, { x, y }, sea)
    const frames = []
    const headings = []
    const altitudes = []
    const seen = new Set()

    for (const leg of script.legs) {
      const { steps, dt, intent = [0, 0], running = false, yaw = 0, depth = 0 } = leg

      for (let step = 0; step < steps; step++) {
        const command = step === 0 ? leg.command ?? '' : ''

        if (command) {
          avatar[command]()
        }

        sea.seconds += frameLength(dt)
        avatar.update(dt, { x: intent[0], y: intent[1] }, running, yaw, depth)

        const { heading, altitude, ...state } = avatar.state

        for (const flag of /** @type {const} */ (['swimming', 'submerged', 'flying'])) {
          if (state[flag]) {
            seen.add(flag)
          }
        }

        seen.add(state.notice)

        const strays = Object.entries({ ...state, altitude }).filter(([, value]) =>
          typeof value === 'number' && !Number.isFinite(value))

        if (strays.length > 0) {
          const found = Object.fromEntries(strays.map(([key, value]) => [key, String(value)]))

          throw new Error(`the walk "${script.name}" left the numbers at frame ${frames.length}: `
            + JSON.stringify(found))
        }
        headings.push({ args: [frames.length], result: encodeValue(heading) })
        altitudes.push({ args: [frames.length], result: encodeValue(altitude) })
        frames.push({
          args: /** @type {unknown[]} */ (
            encodeValue([dt, ...intent, running, yaw, depth, command])
          ),
          result: encodeValue(state),
        })
      }
    }

    if (!script.proves(avatar.state, seen)) {
      throw new Error(`the walk "${script.name}" did not do what it is for: it ended at `
        + `${JSON.stringify(avatar.state)} having seen ${[...seen].join(', ')}`)
    }

    groups[script.name] = frames
    groups[`${script.name}: heading`] = headings
    groups[`${script.name}: altitude`] = altitudes

    return {
      name: script.name,
      start: script.start,
      frames: frames.length,
      tide: sea.tide,
      exact: script.exact,
      finalTile: [
        Math.floor(wrapCoord(avatar.state.x, widthTiles)),
        Math.floor(wrapCoord(avatar.state.y, heightTiles)),
      ],
    }
  })

  return { walks: encodeValue(walks), groups }
}
