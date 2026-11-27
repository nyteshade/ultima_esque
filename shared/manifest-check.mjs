// @ts-check

import { PROP_RECORD_BYTES } from './prop-record.mjs'

/**
 * The eight ways a landmark's front can look, in the order of the turn that carries a
 * front that looks south round to them. Same list as `FACINGS` in
 * `tools/sites/facing.mjs` and `Facing::ALL` in `native/world/src/manifest/facing.rs`.
 */
export const FACINGS = Object.freeze([
  'south', 'south-east', 'east', 'north-east', 'north', 'north-west', 'west', 'south-west',
])

/** An eighth of a turn, in radians: the step from one facing to the next. */
const EIGHTH_TURN = Math.PI / 4

/**
 * Stops with a message naming the entry, what it holds and what was expected.
 *
 * @param {string} name - The manifest entry.
 * @param {unknown} found - What it holds.
 * @param {string} expected - What it should hold, in words.
 * @returns {never} Always throws.
 */
function refuse(name, found, expected) {
  throw new Error(`World manifest: ${name} is ${String(found)}, expected ${expected}`)
}

/**
 * Reads which axes of a world repeat at its edges.
 *
 * @param {any} manifest - A world manifest.
 * @returns {{ x: boolean, y: boolean }} The manifest's `wrap`.
 * @throws {Error} When `wrap` does not say true or false for both axes. A lookup that
 *   guessed would read the wrong side of the map at an edge.
 */
export function wrapAxes(manifest) {
  for (const axis of /** @type {const} */ (['x', 'y'])) {
    if (typeof manifest.wrap?.[axis] !== 'boolean') {
      refuse(`wrap.${axis}`, manifest.wrap?.[axis], 'true or false')
    }
  }

  return manifest.wrap
}

/**
 * Checks the sizes in a world manifest that every rule divides by, multiplies by or
 * counts with, so that no rule is handed a tile of no size or a map of no height.
 *
 * `metadata/schema/world-manifest.schema.json` states the same bounds for one entry at a
 * time; this also holds the entries to each other, which a schema cannot. The Rust
 * loader makes the same checks in `native/world/src/manifest/check.rs`.
 *
 * @param {any} manifest - A parsed manifest whose format and version are already known.
 * @throws {Error} Naming the first entry at fault, what it holds and what was expected.
 */
export function checkManifest(manifest) {
  const { widthTiles, heightTiles, verticesPerTile, chunkTiles } = manifest

  for (const name of ['widthTiles', 'heightTiles', 'verticesPerTile', 'chunkTiles']) {
    if (!Number.isInteger(manifest[name]) || manifest[name] < 1) {
      refuse(name, manifest[name], 'a whole number of 1 or more')
    }
  }

  if (!Number.isFinite(manifest.tileSizeMeters) || manifest.tileSizeMeters <= 0) {
    refuse('tileSizeMeters', manifest.tileSizeMeters, 'a number above 0')
  }

  if (!Number.isFinite(manifest.seaLevel)) {
    refuse('seaLevel', manifest.seaLevel, 'a finite number')
  }

  wrapAxes(manifest)

  for (const [name, tiles, tilesName] of /** @type {const} */ ([
    ['vertexWidth', widthTiles, 'widthTiles'],
    ['vertexHeight', heightTiles, 'heightTiles'],
  ])) {
    if (manifest[name] !== tiles * verticesPerTile) {
      refuse(
        name, manifest[name], `${tilesName} times verticesPerTile, ${tiles * verticesPerTile}`,
      )
    }

    if (tiles % chunkTiles !== 0) {
      refuse(tilesName, tiles, `a whole number of chunks of ${chunkTiles} tiles`)
    }
  }

  if (manifest.propRecordBytes !== PROP_RECORD_BYTES) {
    refuse('propRecordBytes', manifest.propRecordBytes, String(PROP_RECORD_BYTES))
  }

  for (const landmark of manifest.landmarks ?? []) {
    const eighths = FACINGS.indexOf(landmark.facing)

    if (eighths < 0) {
      refuse('landmarks.facing', landmark.facing, `one of ${FACINGS.join(', ')}`)
    }

    if (landmark.rotation !== eighths * EIGHTH_TURN) {
      refuse(
        'landmarks.rotation', landmark.rotation,
        `the turn of its facing, ${String(eighths * EIGHTH_TURN)}`,
      )
    }

    for (const name of ['widthTiles', 'depthTiles']) {
      if (!Number.isFinite(landmark[name]) || landmark[name] <= 0) {
        refuse(`landmarks.${name}`, landmark[name], 'a number above 0')
      }
    }

    if (landmark.gate && eighths % 2 !== 0) {
      refuse('landmarks.facing', landmark.facing, 'south, east, north or west for a place with a gate')
    }
  }
}
