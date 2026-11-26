// @ts-check

import { createHash } from 'node:crypto'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import path from 'node:path'
import { float32ToLittleEndian } from '../../shared/little-endian.mjs'
import { PROP_RECORD_BYTES } from '../../shared/prop-record.mjs'

/**
 * @param {Uint8Array | Buffer | string} bytes - Data to hash.
 * @returns {string} Lowercase hex SHA-256.
 */
export function sha256(bytes) {
  return createHash('sha256').update(bytes).digest('hex')
}

/**
 * Joins byte arrays into one.
 *
 * @param {Uint8Array[]} parts - Arrays to join, in order.
 * @returns {Uint8Array} One array holding every part back to back.
 */
function concat(parts) {
  const out = new Uint8Array(parts.reduce((total, part) => total + part.length, 0))
  let offset = 0

  for (const part of parts) {
    out.set(part, offset)
    offset += part.length
  }

  return out
}

/**
 * Writes a world file: four binaries plus a manifest with checksums.
 *
 * The output has no timestamps, so the same inputs give byte-identical files.
 *
 * @param {string} dir - Output folder. Created if missing.
 * @param {import('./pipeline.mjs').BuiltWorld} built - Output of the precompute pipeline.
 * @returns {Promise<any>} The manifest that was written.
 */
export async function writeWorld(dir, built) {
  const binaries = {
    heights: {
      path: 'heights.f32',
      format: 'Float32 little-endian, row-major, tiles above sea level',
      data: float32ToLittleEndian(built.heights),
    },
    materials: {
      path: 'materials.u8',
      format: 'Uint8: 4 terrain indices per vertex for all vertices, then 4 weights per vertex',
      data: concat([built.materialIds, built.materialWeights]),
    },
    walk: {
      path: 'walk.u8',
      format: 'Uint8: blocked value per vertex for all vertices, then speed class per vertex',
      data: concat([built.blocked, built.speed]),
    },
    props: {
      path: 'props.bin',
      format: 'Records of 10 bytes, grouped by chunk; see shared/prop-record.mjs',
      data: concat(built.propChunks),
    },
  }
  /** @type {Record<string, any>} */
  const files = {}
  const propChunks = []
  let offset = 0

  built.propChunks.forEach((chunk, index) => {
    propChunks.push({
      cx: index % built.chunksPerSide,
      cy: Math.floor(index / built.chunksPerSide),
      offset,
      count: chunk.length / PROP_RECORD_BYTES,
    })
    offset += chunk.length
  })

  await mkdir(dir, { recursive: true })

  for (const [name, binary] of Object.entries(binaries)) {
    await writeFile(path.join(dir, binary.path), binary.data)
    files[name] = {
      path: binary.path,
      bytes: binary.data.length,
      sha256: sha256(binary.data),
      format: binary.format,
    }
  }

  const manifest = {
    ...built.manifest,
    files,
    propChunks,
    propRecordBytes: PROP_RECORD_BYTES,
  }

  await writeFile(path.join(dir, 'manifest.json'), `${JSON.stringify(manifest, null, 2)}\n`)

  return manifest
}

/**
 * Makes a reader for `loadWorld` that reads a world folder from disk.
 *
 * @param {string} dir - The world folder.
 * @returns {(file: string) => Promise<ArrayBuffer>} The reader.
 */
export function diskReader(dir) {
  return async (file) => {
    const buffer = await readFile(path.join(dir, file))

    return /** @type {ArrayBuffer} */ (
      buffer.buffer.slice(buffer.byteOffset, buffer.byteOffset + buffer.byteLength)
    )
  }
}
