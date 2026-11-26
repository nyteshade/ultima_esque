// @ts-check

/**
 * Names the terrain at a point: the catalog ID of the strongest terrain of the nearest
 * vertex, such as `grass`.
 *
 * Everything that asks what the country is like at a place asks here, so a place with no
 * terrain to read is refused once, in words, instead of as a `TypeError` from wherever
 * the answer was first used. `native/rules/src/terrain_id_at.rs` refuses the same places
 * with the same messages.
 *
 * @param {any} manifest - The world manifest, for its terrain list.
 * @param {import('../shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {number} x - The point, in tiles.
 * @param {number} y - The point, in tiles.
 * @returns {string} The terrain's ID.
 * @throws {RangeError} When a coordinate is not a finite number, so there is no vertex
 *   to read, or when the grid names a terrain the manifest does not list.
 */
export function terrainIdAt(manifest, sampler, x, y) {
  const index = sampler.terrainAt(x, y)

  if (index === undefined) {
    throw new RangeError(`no terrain at (${x}, ${y}): both coordinates must be finite numbers`)
  }

  const terrain = manifest.terrains[index]

  if (!terrain) {
    throw new RangeError(
      `the grid names terrain ${index}, and the manifest lists only ${
        manifest.terrains.length} terrains`,
    )
  }

  return terrain.id
}
