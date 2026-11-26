// @ts-check

// The figures of where the sea meets the land: the foam that rides up and down the beach,
// the sand it leaves dark, and the net of light on the seabed. `ground-material.js`
// draws by them. Imported by a relative path so that this file loads under Node as well.
// `native/rules/src/shore.rs` holds the same figures for the native renderer's shader.
import { smoothstep } from '../../shared/noise.mjs'
import { repeatFitting, waveNumberFitting } from '../map-repeat.js'
import { TIDE_REACH } from '../tide-height.js'
import { SWELL_MOST } from '../water-surface.js'

/**
 * How the sea laps at the shore: the thin edge of the water runs up the beach to `mean`
 * meters above the sea's surface there and rides `reach` meters up and down from that, so
 * it is always above the surface. Its phase runs at `rate` radians per second and along
 * the shore by the wave numbers wanted `east` and `south`, in radians per meter (`lapWave`
 * fits them to the map). The surface is the one that is drawn at that place and moment,
 * tide and swell together (`seaSurfaceAt`), so the foam starts where the water is seen to
 * meet the sand.
 */
export const LAP = Object.freeze({ rate: 0.9, east: 0.06, south: 0.045, reach: 0.1, mean: 0.14 })

/**
 * Foam lies from the water's edge up to where the lap has run, thinning as it goes. Under
 * the water it is whole to the first of these depths below the surface and gone by the
 * second, in meters: the bed shows it only in the last centimeters of water.
 */
export const FOAM_EDGE = Object.freeze([0.01, 0.055])

/**
 * How thick the foam must lie before any of it shows, and where it shows whole. Thickness
 * runs from 1 at the water's edge to 0 where the lap has run to, moved by the ground's
 * grain (`FOAM_BREAKS`). The second being 1, the foam is whole only at the water's edge
 * (and a little way up where the grain is light) and fades all the way up the beach; the
 * first being above 0, the last quarter of the run-up is bare wet sand, as it is once the
 * foam has sunk in.
 */
export const FOAM_SHOWS = Object.freeze([0.25, 1])

/** Colour of the foam, in linear red, green and blue, and how much of it shows at most. */
export const FOAM_COLOR = Object.freeze([0.94, 0.96, 0.97])
export const FOAM_STRENGTH = 0.7

/**
 * The foam is broken up by the ground's grain, read at `repeat` times its usual scale: a
 * grain lighter or darker than `mean` (the gray it has with no grain,
 * `GROUND_DETAIL_BASE` in `textures/noise-textures.js`) thickens or thins the foam by
 * `gain` times the difference. The grain strays about 0.08 either side of its mean, so
 * with a gain of 4 it moves the foam's edge a third of the run-up either way: enough to
 * tear the upper half of the foam into patches and leave it whole at the water's edge.
 */
export const FOAM_BREAKS = Object.freeze({ repeat: 0.37, mean: 0.86, gain: 4 })

/**
 * How much foam lies on a point of the beach, 0–1, before the ground's own say (none
 * gathers on soil) and `FOAM_STRENGTH`. `ground-material.js` and the native ground's
 * shader work out the same on the GPU.
 *
 * @param {number} dry - How far the ground stands above the sea's surface as it is drawn
 *   at that place and moment, in meters: below 0 it is under the water.
 * @param {number} lap - How far above the surface the water's thin edge has run there,
 *   in meters: `LAP.mean` and up to `LAP.reach` more or less, so above 0.
 * @param {number} grain - The ground's grain there, read at `FOAM_BREAKS.repeat`, 0–1.
 * @returns {number} 1 where the foam is whole: at the water's edge. It thins up the beach
 *   to nothing where the lap has run to, torn into patches by the grain on the way, and
 *   is gone under the water within `FOAM_EDGE[1]` of the surface.
 */
export function foamAt(dry, lap, grain) {
  const thick = 1 - Math.min(1, Math.max(0, dry / lap))
    + (grain - FOAM_BREAKS.mean) * FOAM_BREAKS.gain

  return smoothstep(FOAM_SHOWS[0], FOAM_SHOWS[1], thick)
    * (1 - smoothstep(FOAM_EDGE[0], FOAM_EDGE[1], -dry))
}

/**
 * The foam can only lie on ground between these two heights above mean sea level, in
 * meters: the tide and the swell together carry the surface at most `TIDE_REACH +
 * SWELL_MOST` either way, the foam reaches `FOAM_EDGE[1]` below the surface and the lap
 * runs at most `LAP.mean + LAP.reach` above it. Ground outside them is drawn without
 * working out where the surface is.
 */
export const FOAM_HEIGHTS = Object.freeze([
  -(TIDE_REACH + SWELL_MOST + FOAM_EDGE[1]),
  TIDE_REACH + SWELL_MOST + LAP.mean + LAP.reach,
])

/**
 * Sand the sea has just left stays dark: by `strength` up to `from` meters above high
 * water, fading to nothing by `to` meters above it.
 */
export const DAMP = Object.freeze({ from: 0.2, to: 0.75, strength: 0.3 })

/** Sizes wanted for the two patterns the net of light on the seabed is made from, in meters. */
export const CAUSTIC_SPANS = Object.freeze([13, 17])

/**
 * How fast the two patterns drift, in repeats per second, and which way each goes, as
 * shares of that east and south.
 */
export const CAUSTIC_DRIFT = 0.03
export const CAUSTIC_WAYS = Object.freeze([Object.freeze([1, 0.6]), Object.freeze([-0.8, -1])])

/** A bright line is drawn where the two patterns differ by less than this, 0–1. */
export const CAUSTIC_LINE = 0.035

/**
 * The net comes in between the first two depths, in meters, and is gone again between
 * the second two; `CAUSTIC_STRENGTH` is how much it brightens the bed at most.
 */
export const CAUSTIC_SHALLOWS = Object.freeze([0.3, 1.8])
export const CAUSTIC_DEPTHS = Object.freeze([8, 20])
export const CAUSTIC_STRENGTH = 0.7

/**
 * The wave numbers the lapping runs along the shore by on a map: those of `LAP`, each
 * fitted so that the lapping repeats a whole number of times before the map wraps.
 *
 * @param {number} widthOfMap - How far the map runs west to east, in meters.
 * @param {number} depthOfMap - How far the map runs north to south, in meters.
 * @returns {{ east: number, south: number }} Radians per meter each way.
 */
export function lapWave(widthOfMap, depthOfMap) {
  return {
    east: waveNumberFitting(LAP.east, widthOfMap),
    south: waveNumberFitting(LAP.south, depthOfMap),
  }
}

/**
 * The sizes of the two patterns of the seabed's net of light along one side of a map.
 *
 * @param {number} mapMeters - How far the map runs that way before it wraps, in meters.
 * @returns {number[]} The two sizes, in meters: `CAUSTIC_SPANS` fitted to the map.
 */
export function causticSpans(mapMeters) {
  return CAUSTIC_SPANS.map((span) => repeatFitting(span, mapMeters))
}
