// @ts-check

import { mulberry32 } from '../../shared/rng.mjs'
import { siteLoneLandmarks } from './lone-landmarks.mjs'
import { siteSettlements } from './siting.mjs'
import { bridgeStraits } from './straits.mjs'
import { siteWaystones } from './waystones.mjs'

/**
 * @typedef {object} Place
 * @property {number} n - 1-based place number.
 * @property {string} name - Display name.
 * @property {string} kind - Landmark kind, matching the terrain catalog.
 * @property {number} x - Tile x of its middle.
 * @property {number} y - Tile y of its middle.
 * @property {string} [facing] - For a settlement: which way its gate looks, `south`,
 *   `east`, `north` or `west`.
 * @property {{ widthMeters: number, depthMeters: number }} [footprint] - The ground it
 *   was sited for, across its front and from front to back, from the table of site
 *   footprints as it stood when the map was generated.
 * @property {number} [lord] - For a keep's village: the number of the keep it stands by.
 */

/**
 * @typedef {object} SiteRules
 * @property {(kind: string) => import('../sites/footprints.mjs').Footprint} footprintOf -
 *   The footprint of a kind of place.
 * @property {number} tileMeters - Side of a tile, in meters.
 * @property {string} gateKind - The kind of landmark a waystone is.
 */

/**
 * The surveyor of a map: sets out its places in the order a land is settled. Each step
 * reads the map as the steps before it left it.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @param {SiteRules} rules - Footprints, the size of a tile and the waystone's kind.
 * @returns {{ bridge: () => void, settle: () => { sites: import('./siting.mjs').Site[],
 *   built: Uint8Array }, finish: (settled: { sites: import('./siting.mjs').Site[],
 *   built: Uint8Array }) => { places: Place[], gates: number[][],
 *   sites: import('./siting.mjs').Site[] } }} The steps: bridge the straits; site the
 *   settlements; and, once their fields and roads are laid, set the lone landmarks and
 *   the waystones.
 */
export function surveyor(grid, size, seed, rules) {
  const rng = mulberry32(seed + 4000)
  /** @type {Set<string>} */
  const used = new Set()

  return {
    bridge: () => {
      bridgeStraits(grid, size, rng)
    },
    settle: () => siteSettlements(grid, size, rng, rules, used),
    finish({ sites, built }) {
      const lone = siteLoneLandmarks(grid, size, rng, rules, used, sites, built)
      const all = [...sites, ...lone]
      const gates = siteWaystones(grid, size, rng, rules, all, built)

      return { places: all.map((site) => site.place), gates, sites: all }
    },
  }
}
