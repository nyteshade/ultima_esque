// @ts-check

/**
 * Tile numbers of the original "meridian" map. These numbers are this project's own.
 * Only this generator and `metadata/games/meridian.tiles.json` know them.
 */
export const TILE = Object.freeze({
  OPEN_SEA: 0,
  COASTAL_WATER: 1,
  SHALLOWS: 2,
  FEN: 3,
  MEADOW: 4,
  HEATH: 5,
  WOODLAND: 6,
  DOWNS: 7,
  CRAGS: 8,
  EMBERFIELD: 9,
  DESERT: 10,
  SAVANNA: 11,
  JUNGLE: 12,
  TAIGA: 13,
  TUNDRA: 14,
  SNOWFIELD: 15,
  BRIDGE: 16,
  ROAD: 17,
  RIVER: 18,
  FARMLAND: 19,
  TOWN: 32,
  VILLAGE: 33,
  KEEP: 34,
  SHRINE: 35,
  CAVE: 36,
  RUINS: 37,
  MENHIR: 38,
  CITADEL_WEST: 40,
  CITADEL_GATE: 41,
  CITADEL_EAST: 42,
})

/**
 * @param {number} tile - A tile number.
 * @returns {boolean} True for any of the three water tiles.
 */
export function isWater(tile) {
  return tile <= TILE.SHALLOWS
}

/**
 * @param {number} tile - A tile number.
 * @returns {boolean} True for plain land a traveller can stand on.
 */
export function isWalkableLand(tile) {
  return (tile >= TILE.FEN && tile <= TILE.DOWNS)
    || (tile >= TILE.DESERT && tile <= TILE.SNOWFIELD)
    || tile === TILE.ROAD
    || tile === TILE.FARMLAND
}
