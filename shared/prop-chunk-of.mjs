// @ts-check

/**
 * Finds one chunk's entry in a world manifest's list of prop chunks.
 *
 * The precompute step lists the chunks row by row, so a chunk is first looked for where
 * that puts it: a lookup that does not grow with the map, where a search of the list
 * for every chunk built grows with its square. A list in any other order is still
 * searched. `World::chunk_props` in `native/world/src/world.rs` looks the same way.
 *
 * @param {any} manifest - The world manifest.
 * @param {number} cx - The chunk's column.
 * @param {number} cy - The chunk's row.
 * @returns {{ cx: number, cy: number, offset: number, count: number } | undefined} Its
 *   entry, or `undefined` when the manifest lists no such chunk.
 */
export function propChunkOf(manifest, cx, cy) {
  const across = manifest.widthTiles / manifest.chunkTiles
  const listed = manifest.propChunks[cy * across + cx]

  return listed && listed.cx === cx && listed.cy === cy
    ? listed
    : manifest.propChunks.find((/** @type {any} */ chunk) => chunk.cx === cx && chunk.cy === cy)
}
