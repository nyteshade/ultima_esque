// @ts-check

/**
 * Stops the run unless enough recorded cases are of each kind a fixture is meant to
 * hold, so a change to the made-up world or to the inputs cannot quietly leave a branch
 * of a rule untested.
 *
 * @param {string} group - The group's name, for the message.
 * @param {import('./table.mjs').FixtureCase[]} cases - The recorded cases, encoded.
 * @param {Record<string, [number, (result: any, args: any[]) => boolean]>} kinds - For
 *   each kind of case, the fewest there must be and how to tell one.
 * @returns {import('./table.mjs').FixtureCase[]} The same cases.
 */
export function covering(group, cases, kinds) {
  for (const [kind, [fewest, isOne]] of Object.entries(kinds)) {
    const found = cases.filter((entry) => isOne(entry.result, entry.args)).length

    if (found < fewest) {
      throw new Error(`${group}: ${found} cases where ${kind}, and the fixture needs ${fewest}`)
    }
  }

  return cases
}
