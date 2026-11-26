// @ts-check

import { readFile } from 'node:fs/promises'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import Ajv from 'ajv'
import { own } from '../../shared/own.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..')

/** Schema file for each kind of document this project validates. */
export const SCHEMAS = Object.freeze({
  tileTable: 'metadata/schema/tile-table.schema.json',
  catalog: 'metadata/schema/terrain-catalog.schema.json',
  manifest: 'metadata/schema/world-manifest.schema.json',
})

/**
 * Validates a parsed document against one of the project's schemas.
 *
 * @param {keyof typeof SCHEMAS} kind - Which schema to use.
 * @param {unknown} document - The parsed JSON document.
 * @returns {Promise<string[]>} Problems found. Empty when the document is valid.
 */
export async function validateDocument(kind, document) {
  const schema = JSON.parse(await readFile(path.join(ROOT, SCHEMAS[kind]), 'utf8'))
  const ajv = new Ajv({ allErrors: true })
  const validate = ajv.compile(schema)

  if (validate(document)) {
    return []
  }

  return (validate.errors ?? []).map((error) =>
    `${error.instancePath || '/'} ${error.message} ${JSON.stringify(error.params)}`)
}

/**
 * Checks that every terrain and landmark a tile table uses exists in the catalog.
 *
 * @param {any} tileTable - A parsed tile table.
 * @param {any} catalog - The parsed terrain catalog.
 * @returns {string[]} Problems found. Empty when every reference resolves.
 */
export function checkReferences(tileTable, catalog) {
  const problems = []

  for (const [number, entry] of Object.entries(tileTable.tiles)) {
    if (!own(catalog.terrains, entry.terrain)) {
      problems.push(`tile ${number}: terrain "${entry.terrain}" is not in the catalog`)
    }

    if (entry.landmark && !own(catalog.landmarks, entry.landmark)) {
      problems.push(`tile ${number}: landmark "${entry.landmark}" is not in the catalog`)
    }
  }

  return problems
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const read = async (/** @type {string} */ file) =>
    JSON.parse(await readFile(path.join(ROOT, file), 'utf8'))
  const catalog = await read('metadata/terrain-catalog.json')
  const tileTable = await read('metadata/games/meridian.tiles.json')
  const problems = [
    ...(await validateDocument('catalog', catalog)).map((p) => `terrain-catalog.json: ${p}`),
    ...(await validateDocument('tileTable', tileTable)).map((p) => `meridian.tiles.json: ${p}`),
    ...checkReferences(tileTable, catalog).map((p) => `meridian.tiles.json: ${p}`),
  ]

  if (problems.length > 0) {
    console.error(problems.join('\n'))
    process.exit(1)
  }

  console.log('metadata is valid')
}
