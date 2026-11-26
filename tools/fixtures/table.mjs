// @ts-check

import { encodeValue } from './encode.mjs'

/**
 * @typedef {object} FixtureCase
 * @property {unknown[]} args - What the rule was called with, encoded.
 * @property {unknown} result - What it answered, encoded.
 */

/**
 * Calls a rule once per input and records what went in and what came out.
 *
 * @param {(...args: any[]) => unknown} rule - The JavaScript rule under test.
 * @param {unknown[][]} inputs - One argument list per call.
 * @returns {FixtureCase[]} One case per input, in the same order.
 */
export function table(rule, inputs) {
  return inputs.map((args) => ({
    args: /** @type {unknown[]} */ (encodeValue(args)),
    result: encodeValue(rule(...args)),
  }))
}
