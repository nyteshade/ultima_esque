// @ts-check

// The figures by which a site is given its ground. Worldgen keeps other things this far
// off when it chooses a site; the precompute step grades the ground by the same figures.
// All lengths are meters.

/**
 * The steepest a settlement's ground is left inside its footprint, as rise over run:
 * 1 in 50. A paved yard is laid to fall between 1 in 60 and 1 in 40 so rain runs off it;
 * at 1 in 50 a 20 m hall's floor is 0.4 m out of the ground at its low end, which its
 * footing (0.5 m) takes without a step at the door.
 */
export const YARD_SLOPE = 1 / 50

/**
 * The steepest the ground is left under a lone landmark (a shrine, a menhir, a cave's
 * mouth): 1 in 10, the slope the models' footing depth is sized for.
 */
export const MONUMENT_SLOPE = 1 / 10

/**
 * How far beyond a settlement's footprint its platform is blended back into the natural
 * ground: 10 m, one tile. The blend is a smooth step, steepest at its middle, where it
 * adds one and a half times the mean slope. Sites are chosen on low open ground, where
 * the platform is within a meter or so of what was there, so a longer apron would only
 * take ground from the coast: on Meridian's islands every tile of it pushes a dozen
 * towns farther from where they were surveyed.
 */
export const APRON_METERS = 10

/** The same for a lone landmark: half a tile is enough round a few meters of stone. */
export const MONUMENT_APRON_METERS = 5

/**
 * The steepest slope the apron may add to the natural ground, as rise over run: 1 in 3,
 * which can still be walked up and holds grass. An earth bank stands at 1 in 2; steeper
 * is a cliff or a retaining wall.
 */
export const APRON_SLOPE = 1 / 3

/**
 * The most a settlement's platform may stand above or below the natural ground at its
 * edge, so that the apron stays under `APRON_SLOPE`: the smooth step's steepest part is
 * 1.5 times its mean, so the cut or fill is at most the apron's length times the slope
 * over 1.5, 2.22 m.
 */
export const MOST_CUT_OR_FILL = APRON_METERS * APRON_SLOPE / 1.5

/**
 * The least a settlement's ground stands above the sea, in meters. High water is 0.14 m
 * up (`TIDE_REACH` in `renderer/tide-height.js`) and the swell rides on that; the native
 * footing refuses ground under 0.4 m as wet (`DRY_ABOVE_SEA`). One meter clears both
 * with a storm's margin.
 */
export const DRY_FREEBOARD = 1

/**
 * How far from the edge of a footprint water, a river and marsh are kept when a site is
 * chosen: the apron and a tile more. Tile edges are bent by up to 6 m
 * (`warp.amplitudeTiles` 0.6 in the world's config), so a shore can lie that far inland
 * of its tile; a tile keeps the apron clear of it, and the precompute step refuses a
 * site whose grading would touch ground under the water all the same.
 */
export const WATER_KEEP_OFF_METERS = APRON_METERS + 10

/**
 * How far from the edge of a footprint hills are kept: two tiles. The hills rise from
 * the plain with their relief (`tools/relief/relief.mjs`), level at their foot, and the
 * height blur (`blurRadiusTiles` 1.5) carries the first of their rise about a tile and a
 * half out; nearer, the platform would be cut into the hillside.
 */
export const HILL_KEEP_OFF_METERS = 20

/** The same for crags and emberfields, which stand four times as high: three tiles. */
export const CRAG_KEEP_OFF_METERS = 30

/**
 * How far round a settlement's footprint the world's own trees and rocks are cleared:
 * 12 m. The widest crown in the model library is the jungle tree's, 21.7 m (see
 * `build/models/catalog.txt`), so its half is 10.9 m: a tree standing nearer would hang
 * over the wall.
 */
export const CLEARING_METERS = 12

/**
 * How far round a lone landmark the world's props are cleared: 3.5 m, the margin the
 * one-tile rule kept (0.35 tile).
 */
export const MONUMENT_CLEARING_METERS = 3.5

/**
 * Half the width of the trodden way from a gate out to the road, in meters: a cart
 * (1.6 m over its hubs) and a walker passing it, 5 m in all.
 */
export const GATE_ROAD_HALF_WIDTH = 2.5

/**
 * How far outside its wall a settlement's packed earth reaches, in meters: the strip
 * feet wear along the foot of a wall, one step of the ground's grid.
 */
export const YARD_SKIRT = 2.5
