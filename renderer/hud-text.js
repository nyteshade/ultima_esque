// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rules can be tested there.
import { nearestWrappedDelta, wrapCoord } from '../shared/wrap.mjs'

/** How often the readout is rewritten, in milliseconds of frame time. */
export const WRITE_EVERY_MS = 200

/** How much of each new frame's time goes into the smoothed frame time. */
const SMOOTHING = 0.05

/** A landmark nearer than this, in tiles, is where the avatar is. */
const AT_WITHIN_TILES = 4

/**
 * @typedef {object} HudScene
 * @property {string} prompt - A hint to show, or an empty string.
 * @property {string} indoors - The room the avatar is in, or an empty string outdoors.
 * @property {string} weather - What the weather is doing.
 * @property {number} hour - The hour of the day, 0–24.
 * @property {string} [ground] - What is underfoot where that is not the terrain on the
 *   map, as on sea ice.
 */

/**
 * @param {number} hour - The hour of the day, 0–24.
 * @returns {string} The time as a clock shows it, `07:05`.
 */
export function clockText(hour) {
  const minutes = Math.floor(hour * 60)

  return `${String(Math.floor(minutes / 60)).padStart(2, '0')}:`
    + String(minutes % 60).padStart(2, '0')
}

/**
 * @param {{ flying: boolean, submerged: boolean, swimming: boolean }} avatar - The avatar.
 * @returns {string} How it is getting about.
 */
export function modeText(avatar) {
  return avatar.flying
    ? 'flying'
    : avatar.submerged ? 'underwater' : avatar.swimming ? 'swimming' : 'on foot'
}

/**
 * Decides what the on-screen readout says: place, position, terrain, speed, zoom and
 * frame time. It is rewritten five times a second, not every frame.
 *
 * @param {{ widthTiles: number, heightTiles: number,
 *   landmarks: { name: string, x: number, y: number }[] }} manifest - The world's size, in
 *   tiles, and its landmarks.
 * @param {string} backend - Name of the graphics backend in use.
 * @param {(x: number, y: number) => string} terrainAt - Names the terrain at a place, in
 *   tiles.
 * @returns {{ update: (frameMs: number, avatar: import('./avatar.js').AvatarState,
 *   viewWidthTiles: number, scene: HudScene) => string | null, frameMs: () => number }}
 *   `update` is called once per frame with the frame's length, in milliseconds, and
 *   gives the new text of the readout, or `null` in a frame that leaves it as it is: one
 *   between writes, or one whose length is not a finite number of zero or more.
 *   `frameMs` returns the smoothed frame time.
 */
export function createHudText(manifest, backend, terrainAt) {
  const { widthTiles, heightTiles, landmarks } = manifest
  let smoothed = 0
  let sinceWrite = 0

  return {
    frameMs: () => smoothed,
    update: (frameMs, avatar, viewWidthTiles, scene) => {
      // A length that is not a finite number, or is below zero, is no measurement: it is
      // left out, so it cannot stick in the smoothed time or stop the clock that says
      // when to write. (A step of the world takes such a frame as one of no length,
      // `frameLength` in `frame-step.js`; a long frame is a true measurement here and is
      // not cut short as a step is.)
      if (!Number.isFinite(frameMs) || frameMs < 0) {
        return null
      }

      smoothed = smoothed === 0 ? frameMs : smoothed + (frameMs - smoothed) * SMOOTHING
      sinceWrite += frameMs

      if (sinceWrite < WRITE_EVERY_MS) {
        return null
      }

      sinceWrite = 0

      const near = landmarks
        .map((landmark) => ({
          name: landmark.name,
          distance: Math.hypot(
            nearestWrappedDelta(landmark.x, avatar.x, widthTiles),
            nearestWrappedDelta(landmark.y, avatar.y, heightTiles),
          ),
        }))
        .sort((a, b) => a.distance - b.distance)[0]
      // A world with no landmarks has no place to name: the line is left out.
      const place = near
        ? [near.distance < AT_WITHIN_TILES
          ? near.name
          : `${near.name} is ${Math.round(near.distance)} tiles away`]
        : []
      const tileX = wrapCoord(avatar.x, widthTiles).toFixed(1)
      const tileY = wrapCoord(avatar.y, heightTiles).toFixed(1)
      const lines = scene.indoors
        ? [...(near ? [near.name] : []), `inside   ${scene.indoors}`]
        : [
          ...place,
          `tile     ${tileX}, ${tileY}`,
          `terrain  ${scene.ground ?? terrainAt(avatar.x, avatar.y)}`,
          `speed    ${avatar.speed.toFixed(1)} tiles/s`,
          `mode     ${modeText(avatar)}${avatar.notice ? ` · ${avatar.notice}` : ''}`,
          `view     ${viewWidthTiles.toFixed(0)} tiles wide`,
          `weather  ${scene.weather}`,
          `time     ${clockText(scene.hour)}`,
        ]

      return [
        ...lines,
        `frame    ${smoothed.toFixed(1)} ms (${(1000 / smoothed).toFixed(0)} fps) · ${backend}`,
        ...(scene.prompt ? ['', scene.prompt] : []),
      ].join('\n')
    },
  }
}
