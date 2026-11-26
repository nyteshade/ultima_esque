// @ts-check

// The plain rule of which cells of ground cover are kept as the focus moves: which are
// thrown away for being out of range and which are filled this frame. `grass.js` draws
// the cells. No imports, so it loads under Node.
// `native/rules/src/grass/grass_cells.rs` is the same rule in Rust.


/** How far from the focus ground cover is drawn, in meters. */
export const RADIUS = 64

/** Most cells built in one frame, so fast travel doesn't stall a frame. */
export const BUILDS_PER_FRAME = 10

/**
 * Cells are filled this many cells beyond the radius, so that a cell is there before any
 * of it comes within the radius.
 */
export const FILL_MARGIN_CELLS = 1

/**
 * A cell is kept until it is this many cells beyond where cells are filled, so that
 * stepping back and forth over a cell's edge does not throw cells away and fill them
 * again.
 */
export const KEEP_MARGIN_CELLS = 1

/**
 * @typedef {object} CellPlace
 * @property {string} key - The cell's name, the same for as long as it is kept.
 * @property {number} ix - The cell's column: its west edge is `ix` cell widths east. Not
 *   wrapped.
 * @property {number} iz - The cell's row: its north edge is `iz` cell depths south. Not
 *   wrapped.
 */

/**
 * Creates the rule of which cells of ground cover there are.
 *
 * @param {import('./grass-cover.js').GrassCell} cell - The size of one cell on this map,
 *   from `grassCell` of `grass-cover.js`.
 * @returns {{ step: (x: number, z: number) => { dropped: CellPlace[], built: CellPlace[] },
 *   count: () => number }} `step` takes the focus in meters, which doesn't need to be
 *   wrapped, and gives the cells to throw away and the cells to fill this frame, nearest
 *   row first; a focus that is not a finite place changes nothing. `count` is how many
 *   cells are kept.
 */
export function createGrassCells(cell) {
  /** @type {Map<string, CellPlace>} */
  const cells = new Map()
  // How many cells out from the focus's own are filled, east and west, north and south.
  const reachX = Math.ceil(RADIUS / cell.width) + FILL_MARGIN_CELLS
  const reachZ = Math.ceil(RADIUS / cell.depth) + FILL_MARGIN_CELLS

  return {
    count: () => cells.size,
    step: (x, z) => {
      const cx = Math.floor(x / cell.width)
      const cz = Math.floor(z / cell.depth)
      /** @type {CellPlace[]} */
      const dropped = []
      /** @type {CellPlace[]} */
      const built = []

      // Nothing grows round a focus that is nowhere, and counting cells up to an endless
      // column would never end.
      if (!Number.isFinite(cx) || !Number.isFinite(cz)) {
        return { dropped, built }
      }

      for (const kept of cells.values()) {
        if (Math.abs(kept.ix - cx) > reachX + KEEP_MARGIN_CELLS
          || Math.abs(kept.iz - cz) > reachZ + KEEP_MARGIN_CELLS) {
          dropped.push(kept)
        }
      }

      for (const gone of dropped) {
        cells.delete(gone.key)
      }

      // Counted by whole steps, each cell worked out from its number: far enough from the
      // start of the map, adding one to a column gives the same column again.
      for (let row = 0; row <= reachZ * 2 && built.length < BUILDS_PER_FRAME; row++) {
        for (let column = 0; column <= reachX * 2 && built.length < BUILDS_PER_FRAME; column++) {
          const ix = cx - reachX + column
          const iz = cz - reachZ + row
          const key = `${ix},${iz}`

          if (!cells.has(key)) {
            const filled = { key, ix, iz }

            cells.set(key, filled)
            built.push(filled)
          }
        }
      }

      return { dropped, built }
    },
  }
}
