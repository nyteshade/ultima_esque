// @ts-check

import { float32FromLittleEndian } from './little-endian.mjs'
import { checkManifest } from './manifest-check.mjs'
import { sha256Hex } from './sha256.mjs'

/**
 * @typedef {object} World
 * @property {any} manifest - The parsed world manifest.
 * @property {Float32Array} heights - Height per vertex, in tiles above sea level.
 * @property {Uint8Array} materialIds - Four terrain indices per vertex.
 * @property {Uint8Array} materialWeights - Four weights per vertex, summing to 255.
 * @property {Uint8Array} blocked - Blocked value per vertex. 128 or more is blocked.
 * @property {Uint8Array} speed - Speed class index per vertex.
 * @property {ArrayBuffer} props - Prop records for every chunk, back to back.
 */

/** Bytes each vertex takes in the heights binary: one float32. */
const HEIGHT_BYTES = 4

/** Terrains stored per vertex: the four strongest, strongest first. */
const MATERIALS_PER_VERTEX = 4

/**
 * The materials binary holds this many equal parts: the indices, then the weights. The
 * walk binary likewise: the blocked values, then the speed classes.
 */
const HALVES = 2

/**
 * Loads a world file. Works in Node and in the browser: the caller supplies the reader.
 *
 * Nothing is taken on trust. The manifest's sizes are checked (`manifest-check.mjs`);
 * each binary must be the size the manifest gives, hash to the SHA-256 it carries, and
 * fit the grid it describes; and every terrain and speed class the grids name must be
 * one the manifest lists. `native/world/src/world.rs` makes the same checks with the
 * same messages. The heights are stored little-endian and are read so on any host.
 *
 * @param {(path: string) => Promise<ArrayBuffer>} read - Reads one file of the world by
 *   its path relative to the world folder.
 * @returns {Promise<World>} The manifest and typed views over the binary data.
 * @throws {Error} Naming what was found and what was expected.
 */
export async function loadWorld(read) {
  const manifest = JSON.parse(new TextDecoder().decode(await read('manifest.json')))

  if (manifest.format !== 'overland-world' || manifest.version !== 1) {
    throw new Error(`Unsupported world file: ${manifest.format} v${manifest.version}`)
  }

  checkManifest(manifest)

  const [heights, materials, walk, props] = await Promise.all([
    read(manifest.files.heights.path),
    read(manifest.files.materials.path),
    read(manifest.files.walk.path),
    read(manifest.files.props.path),
  ])
  const vertices = manifest.vertexWidth * manifest.vertexHeight

  for (const [name, buffer] of Object.entries({ heights, materials, walk, props })) {
    const { bytes, sha256 } = manifest.files[name]

    if (buffer.byteLength !== bytes) {
      throw new Error(`${name}: read ${buffer.byteLength} bytes, manifest says ${bytes}`)
    }

    const computed = await sha256Hex(buffer)

    if (computed !== sha256) {
      throw new Error(`${name}: SHA-256 is ${computed}, manifest says ${sha256}`)
    }
  }

  for (const [what, found, expected] of /** @type {[string, number, number][]} */ ([
    ['heights bytes', heights.byteLength, vertices * HEIGHT_BYTES],
    ['materials bytes', materials.byteLength, vertices * MATERIALS_PER_VERTEX * HALVES],
    ['walk bytes', walk.byteLength, vertices * HALVES],
  ])) {
    if (found !== expected) {
      throw new Error(`${what}: found ${found}, the manifest's sizes need ${expected}`)
    }
  }

  for (const chunk of manifest.propChunks) {
    const end = chunk.offset + chunk.count * manifest.propRecordBytes

    if (end > props.byteLength) {
      throw new Error(
        `end of a prop chunk, in bytes: found ${end}, the manifest's sizes need ${
          props.byteLength}`,
      )
    }
  }

  const world = {
    manifest,
    heights: float32FromLittleEndian(heights),
    materialIds: new Uint8Array(materials, 0, vertices * MATERIALS_PER_VERTEX),
    materialWeights: new Uint8Array(
      materials, vertices * MATERIALS_PER_VERTEX, vertices * MATERIALS_PER_VERTEX,
    ),
    blocked: new Uint8Array(walk, 0, vertices),
    speed: new Uint8Array(walk, vertices, vertices),
    props,
  }

  // Every number in the two index grids must name something the manifest lists, or a
  // rule that reads the terrain or the pace of a place would find nothing there.
  for (const [what, grid, listed] of /** @type {[string, Uint8Array, number][]} */ ([
    ['terrain', world.materialIds, manifest.terrains.length],
    ['speed class', world.speed, manifest.speedClasses.length],
  ])) {
    let largest = 0

    for (let index = 0; index < grid.length; index++) {
      largest = grid[index] > largest ? grid[index] : largest
    }

    if (largest >= listed) {
      throw new Error(`the grid names ${what} ${largest}, and the manifest lists only ${listed}`)
    }
  }

  return world
}
