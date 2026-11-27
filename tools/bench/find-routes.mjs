// @ts-check

// Finds the native bench's routes over a built world by what the ground is, and writes
// them to `native/bench/routes/`, so a new survey of the world keeps every route on the
// ground its name says: over both seams, along a coast, through a forest, a town and a
// field. Each route's rule is written beside it. A route whose rule finds no ground
// stops the tool.
//
// usage: node tools/bench/find-routes.mjs [world folder] [--write]

import { readFile, writeFile } from 'node:fs/promises'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { loadWorld } from '../../shared/world-loader.mjs'
import { serveRootImports } from '../fixtures/browser-root.mjs'
import { facingTurn, toMap } from '../sites/facing.mjs'
import { diskReader } from '../precompute/writer.mjs'

// The walk finders' rules read the avatar's, whose module imports `/shared/…` as a page
// does; this must come before they are imported.
serveRootImports()

const { lookAt } = await import('../fixtures/walk-starts.mjs')
const { hedgesAt } = await import('../../renderer/hedge-rule.js')
const { createAvatar } = await import('../../renderer/avatar.js')
const { createCollision } = await import('../../renderer/collision.js')
const { createSea } = await import('../../renderer/sea.js')
const { createWorldSampler } = await import('../../shared/world-sampler.mjs')

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..')
const ROUTES = path.join(ROOT, 'native/bench/routes')

/**
 * The flight across the map as it was laid over the first Meridian, 512 tiles a side,
 * from the north-west to past the south-east corner: kept as shares of the map, so on
 * any map it crosses both seams the same way.
 */
const ACROSS_ON_FIRST = [[72, 88], [296, 248], [440, 360], [600, 420], [712, 600]]
const FIRST_SIDE = 512

/**
 * The walk through a town as it was laid in Ulwick on the first Meridian, in meters in
 * the town's own frame (across its front, and out through its gate) from its middle: up
 * the main street from inside the gate to the square, round it, out along the cross
 * street and back, and down to the gate again.
 */
const TOWN_WALK = [
  [0, 36], [0, 12], [-5, -2], [-43, -2], [-14, -2], [0, -11], [5, -2], [0, 11], [0, 33],
]

/**
 * The run through a forest as it was laid on the first Meridian, in tiles from where it
 * begins on the meadow at the forest's southern edge: north into the trees, round, and
 * out again.
 */
const FOREST_RUN = [
  [0, 0], [0, -3.7], [-3.5, -6.7], [-7, -9.2], [-8, -4.7], [-4.5, -2.7], [1, -2.9],
]

/** How far round each point of a forest run the forest must reach, in tiles. */
const FOREST_ROUND = 2

/**
 * The low flight along a coast, in tiles from a point of desert beach whose sea lies to
 * the east: south along the beach a stone's throw out, then east and north-east out to
 * the open sea.
 */
const COAST_FLIGHT = [[2.5, -15], [3, 0], [3.5, 6], [2, 16], [30, 22], [90, 14], [130, -18]]

/** How far either side of the seam the run over it goes, and its three rows, in tiles. */
const SEAM_REACH = 6
const SEAM_ROWS = [0, 3.5, 6.5]

/**
 * A run through a field: from the meadow this far west of the field's middle, through
 * the grain, and on over the meadow to as far east and the second figure more.
 */
const FIELD_REACH = 7
const FIELD_TURN = 4

/** Tiles between the places looked at for a route's anchor: every tile. */
const ROUTE_LATTICE = 1

/** How long the run over a village's fields is either way of its middle, in tiles. */
const PLOTS_REACH = 9

/**
 * @param {import('../fixtures/walk-starts.mjs').Look} look - The ground.
 * @param {number[][]} points - Waypoints, in tiles.
 * @param {(x: number, y: number) => boolean} ok - What every step must be.
 * @returns {boolean} True if every leg between them passes.
 */
function legsPass(look, points, ok) {
  return points.slice(1).every(([x, y], at) => {
    const [x0, y0] = points[at]
    const length = Math.hypot(x - x0, y - y0)

    return length === 0 || look.along(x0, y0, (x - x0) / length, (y - y0) / length, length, ok)
  })
}

/**
 * @param {import('../fixtures/walk-starts.mjs').Look} look - The ground.
 * @param {(x: number, y: number) => boolean} test - The rule a route's anchor passes.
 * @param {string} name - The route, for the error.
 * @returns {number[]} The first anchor on the map's lattice that passes.
 */
function first(look, test, name) {
  const [found] = look.places(test, [0, 0], ROUTE_LATTICE)

  if (!found) {
    throw new Error(`no ground on this world passes the rule of ${name}`)
  }

  return found
}

/** A frame of the walk a route is tried by, in seconds. */
const TRY_FRAME = 1 / 60

/**
 * How near a waypoint the tried walk must come to have reached it, in tiles, and how
 * fast it may turn toward the next, in radians a second: as the bench's pilot does
 * (`ARRIVAL_TILES` and `CAMERA_TURN_PER_SECOND` in `native/game/src/bench/route_walk.rs`),
 * which at a run turns on a circle about two tiles across, and so cannot reach a
 * waypoint that lies inside the circle it is turning on.
 */
const REACHED_WITHIN = 0.5
const TURN_PER_SECOND = Math.PI / 2

/** The longest a walked route may take, in seconds, as the routes' `mostSeconds` give. */
const MOST_SECONDS = 40

/**
 * Makes the walk a route is tried by: the browser's avatar and collision, steering
 * straight at each waypoint in turn as the bench's pilot does. Hedges, trunks and walls
 * stop it as they stop a walker.
 *
 * @param {import('../../shared/world-loader.mjs').World} world - The world.
 * @returns {(points: number[][]) => boolean} True if a walk along the waypoints, in
 *   tiles, reaches every one of them in time.
 */
function walker(world) {
  const sampler = createWorldSampler(world)
  const sea = createSea(world.manifest)
  const collision = createCollision(world, sampler, sea)

  return (points) => {
    const [x, y] = points[0]
    const avatar = createAvatar(world, sampler, collision, { x, y }, sea)
    let heading = Math.atan2(points[1][1] - y, points[1][0] - x)
    let next = 1

    for (let t = 0; t < MOST_SECONDS && next < points.length; t += TRY_FRAME) {
      const dx = points[next][0] - avatar.state.x
      const dy = points[next][1] - avatar.state.y

      if (Math.hypot(dx, dy) < REACHED_WITHIN) {
        next++
        continue
      }

      // Turned toward the waypoint no faster than the pilot turns.
      const wanted = Math.atan2(dy, dx)
      const off = Math.atan2(Math.sin(wanted - heading), Math.cos(wanted - heading))

      heading += Math.max(-TURN_PER_SECOND * TRY_FRAME, Math.min(TURN_PER_SECOND * TRY_FRAME, off))
      avatar.update(TRY_FRAME, { x: Math.cos(heading), y: -Math.sin(heading) }, true, 0, 0)
    }

    return next >= points.length
  }
}

/** @param {number} value - A coordinate. @returns {number} It, to a tenth of a tile. */
const tenth = (value) => Math.round(value * 10) / 10

const worldDir = path.resolve(ROOT, process.argv.find((arg, at) => at > 1 && !arg.startsWith('--'))
  ?? 'build/worlds/meridian')
const world = await loadWorld(diskReader(worldDir))
const look = lookAt(world)
const walkable = walker(world)
const { manifest } = world
const ts = manifest.tileSizeMeters
const dry = look.walkable
const overSea = (/** @type {number} */ x, /** @type {number} */ y) => look.meters(x, y) < 0
const is = (/** @type {string} */ id) => (/** @type {number} */ x, /** @type {number} */ y) =>
  look.terrain(x, y) === id
/** @type {Record<string, number[][]>} */
const found = {}
/** @type {Record<string, string>} */
const says = {}
/** True when every point lies on the map, not past a seam. */
const onMap = (/** @type {number[][]} */ points) => points.every(([x, y]) =>
  x >= 0 && y >= 0 && x < look.width && y < look.height)

found['across-the-map'] = ACROSS_ON_FIRST.map(([x, y]) =>
  [x / FIRST_SIDE * look.width, y / FIRST_SIDE * look.height])
says['across-the-map'] = 'Boost-speed flight across the whole of Meridian and over both wrap '
  + 'seams, on the course it took over the 5 km map kept as shares of the map: from the '
  + 'north-west south-east over the middle, east, then off the east and south edges and on '
  + 'over the seams.'

const seamY = first(look, (x, y) => SEAM_ROWS.every((row) =>
  look.along(look.width - SEAM_REACH - 1, y + row, 1, 0, 2 * SEAM_REACH + 2, dry)),
'the seam run')[1]

says['over-the-seam-on-foot'] = 'A run back and forth over Meridian\'s east seam, at the '
  + 'first place from the north where three rows of dry ground run across it, with the '
  + 'camera low behind the avatar so the far ground is in the picture: three crossings of the '
  + 'seam and two turns about.'
found['over-the-seam-on-foot'] = SEAM_ROWS.flatMap((row, at) => (at % 2 === 0
  ? [[look.width - SEAM_REACH, seamY + row], [look.width + SEAM_REACH, seamY + row]]
  : [[look.width + SEAM_REACH, seamY + row], [look.width - SEAM_REACH, seamY + row]]))

const beach = first(look, (x, y) => is('desert')(x, y) && look.meters(x, y) > 0
  && onMap(COAST_FLIGHT.map(([dx, dy]) => [x + dx, y + dy]))
  && legsPass(look, COAST_FLIGHT.map(([dx, dy]) => [x + dx, y + dy]), overSea), 'the coast flight')

says['low-along-the-coast'] = 'A low flight over the water, looking a little down, so the sea '
  + 'fills most of the picture: south along the first desert coast with its sea to the east, a '
  + 'stone\'s throw off its beach, over the shallows and the foam line, then east and '
  + 'north-east out over the open sea, never over land.'

found['low-along-the-coast'] = COAST_FLIGHT.map(([dx, dy]) => [beach[0] + dx, beach[1] + dy])

const forest = is('forest')
const edge = first(look, (x, y) => is('grass')(x, y) && forest(x, y - 1)
  && FOREST_RUN.slice(1).every(([dx, dy]) => [-1, 0, 1].every((sx) => [-1, 0, 1].every((sy) =>
    forest(x + dx + sx * FOREST_ROUND, y + dy + sy * FOREST_ROUND))))
  && onMap(FOREST_RUN.map(([dx, dy]) => [x + dx, y + dy]))
  && legsPass(look, FOREST_RUN.map(([dx, dy]) => [x + dx, y + dy]), dry)
  && walkable(FOREST_RUN.map(([dx, dy]) => [x + dx, y + dy])), 'the forest run')

says['through-a-forest'] = 'A run on foot into the first stand of forest that reaches two tiles '
  + 'round every point of the run, from the meadow at its southern edge through it and round '
  + 'toward its edge '
  + 'again, with the camera low behind the avatar so trunks pass close by and the canopy fills '
  + 'the picture: trees at every level of detail, changing level all the way.'

found['through-a-forest'] = FOREST_RUN.map(([dx, dy]) => [edge[0] + dx, edge[1] + dy])

const town = manifest.landmarks.filter((/** @type {any} */ l) => l.kind === 'town')
  .sort((/** @type {any} */ a, /** @type {any} */ b) => a.name.localeCompare(b.name))[0]
const turn = facingTurn(town.facing)

says['through-a-town-on-foot'] = `A walk on foot through the walled town of ${town.name}, the `
  + 'first town by name, laid in its own frame as the walk was laid through Ulwick on the '
  + '5 km map: up its main street from inside the gate to the market square, round it, out '
  + 'along the cross street and back, and down the main street to the gate again, with the '
  + 'camera low behind the avatar so doors, eaves and lamps pass close by.'
found['through-a-town-on-foot'] = TOWN_WALK.map(([across, out]) => {
  const off = toMap(turn, across / ts, out / ts)

  return [town.x + off.x, town.y + off.y]
})

const farm = is('farmland')
/**
 * The run through a field whose middle is at a point: from the meadow east through the
 * grain, through the gaps in its hedges, and on over the meadow beyond.
 */
const fieldRunAt = (/** @type {number} */ x, /** @type {number} */ y) => [
  [x - FIELD_REACH, y], [x, y], [x + FIELD_REACH + FIELD_TURN, y],
]
const tilled = (/** @type {number} */ tx, /** @type {number} */ ty) => farm(tx + 0.5, ty + 0.5)
/**
 * True if a run east along a row, from one point for a length in tiles, crosses no
 * hedge: the hedges between plots of farmland stop a walker (`renderer/hedge-rule.js`),
 * and a run through a field goes through their gaps.
 */
const noHedge = (
  /** @type {number} */ x0, /** @type {number} */ y, /** @type {number} */ length,
) => {
  for (let tx = Math.floor(x0) + 1; tx <= x0 + length; tx++) {
    if (hedgesAt(tilled, tx, Math.floor(y)).west) {
      return false
    }
  }

  return true
}
const fieldTest = (/** @type {number} */ reach) =>
  (/** @type {number} */ x, /** @type {number} */ y) =>
    farm(x, y) && look.along(x - reach, y, 1, 0, 2 * reach + FIELD_TURN, dry)
    && noHedge(x - reach, y, 2 * reach)
    && is('grass')(x - reach, y) && is('grass')(x + reach, y)
    && walkable(fieldRunAt(x, y))
const field = first(look, fieldTest(FIELD_REACH), 'the run through a field')
const fieldRun = fieldRunAt(field[0], field[1])

found['over-a-meadow-and-farmland'] = fieldRun
found['over-a-meadow-from-above'] = fieldRun
says['over-a-meadow-and-farmland'] = 'A run from the meadow through the standing grain of the '
  + 'first field with meadow either side of it, through the gaps in its hedges and out over '
  + 'the grass beyond, with the camera low behind the avatar so grass, flowers and '
  + 'crops fill the picture to the horizon: ground cover at its thickest.'
says['over-a-meadow-from-above'] = 'The same run through meadow and farmland as '
  + 'over-a-meadow-and-farmland.json, seen as the window shows it by default: from high '
  + 'behind the avatar, a view 11 tiles wide looking 32 degrees down: the most ground cover a '
  + 'frame draws.'

const villages = manifest.landmarks.filter((/** @type {any} */ l) => l.kind === 'village')
const plots = first(look, (x, y) => {
  const own = villages.some((/** @type {any} */ v) =>
    Math.hypot(v.x - x, v.y - y) < 3 * PLOTS_REACH)
  let fields = 0

  for (let t = -PLOTS_REACH; t <= PLOTS_REACH; t += 0.5) {
    fields += farm(x + t, y) && !farm(x + t - 0.5, y) ? 1 : 0
  }

  return own && farm(x, y) && fields >= 2
    && look.along(x - PLOTS_REACH, y, 1, 0, 2 * PLOTS_REACH, dry)
    && noHedge(x - PLOTS_REACH, y, 2 * PLOTS_REACH)
    && walkable([[x - PLOTS_REACH, y], [x + PLOTS_REACH, y]])
}, 'the run over a village\'s fields')

says['over-farmland-on-foot'] = 'A run on foot across two or more fields of the first '
  + 'village\'s farmland that a straight run crosses through the gaps in their hedges, with '
  + 'the camera low behind the avatar: '
  + 'hedges tipped along their ground, crops and the village on the skyline.'
found['over-farmland-on-foot'] = [[plots[0] - PLOTS_REACH, plots[1]], [plots[0] + PLOTS_REACH, plots[1]]]

for (const [name, points] of Object.entries(found)) {
  const file = path.join(ROUTES, `${name}.json`)
  const route = JSON.parse(await readFile(file, 'utf8'))

  const waypoints = points.map(([x, y]) => [tenth(x), tenth(y)])

  route.description = says[name]
  route.waypointsTiles = 'WAYPOINTS'
  console.log(`${name}: ${JSON.stringify(waypoints)}`)

  if (process.argv.includes('--write')) {
    // The waypoints on one line, as the routes have always been written.
    const line = `[${waypoints.map(([x, y]) => `[${x}, ${y}]`).join(', ')}]`

    await writeFile(file, `${JSON.stringify(route, null, 2).replace('"WAYPOINTS"', line)}\n`)
  }
}
