// @ts-check

import { fbm } from '../../shared/noise.mjs'

/** Tiles along each side. Not a power of two, so wrapping by bit mask would be wrong. */
const TILES = 24

/** Vertices per tile. Three, where Meridian has four, so no rule can lean on the four. */
const VERTICES_PER_TILE = 3

/** Side of one tile, in meters, and the height of the sea, in tiles: Meridian's own. */
const TILE_SIZE_METERS = 10
const SEA_LEVEL = 0

/** Seeds for the three noise fields: the ground, the country and what blocks the way. */
const SEED_GROUND = 821
const SEED_COUNTRY = 812
const SEED_BLOCKED = 813

/**
 * The ground is three octaves of noise, three hills across the map, scaled to run from
 * deep sea to high hills and lifted so that about two thirds of it is land.
 */
const GROUND_CYCLES = 3
const GROUND_OCTAVES = 3
const GROUND_SCALE = 1.6
const GROUND_LIFT = 0.4

/**
 * Heights are stored in steps of this, in tiles. A float32 holds each exactly, and the
 * fixture prints short numbers.
 */
const HEIGHT_STEP = 1 / 256

/** Ground below these heights, in tiles, is deep water, water and shallows. */
const DEEP_BELOW = -0.35
const WATER_BELOW = -0.1

/** Latitudes, 0 at the equator and 1 at a pole, from which the land is taiga, tundra, snow. */
const TAIGA_FROM = 0.7
const TUNDRA_FROM = 0.8
const SNOW_FROM = 0.9

/** The country noise has this many patches across the map, in two octaves. */
const COUNTRY_CYCLES = 5
const COUNTRY_OCTAVES = 2

/**
 * What the land is at each level of the country noise, lowest first: `[upTo, id]`. The
 * bands are narrow so that fields come in patches of every size from one tile up.
 */
const COUNTRY = /** @type {[number, string][]} */ ([
  [-0.4, 'desert'], [-0.3, 'savanna'], [-0.26, 'road'], [-0.1, 'grass'], [0.03, 'farmland'],
  [0.18, 'forest'], [0.34, 'jungle'], [0.42, 'swamp'], [0.5, 'hills'], [Infinity, 'scrub'],
])

/** The blocked noise has this many patches across the map, in two octaves. */
const BLOCKED_CYCLES = 4
const BLOCKED_OCTAVES = 2

/** A byte holds values up to this. Half of it and over is blocked. */
const BYTE_MAX = 255

/** Each vertex stores its four strongest terrains. Mirrors `shared/world-loader.mjs`. */
const MATERIALS_PER_VERTEX = 4

/** The terrains, in Meridian's order, so an index means what it does there. */
export const TERRAIN_IDS = Object.freeze([
  'deep_water', 'water', 'shallows', 'bridge', 'swamp', 'grass', 'scrub', 'forest', 'hills',
  'mountains', 'lava', 'desert', 'savanna', 'jungle', 'taiga', 'tundra', 'snow', 'road',
  'river', 'farmland',
])

/**
 * @param {number} height - Ground height, in tiles.
 * @param {number} latitude - 0 at the equator, 1 at a pole.
 * @param {number} country - The country noise there, -1 to 1.
 * @returns {string} ID of the terrain.
 */
function terrainFor(height, latitude, country) {
  if (height < WATER_BELOW) {
    return height < DEEP_BELOW ? 'deep_water' : 'water'
  }

  if (height < SEA_LEVEL) {
    return 'shallows'
  }

  if (latitude >= TAIGA_FROM) {
    return latitude >= SNOW_FROM ? 'snow' : latitude >= TUNDRA_FROM ? 'tundra' : 'taiga'
  }

  return (COUNTRY.find(([upTo]) => country < upTo) ?? COUNTRY[0])[1]
}

/**
 * Builds a small world for the rule fixtures, with the same shape `loadWorld` returns:
 * seas with shores to build piers on, fields in patches, cold country toward the top
 * and bottom edges, and ground that is blocked here and open there. Everything comes
 * from noise that repeats at the map's edges, so the world wraps without a seam.
 *
 * The fixture `rules-world.json` carries its grids, so a reader needs no world file.
 *
 * @returns {import('../../shared/world-loader.mjs').World} The made-up world.
 */
export function createRulesWorld() {
  const side = TILES * VERTICES_PER_TILE
  const vertices = side * side
  const heights = new Float32Array(vertices)
  const materialIds = new Uint8Array(vertices * MATERIALS_PER_VERTEX)
  const blocked = new Uint8Array(vertices)

  for (let iy = 0; iy < side; iy++) {
    for (let ix = 0; ix < side; ix++) {
      const u = ix / side
      const v = iy / side
      const ground = fbm(u, v, GROUND_CYCLES, GROUND_OCTAVES, SEED_GROUND)
      const height = Math.round((ground * GROUND_SCALE + GROUND_LIFT) / HEIGHT_STEP) * HEIGHT_STEP
      const latitude = Math.abs(v - 0.5) * 2
      const country = fbm(u, v, COUNTRY_CYCLES, COUNTRY_OCTAVES, SEED_COUNTRY)
      const way = fbm(u, v, BLOCKED_CYCLES, BLOCKED_OCTAVES, SEED_BLOCKED)
      const vertex = iy * side + ix

      heights[vertex] = height
      materialIds[vertex * MATERIALS_PER_VERTEX] =
        TERRAIN_IDS.indexOf(terrainFor(height, latitude, country))
      blocked[vertex] = Math.round(Math.min(1, Math.max(0, way + 0.5)) * BYTE_MAX)
    }
  }

  return {
    manifest: {
      widthTiles: TILES,
      heightTiles: TILES,
      tileSizeMeters: TILE_SIZE_METERS,
      verticesPerTile: VERTICES_PER_TILE,
      vertexWidth: side,
      vertexHeight: side,
      seaLevel: SEA_LEVEL,
      wrap: { x: true, y: true },
      terrains: TERRAIN_IDS.map((id) => ({ id })),
      landmarks: [],
    },
    heights,
    materialIds,
    materialWeights: new Uint8Array(vertices * MATERIALS_PER_VERTEX),
    blocked,
    speed: new Uint8Array(vertices),
    props: new ArrayBuffer(0),
  }
}
