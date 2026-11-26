// @ts-check

/**
 * Wraps a rule so that a call which throws is recorded instead of stopping the run. A
 * port then has to refuse the same inputs, and a fixture shows which ones they are.
 *
 * @param {(...args: any[]) => unknown} rule - The JavaScript rule under test.
 * @returns {(...args: any[]) => unknown} The rule, answering
 *   `{ throws: <error name>, message: <its words> }` where it would have thrown. The words
 *   name the value that was refused, and a port has to write that value the same way.
 */
export function catching(rule) {
  return (...args) => {
    try {
      return rule(...args)
    }
    catch (error) {
      const thrown = /** @type {Error} */ (error)

      return { throws: thrown.constructor.name, message: thrown.message }
    }
  }
}
