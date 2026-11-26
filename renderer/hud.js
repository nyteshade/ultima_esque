// @ts-check

import { createHudText } from './hud-text.js'
import { terrainIdAt } from './terrain-id-at.js'

/**
 * Creates the on-screen readout: place, position, terrain, speed, zoom and frame time.
 * What it says is decided by `createHudText`; this writes it into the page.
 *
 * @param {HTMLElement} element - Element to write the readout into.
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {string} backend - Name of the graphics backend in use.
 * @returns {{ update: (frameMs: number, avatar: import('./avatar.js').AvatarState,
 *   viewWidthTiles: number, scene: import('./hud-text.js').HudScene) => void,
 *   frameMs: () => number }} `update` is called once per frame. `scene.prompt` is a hint
 *   to show, and `scene.indoors` names the room the avatar is in, or is empty outdoors.
 *   `scene.ground` names what is underfoot where that is not the terrain on the map,
 *   as on sea ice.
 *   `frameMs` returns the smoothed frame time.
 */
export function createHud(element, world, sampler, backend) {
  const text = createHudText(
    /** @type {any} */ (world.manifest),
    backend,
    (x, y) => terrainIdAt(world.manifest, sampler, x, y),
  )

  return {
    frameMs: text.frameMs,
    update: (frameMs, avatar, viewWidthTiles, scene) => {
      const written = text.update(frameMs, avatar, viewWidthTiles, scene)

      if (written !== null) {
        element.textContent = written
      }
    },
  }
}
