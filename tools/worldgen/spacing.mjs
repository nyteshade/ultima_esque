// @ts-check

// How many places a land holds and how far apart they stand: the rules the survey
// places settlements, lone landmarks and waystones by, and that `tests/worldgen.test.mjs`
// holds the map to. Distances are between the edges of the places' footprints (for a
// settlement, its wall), in meters, so a larger model does not let two places crowd.

/** Square meters in a square kilometre. */
export const M2_PER_KM2 = 1e6

/**
 * How many of each walled settlement stand on each square kilometre of land.
 *
 * Towns: one to about 4 km². Medieval market towns stood a day's walk to market and
 * back apart, six or seven miles; a 10 km map at that spacing would hold one. At one to
 * 4 km² a town still stands a kilometre and a half and more from the next, with its own
 * fields and villages round it.
 *
 * Villages: one to about 2.7 km², about the density of the nucleated villages of lowland
 * England, one to two kilometres apart. They outnumber the towns half as many again, as
 * villages outnumber towns in any countryside; with keeps and the citadel the walled
 * places come to about 25 on Meridian's 32 km² of land.
 *
 * Keeps: one to 8 km², a lord's seat for every two towns or so.
 */
export const SETTLEMENTS_PER_KM2 = Object.freeze({ town: 0.25, village: 0.375, castle: 0.125 })

/**
 * The least land a settlement stands on, in square kilometres: half of one, fifty
 * hectares. A settlement lives off the land round it, its fields, commons and woods (a
 * medieval village worked a few square kilometres; this map gives it a few hectares of
 * infield, `farms.mjs`), and has its waystone out beyond its fields (`STONE_OFF_WALLS`):
 * an islet of a few hectares holds neither, as Lindisfarne (4 km²) and Sark (5 km²) hold
 * a village and a rock in the sea does not.
 */
export const SETTLED_LAND_LEAST_KM2 = 0.5

/** The citadel, of which there is one whatever the size of the land. */
export const CITADELS = 1

/**
 * The least distance between the walls of two settlements, by their kinds, in meters.
 *
 * Two towns: 1500 m. A 10 m wall seen across a kilometre and a half of country in the
 * haze is lost in it, and each town keeps a ring of its own fields and villages.
 * A keep and a town or the citadel, or two keeps: 1000 m, the reach of a lord's demesne.
 * A village and anything: 700 m, two villages' fields and commons between them, as in
 * the open-field country where parishes were one to two kilometres across.
 */
export const LEAST_APART = Object.freeze({
  'town-town': 1500,
  'citadel-town': 1500,
  'castle-town': 1000,
  'castle-citadel': 1000,
  'castle-castle': 1000,
  'town-village': 700,
  'castle-village': 700,
  'citadel-village': 700,
  'village-village': 700,
})

/**
 * @param {string} a - One settlement's kind.
 * @param {string} b - The other's.
 * @returns {number} The least distance between their walls, in meters.
 * @throws {Error} For a pair the table does not list.
 */
export function leastApart(a, b) {
  const meters = LEAST_APART[/** @type {keyof typeof LEAST_APART} */ ([a, b].sort().join('-'))]

  if (meters === undefined) {
    throw new Error(`No spacing is set for a ${a} and a ${b}`)
  }

  return meters
}

/**
 * A keep's village: each keep has one village beside it, which stands this near its
 * walls and no nearer, in meters: the castle village at the castle's gate, as at
 * Corfe or Ludlow, its houses a few minutes' walk from the gatehouse. Nearer than any
 * two places otherwise stand, so these are the only walls in sight of each other.
 */
export const BY_ITS_KEEP = Object.freeze({ least: 150, most: 400 })

/**
 * How many of each lone landmark stand on each square kilometre of land.
 *
 * Shrines: one to about 3 km², a wayside shrine or holy well for each district of a few
 * parishes. Caves: one to about 2.7 km², where the hills break into crags. Ruins: one to
 * 4 km², an older keep, chapel or farm gone to ruin. Menhirs: one to about 5 km², about
 * as thick on the ground as the standing stones of the moors of Cornwall.
 */
export const LONE_PER_KM2 = Object.freeze({ shrine: 0.31, cave: 0.375, ruins: 0.25, menhir: 0.19 })

/**
 * Where a lone landmark stands, in meters: out of every settlement's fields and off its
 * gate's way (fields reach about 110 m from a wall), no nearer to another lone landmark
 * or a waystone than a short walk, and as far from another of its own kind as a
 * district is across, so each is the only one round about; and within a few minutes'
 * walk of a road, so a traveller can find it.
 */
export const LONE_OFF_WALLS = 250
export const LONE_APART = 300
export const LONE_SAME_KIND_APART = 1200
export const LONE_FROM_ROAD = 600

/** How near a road a lone landmark may stand, in meters: off the road's own ground. */
export const LONE_OFF_ROAD = 30

/**
 * The waystones: two rings of eight, a ring for each of the eight nights of the moon's
 * month (`LUNAR_DAYS` in `renderer/moon.js`; `tests/waystone-gates.test.mjs` holds the
 * count to it). Sixteen on any map: the gates are a ring of eight, not a density.
 */
export const WAYSTONES = 16

/**
 * Where a waystone stands, in meters. Within a few minutes' walk of a road (300 m, four
 * minutes at a walk) and off the road's own ground; out of every settlement's fields;
 * no nearer another stone than a short walk; and every settlement has one within a
 * quarter of an hour's walk (1200 m) where the map allows, the stones being the fast way
 * across a land of 10 km.
 */
export const STONE_FROM_ROAD = 300
export const STONE_OFF_ROAD = 30
export const STONE_OFF_WALLS = 150
export const STONES_APART = 500
export const STONE_SERVES = 1200

/**
 * How near a stone of each ring every settlement stands, in meters: within 3.5 km, under
 * three quarters of an hour's walk, so either ring alone serves the whole land. Pairing
 * each stone with its nearest and splitting the pairs keeps each ring spread as the
 * sixteen are.
 */
export const RING_SERVES = 3500
