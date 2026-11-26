// @ts-check

/**
 * @typedef {object} Made
 * @property {string} kind - Which builder made the item: `bed`, `stall`, `building`.
 * @property {unknown[]} args - What the builder was called with, as the plan wrote it:
 *   position first, in meters, then whatever else that kind takes. An argument the plan
 *   left out is missing here too, so the builder's own default stands.
 */

/**
 * Makes an item builder say what it built.
 *
 * A place's plan is a list of items, and each item is painted parts with a few plain
 * facts beside them (what blocks the way, where its light is). Nothing in an item said
 * which builder made it or with what, so a plan could be drawn and walked but not read.
 * A builder wrapped by this adds that as `made`, and changes nothing else about the item.
 *
 * @template {(...args: any[]) => object} Builder
 * @param {string} kind - The builder's name.
 * @param {Builder} build - The builder.
 * @returns {(...args: Parameters<Builder>) => ReturnType<Builder> & { made: Made }} The
 *   same builder, whose items carry `made`.
 */
export function labelled(kind, build) {
  return (...args) => /** @type {ReturnType<Builder> & { made: Made }} */ (
    { ...build(...args), made: { kind, args } }
  )
}
