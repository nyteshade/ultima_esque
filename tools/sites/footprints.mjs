// @ts-check

import { readFileSync } from 'node:fs'
import path from 'node:path'

/** Where the table of site footprints is kept, from the project root. */
export const FOOTPRINTS_PATH = 'metadata/site-footprints.json'

/**
 * @typedef {object} Footprint
 * @property {string} model - The model's name, as the terrain catalog's landmarks give it.
 * @property {number} halfWidth - Half the ground it covers across its front, in meters:
 *   the farthest anything in it reaches east or west of its origin, in any variant.
 * @property {number} halfDepth - The same from front to back.
 * @property {number} rise - How high its tallest part stands above its ground, in
 *   meters, in the variant that stands highest.
 * @property {{ width: number, depth: number } | null} plan - For a settlement: the ground
 *   it is laid out on, over its wall, in meters.
 * @property {{ thickness: number, height: number } | null} wall - For a walled
 *   settlement: its wall, in meters.
 * @property {{ at: number, width: number } | null} gate - For a walled settlement: where
 *   the middle of its gateway is along its front wall, east of the origin, and the
 *   gateway's clear width, in meters.
 */

/**
 * Reads the table of site footprints: the one place that says how much ground a town, a
 * keep or a shrine covers. The table is measured from the model library (see its `about`),
 * so nothing here or in the tools that call this holds a size of its own.
 *
 * A model has a row for each variant it is built in. A site is chosen before its variant
 * is known, so each model is given the largest extent of any of its rows, taken the same
 * on both sides of the origin: the ground is then enough whichever is built and whichever
 * way it is turned.
 *
 * @param {string} root - The project root.
 * @returns {Map<string, Footprint>} The footprint of each model, by name.
 * @throws {Error} When two variants of a model disagree about its plan, wall or gate,
 *   which one site record could not hold.
 */
export function loadFootprints(root) {
  const table = JSON.parse(readFileSync(path.join(root, FOOTPRINTS_PATH), 'utf8'))
  /** @type {Map<string, Footprint>} */
  const byModel = new Map()

  for (const row of table.footprints) {
    const next = {
      model: row.model,
      halfWidth: Math.max(-row.westMeters, row.eastMeters),
      halfDepth: Math.max(-row.northMeters, row.southMeters),
      rise: row.riseMeters,
      plan: row.plan ? { width: row.plan.widthMeters, depth: row.plan.depthMeters } : null,
      wall: row.wall
        ? { thickness: row.wall.thicknessMeters, height: row.wall.heightMeters }
        : null,
      gate: row.gate ? { at: row.gate.atMeters, width: row.gate.widthMeters } : null,
    }
    const known = byModel.get(row.model)

    if (!known) {
      byModel.set(row.model, next)
      continue
    }

    for (const part of /** @type {const} */ (['plan', 'wall', 'gate'])) {
      if (JSON.stringify(known[part]) !== JSON.stringify(next[part])) {
        throw new Error(
          `${FOOTPRINTS_PATH}: the ${part} of "${row.model}" differs between variants `
          + `(${JSON.stringify(known[part])} and ${JSON.stringify(next[part])} in `
          + `"${row.variant}"); a site has one`,
        )
      }
    }

    known.halfWidth = Math.max(known.halfWidth, next.halfWidth)
    known.halfDepth = Math.max(known.halfDepth, next.halfDepth)
    known.rise = Math.max(known.rise, next.rise)
  }

  return byModel
}

/**
 * Finds one model's footprint.
 *
 * @param {Map<string, Footprint>} footprints - The table, from `loadFootprints`.
 * @param {string} model - The model's name.
 * @returns {Footprint} Its footprint.
 * @throws {Error} When the table has no row for the model.
 */
export function footprintOf(footprints, model) {
  const found = footprints.get(model)

  if (!found) {
    throw new Error(`${FOOTPRINTS_PATH} has no row for the model "${model}"`)
  }

  return found
}
