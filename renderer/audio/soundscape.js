// @ts-check

import { createNoiseBuffer, noiseLayer, playBurst } from './noise.js'
import { createSoundEvents } from './soundscape-events.js'
import {
  gustSwing, gustTune, layerLevels, LAYERS, MASTER_LEVEL, METER_SAMPLES, meterLevel,
  MUTE_EASE_SECONDS, seaSwell, weatherShare,
} from './soundscape-levels.js'
import {
  THUNDER_ATTACK_SECONDS, THUNDER_CLOSE_SECONDS, THUNDER_END_LEVEL, THUNDER_FADE_SECONDS,
  THUNDER_FILTER, THUNDER_FROM, THUNDER_RATE, THUNDER_SECONDS, THUNDER_TO, thunderLevel,
  thunderPlan,
} from './thunder-roll.js'
import { playBirdCall, playCricketChirp, playFrogCroak } from './wildlife.js'

// The audio device's side of the soundscape: it builds the Web Audio nodes and hands
// them figures. Which sounds play, when and how loud is worked out by the plain rule
// modules beside this one (`soundscape-levels.js`, `soundscape-events.js`,
// `thunder-roll.js`, `noise-plan.js`, `wildlife-calls.js`), which are tested without a
// device.

/**
 * @typedef {object} Scene
 * @property {number} speed - How fast the avatar is moving, in meters per second.
 * @property {boolean} onFoot - True while the avatar is walking, not flying.
 * @property {'grass' | 'dirt' | 'sand' | 'snow' | 'stone' | 'wood' | 'water'} surface -
 *   What is underfoot.
 * @property {number} rain - How hard it is raining, 0–1.
 * @property {number} wind - How windy it is where the listener is, 0–1.
 * @property {number} surf - How close the sea is, 0–1.
 * @property {boolean} underwater - True while the listener is under the sea.
 * @property {boolean} sheltered - True under a roof or underground.
 * @property {number} day - How much daylight there is, 0–1.
 * @property {number} life - How much birdsong and insect noise the place has, 0–1.
 * @property {number} fire - How much fire is burning nearby, 0–1.
 * @property {boolean} [frogs] - True in marshy country, where frogs call after dark.
 * @property {number} [chorus] - How much of the dawn chorus is on, 0–1.
 */

/**
 * Creates the soundscape. Everything is generated, with no sound files: wind, rain, surf
 * and the muffled rush of being under water are filtered noise that swells and fades
 * with the scene, and footsteps, bird calls, crickets and fire crackle are short sounds
 * fired at the right moments.
 *
 * Browsers only allow sound after the player has pressed a key or clicked, so it stays
 * silent until `wake` is called from one of those.
 *
 * @param {boolean} [startMuted] - True to begin muted.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1, which
 *   every chance in the soundscape is drawn from.
 * @returns {{ wake: () => void, toggleMute: () => boolean,
 *   update: (dt: number, scene: Scene) => void, running: () => boolean,
 *   level: () => number, thunder: (delay: number) => void }} `update` is
 *   called every frame. `toggleMute` returns whether sound is now muted. `level` is how
 *   loud the mix is right now, as a root-mean-square amplitude, measured before the mute
 *   so it reads true even when muted. `thunder` rolls thunder after a delay in seconds,
 *   as loud as a strike that far off is where the listener was at the last `update`.
 */
export function createSoundscape(startMuted = false, random = Math.random) {
  /** @type {AudioContext | null} */
  let context = null
  /** @type {GainNode | null} */
  let master = null
  /** @type {GainNode | null} */
  let mix = null
  /** @type {AnalyserNode | null} */
  let meter = null
  /** @type {AudioBuffer | null} */
  let noise = null
  /** @type {Record<string, ReturnType<typeof noiseLayer>>} */
  const layers = {}
  let muted = startMuted
  const events = createSoundEvents(random)
  // How much of the weather's sound reached the listener at the last update: all of it
  // until there has been one.
  let weather = 1

  return {
    running: () => context?.state === 'running',
    level: () => {
      if (!meter) {
        return 0
      }

      const wave = new Float32Array(meter.fftSize)

      meter.getFloatTimeDomainData(wave)

      return meterLevel(wave)
    },
    wake: () => {
      if (context) {
        context.resume()

        return
      }

      context = new AudioContext()
      master = context.createGain()
      master.gain.value = muted ? 0 : MASTER_LEVEL
      master.connect(context.destination)

      // Everything is mixed here first and the mute comes after, so how loud the mix is
      // can be measured even while nothing is being let out to the speakers.
      mix = context.createGain()
      meter = context.createAnalyser()
      meter.fftSize = METER_SAMPLES
      mix.connect(meter)
      mix.connect(master)
      noise = createNoiseBuffer(context, random)

      // Started in the order `LAYERS` lists them: each takes one draw for its speed.
      for (const [name, { type, frequency, q }] of Object.entries(LAYERS)) {
        layers[name] = noiseLayer(
          context, noise, mix, /** @type {BiquadFilterType} */ (type), frequency, q, random)
      }
    },
    thunder: (delay) => {
      const level = thunderLevel(delay, weather)

      // A roll that cannot be heard is not started, and takes no draw.
      if (!context || !mix || !noise || context.state !== 'running' || !(level > 0)) {
        return
      }

      const source = context.createBufferSource()
      const filter = context.createBiquadFilter()
      const gain = context.createGain()
      const start = context.currentTime + delay
      const roll = thunderPlan(level, random)

      source.buffer = noise
      source.playbackRate.value = THUNDER_RATE
      filter.type = /** @type {BiquadFilterType} */ (THUNDER_FILTER)
      filter.frequency.setValueAtTime(THUNDER_FROM, start)
      filter.frequency.exponentialRampToValueAtTime(THUNDER_TO, start + THUNDER_CLOSE_SECONDS)
      gain.gain.setValueAtTime(0, start)
      gain.gain.linearRampToValueAtTime(roll.level, start + THUNDER_ATTACK_SECONDS)
      gain.gain.exponentialRampToValueAtTime(THUNDER_END_LEVEL, start + THUNDER_FADE_SECONDS)
      source.connect(filter).connect(gain).connect(mix)
      source.start(start, roll.offset, THUNDER_SECONDS)
    },
    toggleMute: () => {
      muted = !muted
      master?.gain.setTargetAtTime(
        muted ? 0 : MASTER_LEVEL, context?.currentTime ?? 0, MUTE_EASE_SECONDS)

      return muted
    },
    update: (dt, scene) => {
      weather = weatherShare(scene)

      if (!context || !mix || !noise || context.state !== 'running') {
        return
      }

      const seconds = context.currentTime
      const levels = layerLevels(scene, seaSwell(seconds), gustSwing(seconds))

      layers.wind.level(levels.wind)
      layers.gust.level(levels.gust)
      layers.gust.tune(gustTune(scene.wind))
      layers.rain.level(levels.rain)
      layers.patter.level(levels.patter)
      layers.surf.level(levels.surf)
      layers.deep.level(levels.deep)
      layers.fire.level(levels.fire)

      for (const sound of events.update(dt, scene)) {
        if (sound.kind === 'bird') {
          playBirdCall(context, mix, sound.plan)
        }
        else if (sound.kind === 'cricket') {
          playCricketChirp(context, mix, sound.plan)
        }
        else if (sound.kind === 'frog') {
          playFrogCroak(context, mix, sound.plan)
        }
        else {
          playBurst(context, noise, mix, sound.plan)
        }
      }
    },
  }
}
