// @ts-check

import { model } from '../paint.js'
import { DEFAULT_CLIMATE, landmarkKey, landmarkKind } from './catalog.js'
import { cave } from './cave.js'
import { citadel } from './citadel.js'
import { keep } from './keep.js'
import { menhir } from './menhir.js'
import { ruins } from './ruins.js'
import { shrine } from './shrine.js'
import { town } from './town.js'
import { village } from './village.js'
import { waystone } from './waystone.js'
import { own } from '/shared/own.mjs'

/** @typedef {import('three').BufferGeometry} Geometry */

/**
 * Builders for every landmark model ID the terrain catalog names. One model per kind. A
 * builder returns either a finished model or a list of painted parts, some of which may
 * be window panes.
 *
 * @type {Record<string, (climate?: string) => Geometry | Geometry[]>}
 */
const BUILDERS = { cave, citadel, keep, menhir, ruins, shrine, town, village, waystone }

/**
 * @typedef {object} LandmarkModel
 * @property {Geometry} geometry - Everything but the window panes.
 * @property {Geometry | null} glass - The window panes, drawn with the lamp
 *   glass material. `null` for models with no windows.
 */

/**
 * Builds each landmark model at most once and hands back the shared geometry.
 *
 * @returns {(id: string, climate?: string) => LandmarkModel} Looks up a model by ID, as
 *   it is built in a given climate.
 */
export function createLandmarkModels() {
  /** @type {Map<string, LandmarkModel>} */
  const built = new Map()

  return (id, climate = DEFAULT_CLIMATE) => {
    const key = landmarkKey(id, climate)

    const build = own(BUILDERS, id)

    if (!build || !landmarkKind(id)) {
      throw new Error(`No landmark model for "${id}"`)
    }

    if (!built.has(key)) {
      const made = build(climate)
      const parts = Array.isArray(made) ? made : null
      const panes = parts?.filter((part) => part.userData.glass) ?? []

      built.set(key, {
        geometry: parts
          ? model(parts.filter((part) => !part.userData.glass))
          : /** @type {Geometry} */ (made),
        glass: panes.length > 0 ? model(panes) : null,
      })
    }

    return /** @type {LandmarkModel} */ (built.get(key))
  }
}
