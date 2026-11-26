// @ts-check

import { nearestWrappedDelta, wrapIndex } from '/shared/wrap.mjs'
import { lighthouseSite } from './harbour-site.js'
import { hedgesAt } from './hedge-rule.js'
import { millSite } from './mill-site.js'
import { seaIceAt } from './sea-ice.js'
import { createPropColliders } from './prop-colliders.js'

/**
 * How far the top of an ice floe stands above the sea's surface where it lies, in tiles,
 * as heights are kept.
 */
const ICE_TOP = 0.003

/**
 * Half the thickness of a field hedge as the avatar meets it, in meters. The hedge that
 * is drawn (`chunk-hedges.js`) is 1.3 m thick.
 */
const HEDGE_HALF = 0.8

/**
 * How wide a windmill or a lighthouse is as the avatar meets it, as a radius in meters.
 * The mill that is drawn (`models/windmill.js`) is 2.3 m at the foot.
 */
const MILL_RADIUS = 2.7

/**
 * How far a bridge's deck reaches along its length from the middle of its tile, in
 * tiles: a little into the tiles at either end. The deck that is drawn
 * (`chunk-fixtures.js`) is 2.4 tiles long.
 */
const DECK_HALF_LENGTH = 1.2

/**
 * Half the width of a bridge's deck as the avatar stands on it, in meters. The deck that
 * is drawn is 3.8 m wide between its rails.
 */
const DECK_HALF_WIDTH = 3

/** Turns to try, as cosine and sine, when the way straight ahead is blocked. */
const SIDESTEPS = [0.5, -0.5, 1, -1, 1.4, -1.4].map((turn) => [Math.cos(turn), Math.sin(turn)])

/** How close the middle of the avatar may come to a tree or boulder, in meters. */
const SHOULDER = 0.3

/**
 * What there is to stand on at a point.
 *
 * @typedef {object} Footing
 * @property {number} height - Height to stand at, in tiles.
 * @property {'ground' | 'ice' | 'deck'} surface - What is underfoot: the ground itself
 *   (the seabed, in the sea), the top of an ice floe, or the deck of a bridge.
 */

/**
 * @typedef {object} Collision
 * @property {(x: number, y: number) => boolean} blocked - True where the avatar can't
 *   stand. Coordinates are in tiles and wrap.
 * @property {(x: number, y: number, dx: number, dy: number) => { x: number, y: number }}
 *   move - Applies a step, sliding along whatever blocks it. Returns the new position.
 * @property {(x: number, y: number) => Footing} footingAt - What there is to stand on:
 *   the terrain, the top of an ice floe where one lies over the sea, or a bridge deck
 *   where there is one. The ground slopes; a floe and a deck are level, and going from
 *   any one of the three to another is a step up or down, not a slope. A floe's top is
 *   where the sea's surface carries it at this moment.
 * @property {(x: number, y: number) => number} groundAt - The height of that footing, in
 *   tiles.
 */

/**
 * Creates collision checks from the world's walkability data, landmarks, bridges, and
 * the trees and boulders that stand on it.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {import('./sea.js').Sea} sea - The sea at this moment. A floe lies in its
 *   surface, so its top rises and falls with it; nothing else here asks.
 * @returns {Collision} The checks.
 */
export function createCollision(world, sampler, sea) {
  const {
    widthTiles, heightTiles, landmarks, bridges, seaLevel, tileSizeMeters: ts,
  } = world.manifest
  const solid = landmarks.filter((/** @type {any} */ landmark) => landmark.collisionRadiusTiles > 0)

  const insideLandmark = (/** @type {number} */ x, /** @type {number} */ y) =>
    solid.some((/** @type {any} */ landmark) => Math.hypot(
      nearestWrappedDelta(x, landmark.x, widthTiles),
      nearestWrappedDelta(y, landmark.y, heightTiles),
    ) < landmark.collisionRadiusTiles)

  const inProp = createPropColliders(world)
  const millRadius = MILL_RADIUS / ts
  const hedgeHalf = HEDGE_HALF / ts
  const shoulder = SHOULDER / ts
  const deckHalfWidth = DECK_HALF_WIDTH / ts
  const farm = world.manifest.terrains.findIndex((/** @type {any} */ t) => t.id === 'farmland')
  const tilled = (/** @type {number} */ tx, /** @type {number} */ ty) =>
    sampler.terrainAt(tx + 0.5, ty + 0.5) === farm

  /**
   * @param {number} x - A point, in tiles.
   * @param {number} y - A point, in tiles.
   * @returns {boolean} True if the point is inside a hedge between two fields.
   */
  const inHedge = (x, y) => {
    const tx = Math.floor(x)
    const ty = Math.floor(y)
    // Where a tile's hedges run, and where their gates are, is settled by the tile's own
    // number. The avatar's place is not wrapped, so a tile past the map's edge is asked
    // about as the tile it is a copy of: the hedges stop the avatar where they are drawn
    // however often it has walked round the world.
    const hedges = (/** @type {number} */ column, /** @type {number} */ row) =>
      hedgesAt(tilled, wrapIndex(column, widthTiles), wrapIndex(row, heightTiles))

    // A hedge on a tile's west or north edge also bounds the tile beyond that edge, so
    // look at this tile and at its east and south neighbors.
    return (x - tx < hedgeHalf && hedges(tx, ty).west)
      || (tx + 1 - x < hedgeHalf && hedges(tx + 1, ty).west)
      || (y - ty < hedgeHalf && hedges(tx, ty).north)
      || (ty + 1 - y < hedgeHalf && hedges(tx, ty + 1).north)
  }
  const mills = landmarks.flatMap((/** @type {any} */ landmark) => {
    const mill = millSite(world.manifest, sampler, landmark)
    const light = lighthouseSite(world.manifest, sampler, landmark)

    return [...(mill ? [mill] : []), ...(light ? [light] : [])]
  })
  const insideMill = (/** @type {number} */ x, /** @type {number} */ y) =>
    mills.some((/** @type {{ x: number, y: number }} */ mill) => Math.hypot(
      nearestWrappedDelta(x, mill.x, widthTiles),
      nearestWrappedDelta(y, mill.y, heightTiles),
    ) < millRadius)
  const closed = (/** @type {number} */ x, /** @type {number} */ y) =>
    sampler.blockedAt(x, y) >= 0.5 || insideLandmark(x, y) || insideMill(x, y)
    || inHedge(x, y)
  const everything = (/** @type {number} */ x, /** @type {number} */ y) =>
    closed(x, y) || inProp(x, y, shoulder)

  /**
   * @param {number} x - A point, in tiles.
   * @param {number} y - A point, in tiles.
   * @returns {Footing} What there is to stand on there.
   */
  const footingAt = (x, y) => {
    const ground = sampler.heightAt(x, y)
    // Sea ice bears weight: where a floe lies, the footing is its top. The floe is drawn
    // in the water's surface, so its top is that far above where the surface stands there.
    const floe = ground < seaLevel
      && seaIceAt(x * ts, y * ts, widthTiles * ts, heightTiles * ts) > 0.5
    /** @type {Footing} */
    const footing = floe
      ? { height: seaLevel + sea.riseAt(x * ts, y * ts) / ts + ICE_TOP, surface: 'ice' }
      : { height: ground, surface: 'ground' }

    for (const bridge of bridges) {
      const ox = nearestWrappedDelta(x, bridge.x + 0.5, widthTiles)
      const oy = nearestWrappedDelta(y, bridge.y + 0.5, heightTiles)
      const along = Math.abs(bridge.axis === 'ew' ? ox : oy)
      const across = Math.abs(bridge.axis === 'ew' ? oy : ox)

      if (along < DECK_HALF_LENGTH && across < deckHalfWidth) {
        // Where the ground stands higher than the deck (a bank at a bridge's end), it
        // is the ground that is stood on.
        if (bridge.deckHeight > footing.height) {
          footing.surface = 'deck'
        }

        footing.height = Math.max(footing.height, bridge.deckHeight)
      }
    }

    return footing
  }

  return {
    blocked: everything,
    move: (x, y, dx, dy) => {
      // Something set down inside a tree or a boulder must be able to walk out of it,
      // so from in there trees and boulders don't count.
      const blocked = inProp(x, y, shoulder) ? closed : everything

      if (!blocked(x + dx, y + dy)) {
        return { x: x + dx, y: y + dy }
      }

      // Step round something small, such as a tree trunk, by trying the same stride a
      // little to either side before giving ground.
      for (const [cos, sin] of SIDESTEPS) {
        const sx = dx * cos - dy * sin
        const sy = dx * sin + dy * cos

        if (!blocked(x + sx, y + sy)) {
          return { x: x + sx, y: y + sy }
        }
      }

      const probe = 0.2
      const gx = sampler.blockedAt(x + probe, y) - sampler.blockedAt(x - probe, y)
      const gy = sampler.blockedAt(x, y + probe) - sampler.blockedAt(x, y - probe)
      const length = Math.hypot(gx, gy)

      if (length > 1e-6) {
        const into = Math.max(0, (dx * gx + dy * gy) / length)
        const sx = dx - into * gx / length
        const sy = dy - into * gy / length

        if (!blocked(x + sx, y + sy)) {
          return { x: x + sx, y: y + sy }
        }
      }

      if (!blocked(x + dx, y)) {
        return { x: x + dx, y }
      }

      if (!blocked(x, y + dy)) {
        return { x, y: y + dy }
      }

      return { x, y }
    },
    footingAt,
    groundAt: (x, y) => footingAt(x, y).height,
  }
}
