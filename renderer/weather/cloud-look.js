// @ts-check

// The plain rule of how the cloud layer looks under a weather: how high and wide it is,
// how thick cloud must be to show, how it is tinted and where it thins out.
// `clouds.js` draws by it. `native/rules/src/weather/cloud_look.rs` is the same rule in
// Rust. It imports only the color arithmetic of three.js, which loads under Node.

import { Color } from 'three'
import { smoothstep } from '../../shared/noise.mjs'

/** Height of the cloud layer above sea level, in meters. */
export const CLOUD_HEIGHT = 520

/**
 * How high the cloud layer hangs in the scene being drawn.
 *
 * @param {number} seaHeight - Height of mean sea level in that scene, in meters: the
 *   world's (`seaLevel` of its manifest, in tiles, by the tile's size) out in the world,
 *   and the floor's, which is 0, in a walled yard, whose scene has no sea.
 * @returns {number} The layer's height, in meters.
 */
export function cloudLayerHeight(seaHeight) {
  return seaHeight + CLOUD_HEIGHT
}

/** Radius of the disc of sky the cloud layer is drawn on, in meters. */
export const CLOUD_RADIUS = 3800

/**
 * How far out from the middle of the disc, as a share of its radius, a corner must be
 * to be drawn clear. The disc is a fan from its middle to its rim, so its middle is solid
 * and its rim clear, and the cloud thins evenly between: it has no visible edge.
 */
export const CLOUD_CLEAR_FROM = 0.5

/** Color of fair-weather cloud and of rain cloud: `gray` goes from one to the other. */
export const CLOUD_WHITE = '#ffffff'
export const CLOUD_STORM = '#6f757c'

/**
 * How thick cloud must be to show under a clear sky (`cover` 0) is 1; `CLOUD_EDGE_FALL`
 * is how far a full cover lowers that, and `CLOUD_EDGE_CURVE` the power the cover is
 * raised to first, so the first clouds come quickly.
 */
export const CLOUD_EDGE_FALL = 0.75
export const CLOUD_EDGE_CURVE = 0.8

/** Cloud goes from clear to solid over this much thickness above the edge. */
export const CLOUD_SOFT_EDGE = 0.05

/**
 * Seen from below, the thick middle of a cloud is gray and its thin rim bright: the
 * underside starts to darken this far above the edge, is darkest this far above it, and
 * at its darkest loses this share of its light.
 */
export const CLOUD_UNDERSIDE_FROM = 0.04
export const CLOUD_UNDERSIDE_FULL = 0.3
export const CLOUD_UNDERSIDE_DARK = 0.42

/**
 * How thick cloud must be to show. Lower it and the clouds grow and join.
 *
 * @param {number} cover - How much of the sky the clouds hide, 0–1.
 * @returns {number} The thickness, 0–1, at which the cloud map starts to show.
 */
export function cloudEdgeFor(cover) {
  return 1 - CLOUD_EDGE_FALL * cover ** CLOUD_EDGE_CURVE
}

const white = new Color(CLOUD_WHITE)
const storm = new Color(CLOUD_STORM)

/**
 * The color the cloud map is multiplied by.
 *
 * @param {number} gray - How far toward rain cloud, 0–1.
 * @param {number} light - How much daylight falls on the clouds, 0–1.
 * @param {Color} [into] - The color to set; a new one when left out.
 * @returns {Color} The tint, in linear light.
 */
export function cloudTint(gray, light, into = new Color()) {
  return into.lerpColors(white, storm, gray).multiplyScalar(light)
}

/**
 * How solid a corner of the cloud disc is.
 *
 * @param {number} rim - How far the corner is from the middle, as a share of the radius.
 * @returns {number} 1 for solid, 0 for clear.
 */
export function cloudRimAlpha(rim) {
  return rim > CLOUD_CLEAR_FROM ? 0 : 1
}

/**
 * How much of the sky behind it the cloud hides at a point. Runs on the GPU in
 * `clouds.js`; this is the same figures in plain arithmetic.
 *
 * @param {number} edge - How thick cloud must be to show, from `cloudEdgeFor`.
 * @param {number} thick - How thick the cloud map is there, 0–1.
 * @param {number} rim - How solid the disc is there, 0–1.
 * @returns {number} 0 for clear sky to 1 for solid cloud.
 */
export function cloudOpacity(edge, thick, rim) {
  return smoothstep(edge, edge + CLOUD_SOFT_EDGE, thick) * rim
}

/**
 * How much of its light the underside of the cloud keeps at a point. Runs on the GPU in
 * `clouds.js`; this is the same figures in plain arithmetic.
 *
 * @param {number} edge - How thick cloud must be to show, from `cloudEdgeFor`.
 * @param {number} thick - How thick the cloud map is there, 0–1.
 * @returns {number} 1 at a cloud's thin rim down to `1 - CLOUD_UNDERSIDE_DARK` in its middle.
 */
export function cloudUnderside(edge, thick) {
  return 1 - smoothstep(edge + CLOUD_UNDERSIDE_FROM, edge + CLOUD_UNDERSIDE_FULL, thick)
    * CLOUD_UNDERSIDE_DARK
}
