// @ts-check

import assert from 'node:assert/strict'
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..')

/**
 * Lists every JavaScript module under a folder.
 *
 * @param {string} folder - Folder to search, as an absolute path.
 * @returns {string[]} Absolute paths of the `.js` and `.mjs` files in it, at any depth.
 */
function modulesIn(folder) {
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name)

    if (statSync(path).isDirectory()) {
      return modulesIn(path)
    }

    return /\.m?js$/.test(name) ? [path] : []
  })
}

/**
 * Works out which file an import names. The browser is served the repository's folders
 * at its root, so `/shared/x.mjs` is `shared/x.mjs` here.
 *
 * @param {string} from - Absolute path of the importing file.
 * @param {string} specifier - What it imports from.
 * @returns {string | null} The absolute path, or `null` for a package such as `three`.
 */
function target(from, specifier) {
  if (specifier.startsWith('/')) {
    return join(ROOT, specifier)
  }

  return specifier.startsWith('.') ? resolve(dirname(from), specifier) : null
}

/**
 * Reads the names a module exports, following `export { … } from` no further than the
 * names themselves.
 *
 * @param {string} path - Absolute path of the module.
 * @returns {Set<string>} Every name it exports.
 */
function exportsOf(path) {
  const source = readFileSync(path, 'utf8')
  const names = new Set()

  const declared = /^export\s+(?:async\s+)?(?:function\*?|const|let|class)\s+([\w$]+)/gm

  for (const match of source.matchAll(declared)) {
    names.add(match[1])
  }

  for (const match of source.matchAll(/^export\s*\{([^}]*)\}/gm)) {
    for (const part of match[1].split(',')) {
      const name = part.trim().split(/\s+as\s+/).pop()

      if (name) {
        names.add(name)
      }
    }
  }

  return names
}

test('every name the renderer imports from its own files is exported by them', () => {
  const files = [...modulesIn(join(ROOT, 'renderer')), ...modulesIn(join(ROOT, 'shared'))]
  const problems = []
  let checked = 0

  for (const file of files) {
    const source = readFileSync(file, 'utf8')
    const statements = source.matchAll(/^(?:import|export)\s*\{([^}]*)\}\s*from\s*'([^']+)'/gm)

    for (const [, list, specifier] of statements) {
      const path = target(file, specifier)

      if (!path) {
        continue
      }

      if (!existsSync(path)) {
        problems.push(`${file.slice(ROOT.length + 1)} imports a missing file: ${specifier}`)
        continue
      }

      const offered = exportsOf(path)

      for (const part of list.split(',')) {
        const name = part.trim().split(/\s+as\s+/)[0]

        if (name) {
          checked++

          if (!offered.has(name)) {
            const where = file.slice(ROOT.length + 1)

            problems.push(`${where} imports ${name}, which ${specifier} does not export`)
          }
        }
      }
    }
  }

  assert.deepEqual(problems, [])
  assert.ok(checked > 400, `only ${checked} imported names were checked`)
})

test('every post a person is given anywhere in the renderer has lines to speak', async () => {
  const { smallTalk } = await import('../renderer/interiors/small-talk.js')
  const air = /** @type {any} */ ({ conditions: { fall: 0 }, light: { day: 1, hour: 12 } })
  const ordinary = new Set()

  for (let who = 0; who < 40; who++) {
    ordinary.add(smallTalk(who, air))
  }

  const trades = new Set()

  for (const file of modulesIn(join(ROOT, 'renderer'))) {
    for (const match of readFileSync(file, 'utf8').matchAll(/trade: '([a-z]+)'/g)) {
      trades.add(match[1])
    }
  }

  assert.ok(trades.size >= 8, `only ${trades.size} posts were found in the code`)

  for (const trade of trades) {
    const line = smallTalk(3, air, trade)

    assert.ok(!ordinary.has(line), `nobody wrote lines for a ${trade}`)
  }
})

test('every module is type-checked and small enough to read in one go', () => {
  const files = [
    ...modulesIn(join(ROOT, 'renderer')),
    ...modulesIn(join(ROOT, 'shared')),
    ...modulesIn(join(ROOT, 'tools')),
  ]
  const unchecked = []
  const long = []

  for (const file of files) {
    const source = readFileSync(file, 'utf8')
    const name = file.slice(ROOT.length + 1)

    if (!source.startsWith('// @ts-check') && !source.startsWith('#!')) {
      unchecked.push(name)
    }

    // The house rule is one thing per file. Four hundred lines is where a file has
    // plainly stopped being one thing, unless it says at the top why it must stay whole.
    if (source.split('\n').length > 400) {
      long.push(name)
    }
  }

  assert.deepEqual(unchecked, [], 'modules without // @ts-check')
  assert.deepEqual(long, [], 'modules over 400 lines')
})
