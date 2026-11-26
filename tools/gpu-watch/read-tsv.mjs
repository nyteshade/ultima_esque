// @ts-check

import { readFileSync } from 'node:fs'

/**
 * Reads a tab-separated file whose first line names the columns.
 *
 * @param {string} path
 * @param {string[]} needed Columns the file must have; a file without one is refused, naming it.
 * @returns {Record<string, string>[]} One object per line after the first, by column name.
 */
export function readTsv(path, needed) {
  const lines = readFileSync(path, 'utf8').split('\n').filter((line) => line !== '')
  const columns = (lines[0] ?? '').split('\t')

  for (const column of needed) {
    if (!columns.includes(column)) {
      throw new Error(`${path} has no "${column}" column; its columns are: ${columns.join(', ')}`)
    }
  }

  return lines.slice(1).map((line) => {
    const cells = line.split('\t')

    return Object.fromEntries(columns.map((column, index) => [column, cells[index] ?? '']))
  })
}
