// @ts-check

/**
 * Looks a key up in a plain object used as a table, and finds only what the table itself
 * lists.
 *
 * `table[key]` also finds what every object inherits: `table['constructor']` is a
 * function and `table['__proto__']` an object, whatever the table lists. Use this
 * wherever the key comes from data (a terrain ID, a landmark's kind, a model's name, a
 * calling) instead of being written in the code.
 *
 * @template T
 * @param {Record<string, T>} table - The table.
 * @param {string | undefined} key - The key to look up.
 * @returns {T | undefined} The entry, or `undefined` when the table lists none by that
 *   name.
 */
export function own(table, key) {
  return key !== undefined && Object.hasOwn(table, key) ? table[key] : undefined
}
