// @ts-check

// The plain rule of which way the wind blows. No imports, so this file loads under Node.
// `native/rules/src/weather/wind.rs` is the same rule in Rust.

/**
 * The way the wind blows across the world, as a unit vector on the ground (to three
 * places): `x` east and `z` south. Clouds and their shadows, rain, chimney smoke, falling
 * leaves, dust and the white horses on the sea all travel this way. How hard it blows is
 * the weather's `wind`, 0–1.
 */
export const DOWNWIND = Object.freeze({ x: 0.936, z: 0.351 })
