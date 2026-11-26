// @ts-check

import { ZOOM_PRESETS } from './camera.js'
import { smallTalk } from './interiors/small-talk.js'
import {
  actionFor, createDoubleTap, createSpeech, SKIP_HOURS, spokenTo, workingDaylight,
} from './key-bindings.js'

/**
 * Connects the keyboard to everything a key can do.
 *
 * - 1, 2, 3: near, middle and far zoom.
 * - Space twice: fly. Ctrl: land.
 * - E: go through the door or entrance at hand, or speak to whoever is near.
 * - F: first or third person. T: next weather. G: two hours on. M: mute. H: hide or show
 *   the text on screen.
 *
 * It also holds what was last said to the avatar, since E is what makes people speak.
 *
 * @param {object} parts
 * @param {import('./input.js').Input} parts.input - Key presses.
 * @param {import('./camera.js').CameraRig} parts.rig - The camera.
 * @param {import('./avatar.js').Avatar} parts.avatar - The avatar.
 * @param {ReturnType<typeof import('./atmosphere.js').createAtmosphere>} parts.atmosphere -
 *   The sky, clock and weather.
 * @param {ReturnType<typeof import('./audio/soundscape.js').createSoundscape>} parts.sound -
 *   The soundscape.
 * @param {import('./places.js').Places} parts.places - Where the avatar is.
 * @param {ReturnType<typeof import('./outdoor-life.js').createOutdoorLife>} parts.life -
 *   The life of the open world, for travellers to speak to.
 * @param {ReturnType<typeof import('./bystanders.js').createBystanders>} parts.bystanders -
 *   The people at work about the open world, to speak to.
 * @param {() => number} [parts.now] - Gives the time, in milliseconds. The page's clock
 *   unless another is given.
 * @returns {{ tick: (dt: number) => void, speech: () => string }} `tick` lets time pass.
 *   `speech` is what someone has just said, in quotation marks, or an empty string once it
 *   has been on screen long enough.
 */
export function bindKeys({
  input, rig, avatar, atmosphere, sound, places, life, bystanders, now = () => performance.now(),
}) {
  const doubleTap = createDoubleTap()
  const speech = createSpeech()
  /** What each action does. Which key asks for which is `BINDINGS` in key-bindings.js. */
  const actions = /** @type {Record<string, () => void>} */ ({
    'zoom-near': () => rig.setViewWidth(ZOOM_PRESETS.near),
    'zoom-middle': () => rig.setViewWidth(ZOOM_PRESETS.middle),
    'zoom-far': () => rig.setViewWidth(ZOOM_PRESETS.far),
    'tap': () => {
      if (doubleTap(now())) {
        avatar.takeOff()
      }
    },
    'land': () => avatar.land(),
    'next-weather': () => atmosphere.weather.next(),
    'skip-hours': () => atmosphere.daylight.skip(SKIP_HOURS),
    'mute': () => sound.toggleMute(),
    'hide-text': () => {
      // Clear the screen of everything but the picture, and bring it back.
      for (const id of ['hud', 'help']) {
        const panel = document.getElementById(id)

        if (panel) {
          panel.hidden = !panel.hidden
        }
      }
    },
    'first-person': () => {
      rig.toggleFirstPerson()
      avatar.mesh.visible = !rig.firstPerson()
    },
    'use': () => {
      const { air } = atmosphere
      const met = spokenTo({
        inside: Boolean(places.current()),
        flying: avatar.state.flying,
        doorway: Boolean(places.doorway()),
        traveller: life.travellerNear(avatar.state.x, avatar.state.y),
        bystander: () => bystanders(
          avatar.state.x,
          avatar.state.y,
          workingDaylight(air.conditions.fall, air.light.day),
        ),
      })

      speech.say(met ? smallTalk(met.who, air, met.trade) : places.use(air))
    },
  })

  input.onKey((code) => {
    const action = actionFor(code)

    if (action) {
      actions[action]()
    }
  })

  return { tick: speech.tick, speech: speech.speech }
}
