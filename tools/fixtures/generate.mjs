// @ts-check

import { mkdir, readdir, readFile, writeFile } from 'node:fs/promises'
import path from 'node:path'
import { pathToFileURL } from 'node:url'
import { serveRootImports } from './browser-root.mjs'
import { CASES_DIR, CASES_SUFFIX, ROOT, TRACKED_DIR, UNTRACKED_DIR } from './paths.mjs'
import { renderFixture } from './render.mjs'

/**
 * Runs every case file and writes one JSON fixture per file, for the Rust tests in
 * `native/` to read. With `--check` it writes nothing and fails if a committed fixture
 * no longer matches what the JavaScript rules answer. With `--only` and a list of names
 * it runs just those case files (`--only hedge-rule,sea-ice`), for working on one rule
 * while another case file is half written.
 *
 * usage: node tools/fixtures/generate.mjs [--check] [--only <name>[,<name>…]]
 */

const check = process.argv.includes('--check')
const onlyAt = process.argv.indexOf('--only')
const only = onlyAt < 0 ? null : (process.argv[onlyAt + 1] ?? '').split(',')

// Some renderer modules import `/shared/…` as the browser does; this must come before any
// case file is imported, since a case file imports the modules it runs.
serveRootImports()

const caseFiles = (await readdir(CASES_DIR))
  .filter((file) => file.endsWith(CASES_SUFFIX))
  .filter((file) => !only || only.includes(file.slice(0, -CASES_SUFFIX.length)))
  .sort()

if (only && caseFiles.length !== only.length) {
  console.error(`--only names a case file that is not in ${path.relative(ROOT, CASES_DIR)}`)
  process.exit(1)
}

const stale = []

for (const file of caseFiles) {
  const name = file.slice(0, -CASES_SUFFIX.length)
  const generator = path.relative(ROOT, path.join(CASES_DIR, file))
  /** @type {import('./fixture-source.mjs').FixtureSource} */
  const source = (await import(pathToFileURL(path.join(CASES_DIR, file)).href)).default

  if (check && !source.tracked) {
    continue
  }

  const body = await source.build()
  const text = renderFixture(name, generator, source, body)
  const output = path.join(source.tracked ? TRACKED_DIR : UNTRACKED_DIR, `${name}.json`)
  const cases = Object.values(body.groups ?? {}).reduce((sum, list) => sum + list.length, 0)

  if (check) {
    const onDisk = await readFile(path.join(ROOT, output), 'utf8').catch(() => null)

    if (onDisk !== text) {
      stale.push(output)
    }

    continue
  }

  await mkdir(path.dirname(path.join(ROOT, output)), { recursive: true })
  await writeFile(path.join(ROOT, output), text)
  console.log(`${output.padEnd(44)} ${String(cases).padStart(6)} cases  ${text.length} bytes`)
}

if (stale.length > 0) {
  console.error(`out of date, run "npm run fixtures":\n${stale.join('\n')}`)
  process.exit(1)
}

if (check) {
  console.log('committed fixtures match the JavaScript rules')
}
