// @ts-check

/**
 * Takes out of a value every entry of an object whose value is `undefined`, at any
 * depth, so that an option a plan left out and one it passed as `undefined` read the
 * same. Lists keep their length: a skipped argument stays a gap.
 *
 * @param {unknown} value - A plain value: numbers, strings, lists and objects of them.
 * @returns {unknown} The same value without the empty entries.
 */
export function withoutGaps(value) {
  if (Array.isArray(value)) {
    return value.map(withoutGaps)
  }

  if (typeof value === 'object' && value !== null) {
    return Object.fromEntries(Object.entries(value)
      .filter(([, inner]) => inner !== undefined)
      .map(([key, inner]) => [key, withoutGaps(inner)]))
  }

  return value
}

/**
 * Reads the plain facts of one item of a plan: which builder made it, and what the place
 * goes by. Its painted parts and leaves are left out.
 *
 * @param {any} item - The item, from a builder of `renderer/interiors/furniture.js` or
 *   `yard-items.js`.
 * @returns {{ call: unknown[], facts: unknown }} `call` is the builder's name and what it
 *   was called with; `facts` is everything else that is not for drawing.
 */
export function itemFacts(item) {
  const { collider, light, lamp, paved, smoke, door, person } = item

  return {
    call: /** @type {unknown[]} */ (withoutGaps([item.made.kind, item.made.args])),
    facts: withoutGaps({
      kind: item.made.kind, collider, light, lamp, paved, smoke, door, person,
    }),
  }
}

/**
 * Reads the plain facts of a place's plan.
 *
 * @param {import('../../renderer/interiors/interior.js').RoomPlan} plan - The plan.
 * @returns {{ calls: unknown[][], facts: object }} `calls` is the builder call behind
 *   each item, in order; `facts` is the plan with each item's facts in place of the item.
 */
export function planFacts(plan) {
  const items = plan.items.map(itemFacts)

  return {
    calls: items.map((item) => item.call),
    facts: {
      title: plan.title,
      outdoor: Boolean(plan.outdoor),
      w: plan.w,
      d: plan.d,
      h: plan.h,
      wall: plan.wall,
      floor: plan.floor,
      planks: Boolean(plan.planks),
      bare: Boolean(plan.bare),
      cold: Boolean(plan.cold),
      livestock: Boolean(plan.livestock),
      items: items.map((item) => item.facts),
    },
  }
}

/**
 * Makes the `blocked` of a made-up yard: a walled rectangle with boxes standing in it.
 *
 * @param {number} halfW - Half the yard's width, in meters.
 * @param {number} halfD - Half the yard's depth, in meters.
 * @param {number[][]} boxes - Each box as `[x, z, halfWidth, halfDepth]`, in meters.
 * @returns {(x: number, z: number) => boolean} True outside the walls and inside a box.
 */
export function boxedYard(halfW, halfD, boxes) {
  return (x, z) => Math.abs(x) > halfW || Math.abs(z) > halfD
    || boxes.some(([bx, bz, hw, hd]) => Math.abs(x - bx) < hw && Math.abs(z - bz) < hd)
}

/**
 * The planned places a fixture sweeps: every kind, with enough seeds to meet each choice
 * a seed makes, and every climate for the kinds built by climate.
 *
 * @returns {[string, number, string | undefined][]} Each as `[kind, seed, climate]`.
 */
export function sweptPlaces() {
  const seeds = [0, 1, 2, 3, 4, 5, 7, 11, 42, 311, 1234, 65535, 2147483648, 4294967295]
  const climates = [undefined, 'temperate', 'arid', 'boreal', 'cold', 'tropic']
  /** @type {[string, number, string | undefined][]} */
  const places = []

  for (const kind of ['cottage', 'barracks', 'inn']) {
    places.push(.../** @type {[string, number, undefined][]} */ (
      seeds.map((seed) => [kind, seed, undefined])))
  }

  for (const kind of ['town', 'village']) {
    for (const climate of climates) {
      places.push(.../** @type {[string, number, string | undefined][]} */ (
        seeds.slice(0, climate ? 3 : 8).map((seed) => [kind, seed, climate])))
    }
  }

  for (const kind of ['keep', 'citadel', 'hall', 'sanctum', 'great-hall', 'throne-hall']) {
    places.push([kind, 1, undefined])
  }

  return places
}
