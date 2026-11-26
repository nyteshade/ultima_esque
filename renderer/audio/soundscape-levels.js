// @ts-check

// The plain rule of the soundscape's continuous layers: which layers of filtered noise
// there are, and how loud each should be for a scene. `soundscape.js` hands the figures
// to the audio device. No imports and no audio device, so this file loads under Node and
// the rule can be tested there. `native/rules/src/audio/soundscape_levels/` is the same
// rule in Rust.
//
// Every level here was set by measuring the mix, not by ear: a calm meadow reads about a
// third as loud as steady rain, and a storm about half as loud again as rain.

/** How loud the whole mix is let out to the speakers when it is not muted, 0–1. */
export const MASTER_LEVEL = 0.7

/**
 * How fast the mix closes on silence or on `MASTER_LEVEL` when the mute is toggled: the
 * time constant of the easing, in seconds (`easedToward` in `automation.js`).
 */
export const MUTE_EASE_SECONDS = 0.1

/** How many of the latest samples of the mix its loudness is measured over. */
export const METER_SAMPLES = 2048

/**
 * The continuous layers, in the order they are started: each is the loop of noise through
 * one filter (`type`, `frequency` in hertz, `q` its sharpness). Wind is a low rush and
 * its gusts a band above it; rain is a hiss and its patter a band of drops; surf is a
 * low wash; `deep` is the rumble of being under water; fire is a low roar.
 */
export const LAYERS = Object.freeze({
  wind: Object.freeze({ type: 'lowpass', frequency: 380, q: 0.4 }),
  gust: Object.freeze({ type: 'bandpass', frequency: 700, q: 1.2 }),
  rain: Object.freeze({ type: 'highpass', frequency: 2400, q: 0.3 }),
  patter: Object.freeze({ type: 'bandpass', frequency: 5200, q: 0.8 }),
  surf: Object.freeze({ type: 'lowpass', frequency: 520, q: 0.5 }),
  deep: Object.freeze({ type: 'lowpass', frequency: 160, q: 1.1 }),
  fire: Object.freeze({ type: 'lowpass', frequency: 300, q: 0.5 }),
})

/** How much of the weather's sound gets in under a roof or underground, 0–1. */
export const SHELTERED_SHARE = 0.2

/** How loud the wind is for each unit of `WIND_CALM` plus the wind's strength. */
export const WIND_LEVEL = 0.14

/** Still air is this loud, as a share of what a wind of full strength adds. */
export const WIND_CALM = 0.5

/** How loud the gusts are at their peak in a wind of full strength. */
export const GUST_LEVEL = 0.07

/** The gusts' filter sits here in still air and `GUST_TUNE_RISE` higher in full wind, in hertz. */
export const GUST_TUNE = 500
export const GUST_TUNE_RISE = 500

/** How fast the gusts come and go, in radians per second. */
export const GUST_RATE = 0.31

/** How loud the hiss of the hardest rain is. */
export const RAIN_LEVEL = 0.09

/** How loud the patter of the hardest rain is in the open. */
export const PATTER_LEVEL = 0.035

/** Rain on the roof: under one the patter is this many times as loud. */
export const PATTER_ON_ROOF = 1.5

/** How loud the surf is beside the sea when its swell stands at 1. */
export const SURF_LEVEL = 0.2

/** The surf swells about this share of its level, by up to `SWELL_DEPTH` either way. */
export const SWELL_MEAN = 0.6
export const SWELL_DEPTH = 0.4

/**
 * The swell is two slow waves multiplied, so that it never quite repeats: their rates, in
 * radians per second.
 */
export const SWELL_RATE = 0.5
export const SWELL_DRIFT_RATE = 0.13

/** How loud the rumble under water is. */
export const DEEP_LEVEL = 0.6

/** How loud the roar of a fire right beside the listener is. */
export const FIRE_LEVEL = 0.2

/**
 * @typedef {object} LayerLevels
 * @property {number} wind - Loudness of the wind's rush, 0–1.
 * @property {number} gust - Loudness of the gusts.
 * @property {number} rain - Loudness of the rain's hiss.
 * @property {number} patter - Loudness of the drops.
 * @property {number} surf - Loudness of the surf.
 * @property {number} deep - Loudness of the rumble under water.
 * @property {number} fire - Loudness of the fire's roar.
 */

/**
 * How high the surf's swell stands at a moment.
 *
 * @param {number} seconds - The audio clock, in seconds.
 * @returns {number} What the surf's level is multiplied by, 0.2–1.
 */
export function seaSwell(seconds) {
  return SWELL_MEAN
    + SWELL_DEPTH * Math.sin(seconds * SWELL_RATE) * Math.sin(seconds * SWELL_DRIFT_RATE)
}

/**
 * How far into a gust the wind is at a moment.
 *
 * @param {number} seconds - The audio clock, in seconds.
 * @returns {number} What the gusts' level is multiplied by, 0–1.
 */
export function gustSwing(seconds) {
  return 0.5 + 0.5 * Math.sin(seconds * GUST_RATE)
}

/**
 * How much of the weather's sound reaches the listener: all of it in the open,
 * `SHELTERED_SHARE` under a roof or underground, and none under the sea, which drowns
 * everything but its own rumble. The wind, the rain, the surf and the thunder are all
 * heard at this share.
 *
 * @param {import('./soundscape.js').Scene} scene - What there is to hear.
 * @returns {number} 0–1.
 */
export function weatherShare(scene) {
  return (scene.underwater ? 0 : 1) * (scene.sheltered ? SHELTERED_SHARE : 1)
}

/**
 * Works out how loud each continuous layer should be. The layers ease toward these
 * levels; they do not jump.
 *
 * @param {import('./soundscape.js').Scene} scene - What there is to hear.
 * @param {number} swell - How high the surf's swell stands, from `seaSwell`.
 * @param {number} swing - How far into a gust the wind is, from `gustSwing`.
 * @returns {LayerLevels} The level of each layer.
 */
export function layerLevels(scene, swell, swing) {
  const share = weatherShare(scene)
  const dry = scene.underwater ? 0 : 1

  return {
    wind: WIND_LEVEL * share * (WIND_CALM + scene.wind),
    gust: GUST_LEVEL * share * scene.wind * swing,
    rain: RAIN_LEVEL * scene.rain * share,
    // The drops are not muffled by a roof: they are louder on one.
    patter: PATTER_LEVEL * scene.rain * dry * (scene.sheltered ? PATTER_ON_ROOF : 1),
    surf: SURF_LEVEL * scene.surf * share * swell,
    deep: scene.underwater ? DEEP_LEVEL : 0,
    fire: FIRE_LEVEL * scene.fire,
  }
}

/**
 * Where the gusts' filter should sit: higher the harder it blows.
 *
 * @param {number} wind - How windy it is where the listener is, 0–1.
 * @returns {number} The filter's frequency, in hertz.
 */
export function gustTune(wind) {
  return GUST_TUNE + GUST_TUNE_RISE * wind
}

/**
 * Measures how loud a stretch of sound is.
 *
 * @param {ArrayLike<number>} wave - Its samples, each -1 to 1.
 * @returns {number} Its root-mean-square amplitude. Not a number for no samples.
 */
export function meterLevel(wave) {
  let sum = 0

  for (let i = 0; i < wave.length; i++) {
    sum += wave[i] * wave[i]
  }

  return Math.sqrt(sum / wave.length)
}
