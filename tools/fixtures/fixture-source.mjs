// @ts-check

/**
 * What one case file in `tools/fixtures/cases/` exports as its default.
 *
 * To cover another rule module, add one `<name>.cases.mjs` beside the others. The
 * generator finds it by its file name; nothing else needs editing.
 *
 * @typedef {object} FixtureSource
 * @property {string} module - The module the answers come from, relative to the root.
 * @property {boolean} tracked - `true` when the answers depend only on the rule module
 *   (written to `native/fixtures/` and committed); `false` when they also depend on the
 *   built world (written to `build/fixtures/`, never committed).
 * @property {() => FixtureBody | Promise<FixtureBody>} build - Runs the rules.
 */

/**
 * What a case file's `build` returns. `groups` holds the cases, one list per rule; any
 * other key is extra data the reader needs (a grid the rule was run over, say) and must
 * already be encoded with `encodeValue`.
 *
 * @typedef {{ groups?: Record<string, import('./table.mjs').FixtureCase[]> } &
 *   Record<string, unknown>} FixtureBody
 */

export {}
