// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { fbm, smoothstep } from '../shared/noise.mjs'
import { nearestCopy, nearestWrappedDelta, wrapCoord, wrapIndex } from '../shared/wrap.mjs'

test('nearestWrappedDelta picks the nearest copy', () => {
  assert.equal(nearestWrappedDelta(10, 5, 256), 5)
  assert.equal(nearestWrappedDelta(5, 10, 256), -5)
  assert.equal(nearestWrappedDelta(2, 254, 256), 4)
  assert.equal(nearestWrappedDelta(254, 2, 256), -4)
  assert.equal(nearestWrappedDelta(128, 0, 256), 128)
  assert.equal(nearestWrappedDelta(129, 0, 256), -127)
})

test('nearestWrappedDelta accepts a camera that has left the map', () => {
  assert.equal(nearestWrappedDelta(2, 254 + 256 * 3, 256), 4)
  assert.equal(nearestWrappedDelta(2, 254 - 256 * 3, 256), 4)
})

test('wrapIndex and wrapCoord stay inside the map', () => {
  assert.equal(wrapIndex(-1, 256), 255)
  assert.equal(wrapIndex(256, 256), 0)
  assert.equal(wrapCoord(-0.25, 256), 255.75)
  assert.equal(wrapCoord(256.5, 256), 0.5)
})

test('fractal noise repeats exactly once per map', () => {
  for (const [u, v] of [[0.1, 0.2], [0.999, 0.5], [0.37, 0.001]]) {
    const here = fbm(u, v, 64, 4, 7)

    assert.ok(Math.abs(here - fbm(u + 1, v, 64, 4, 7)) < 1e-9)
    assert.ok(Math.abs(here - fbm(u, v + 1, 64, 4, 7)) < 1e-9)
  }
})

test('wrapCoord never leaves the map, whatever the period', () => {
  // The quotient of these rounds up to a whole number, so taking that many periods off
  // overshoots: the old arithmetic answered a hair below zero.
  for (const [value, size] of [[-127.70000000000002, 0.1], [-180224.00000000003, 1.1]]) {
    const wrapped = wrapCoord(value, size)

    assert.ok(wrapped >= 0 && wrapped < size, `wrapCoord(${value}, ${size}) is ${wrapped}`)
  }

  let state = 12345
  const random = () => {
    state = (state * 1103515245 + 12345) % 2147483648

    return state / 2147483648
  }

  for (let turn = 0; turn < 200000; turn++) {
    const size = [0.1, 1.1, 2.5, 3, 7.3, 512][turn % 6]
    const value = (random() - 0.5) * size * 10 ** (turn % 9)
    const wrapped = wrapCoord(value, size)

    assert.ok(wrapped >= 0 && wrapped < size, `wrapCoord(${value}, ${size}) is ${wrapped}`)
  }

  assert.ok(Object.is(wrapCoord(-0, 256), 0), 'zero is not negative')
  assert.equal(wrapCoord(-1e-20, 256), 0)
  assert.equal(wrapCoord(1e300, 0.1) < 0.1, true)
})

test('wrapCoord has no answer without a number or without a period', () => {
  for (const [value, size] of [[NaN, 3], [Infinity, 3], [1, 0], [1, -3], [1, NaN]]) {
    assert.ok(Number.isNaN(wrapCoord(value, size)), `wrapCoord(${value}, ${size})`)
  }
})

test('fractal noise of no octaves is flat, not a number that is not one', () => {
  assert.equal(fbm(0.37, 0.001, 4, 0, 7), 0)
  assert.equal(fbm(0.5, 0.5, 64, -2, 1337), 0)
})

test('a smooth step between edges that coincide is a plain step', () => {
  assert.equal(smoothstep(3, 3, 2), 0)
  assert.equal(smoothstep(3, 3, 3), 1)
  assert.equal(smoothstep(3, 3, 4), 1)
  assert.ok(Number.isNaN(smoothstep(3, 3, NaN)))
  assert.equal(smoothstep(0, 1, 0.5), 0.5)
})

test('nearestCopy leaves a point that is already nearest exactly where it is', () => {
  assert.equal(nearestCopy(5119.25, 5121.5, 5120), 5119.25)
  assert.equal(nearestCopy(0.1 + 0.2, 0.7, 5120), 0.1 + 0.2)
  assert.equal(nearestCopy(2560, 0, 5120), 2560)
  assert.equal(nearestCopy(-2560, 0, 5120), -2560)
})

test('nearestCopy brings a point a map away to the copy beside the focus', () => {
  // The focus has crossed the east seam and been wrapped; the point was left behind.
  assert.equal(nearestCopy(5118, 3, 5120), -2)
  assert.equal(nearestCopy(2, 5117, 5120), 5122)
  assert.equal(nearestCopy(2 + 5120 * 7, 5117, 5120), 5122)
  assert.equal(nearestCopy(-5120 * 3 + 40, 10, 5120), 40)
})

test('nearestCopy moves nothing on a map of no size, nor to or from no place', () => {
  for (const period of [0, -5120, NaN, Infinity]) {
    assert.equal(nearestCopy(9000, 3, period), 9000, `period ${period}`)
  }

  assert.ok(Number.isNaN(nearestCopy(NaN, 3, 5120)))
  assert.equal(nearestCopy(9000, NaN, 5120), 9000)
  assert.equal(nearestCopy(9000, Infinity, 5120), 9000)
  assert.equal(nearestCopy(-Infinity, 3, 5120), -Infinity)
})
