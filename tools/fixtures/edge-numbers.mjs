// @ts-check

/** 2 to the power 31: one past the largest signed 32-bit integer. */
const TWO_31 = 2 ** 31

/** 2 to the power 32: where unsigned 32-bit integers wrap. */
const TWO_32 = 2 ** 32

/** 2 to the power 52: from here up every double is a whole number. */
const TWO_52 = 2 ** 52

/** 2 to the power 53: from here up doubles skip odd whole numbers. */
const TWO_53 = 2 ** 53

/** The largest double below one half. Adding 0.5 to it rounds up to exactly 1. */
const BELOW_HALF = 0.49999999999999994

/**
 * Numbers that sit on the edges of JavaScript's integer conversions and rounding: signed
 * zero, halves on both sides of zero, the 32-bit limits and their neighbours, the limits
 * of whole doubles, the very large, the very small and the values that are not numbers.
 */
export const EDGE_NUMBERS = Object.freeze([
  0, -0, 1, -1, 0.5, -0.5, 1.5, -1.5, 2.5, -2.5, 0.25, -0.25, 0.75, -0.75,
  BELOW_HALF, -BELOW_HALF, 1.9, -1.9,
  TWO_31 - 1, TWO_31, TWO_31 + 0.5, TWO_31 + 1, -TWO_31, -TWO_31 - 1, -TWO_31 + 0.5,
  TWO_32 - 1, TWO_32, TWO_32 + 1, TWO_32 + 5.5, -TWO_32, -TWO_32 - 1, -TWO_32 + 1,
  TWO_52 - 0.5, TWO_52, TWO_52 + 1, -TWO_52 + 0.5, TWO_53, TWO_53 + 2, -TWO_53,
  1e21, -1e21, 1e300, -1e300, Number.MAX_VALUE, Number.MIN_VALUE, -Number.MIN_VALUE,
  NaN, Infinity, -Infinity,
])
