// @ts-check

/**
 * Stops unless a world is of the shape this renderer draws: a square grid that repeats
 * at its edges on both axes.
 *
 * The lookups in `shared/world-sampler.mjs` read a grid of any shape and stop at an edge
 * that does not wrap. The drawing does not: the terrain chunks, the grass, the ground
 * colour and the travellers index the grid as a square, and everything drawn is put at
 * its nearest wrapped copy (`nearestWrappedDelta`). A world of another shape would be
 * drawn wrong without a word, so it is refused here, once, before anything is built.
 * The native renderer refuses the same worlds in `native/render/src/terrain/chunk_grid.rs`.
 *
 * @param {any} manifest - The loaded world's manifest.
 * @throws {Error} Naming what was found and what this renderer draws.
 */
export function requireDrawableWorld(manifest) {
  const { wrap, vertexWidth, vertexHeight } = manifest

  if (!(wrap.x && wrap.y)) {
    throw new Error(
      `This renderer draws a map that repeats on both axes; this one has wrap x ${wrap.x}, y ${
        wrap.y}.`,
    )
  }

  if (vertexWidth !== vertexHeight) {
    throw new Error(
      `This renderer draws a square map; this one is ${vertexWidth} by ${vertexHeight} vertices.`,
    )
  }
}
