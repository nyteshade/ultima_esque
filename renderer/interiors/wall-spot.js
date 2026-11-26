// @ts-check

/** Turns that face a window out of each side of a building, about the vertical axis. */
export const FACING = Object.freeze({
  south: 0,
  east: Math.PI / 2,
  north: Math.PI,
  west: -Math.PI / 2,
})

/**
 * Finds a point given relative to a place on a wall, however the wall is turned. The
 * offsets are given as if the wall faced south: `lx` along it, `ly` up, `lz` out of it.
 *
 * @param {number} x - The place's x, in meters.
 * @param {number} y - The place's y, in meters.
 * @param {number} z - The place's z, in meters.
 * @param {number} turn - Which way the wall faces, from `FACING`, in radians.
 * @param {number} lx - How far along the wall, in meters.
 * @param {number} ly - How far up, in meters.
 * @param {number} lz - How far out from the wall, in meters.
 * @returns {{ x: number, y: number, z: number }} The point, in meters.
 */
export function wallSpot(x, y, z, turn, lx, ly, lz) {
  const cos = Math.cos(turn)
  const sin = Math.sin(turn)

  return { x: x + lx * cos + lz * sin, y: y + ly, z: z - lx * sin + lz * cos }
}
