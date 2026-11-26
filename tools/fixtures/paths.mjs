// @ts-check

import path from 'node:path'
import { fileURLToPath } from 'node:url'

/** The repository root, as an absolute path. */
export const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..')

/** Where the case files live. Every `*.cases.mjs` here becomes one fixture file. */
export const CASES_DIR = path.join(ROOT, 'tools/fixtures/cases')

/** Suffix that marks a file in `CASES_DIR` as a fixture source. */
export const CASES_SUFFIX = '.cases.mjs'

/**
 * Fixtures that depend only on the rule modules. Small, committed, and the specification
 * for any other implementation of the rules.
 */
export const TRACKED_DIR = 'native/fixtures'

/**
 * Fixtures that depend on the built world in `build/`. Rebuilt on demand and, like the
 * world itself, not committed (`build/` is in `.gitignore`).
 */
export const UNTRACKED_DIR = 'build/fixtures'

/**
 * Folder of the built Meridian world, relative to the root. Mirrors `output` in
 * `metadata/config/world.meridian.json`.
 */
export const WORLD_DIR = 'build/worlds/meridian'
