// @ts-check

import * as THREE from 'three'
import { model, part } from '../paint.js'
import { roundOff } from '../round-off.js'

/**
 * A rock: a squashed, roughened lump, optionally with a glowing core showing through.
 *
 * @param {number} radius - Radius, in meters.
 * @param {number} detail - Subdivision level: 1 is lumpy, 2 is rounder.
 * @param {string} color - Rock color.
 * @param {{ sx?: number, sy?: number, ry?: number, glow?: string }} [shape] - Stretch,
 *   turn and an optional glow color.
 * @returns {THREE.BufferGeometry} The model.
 */
export function rock(radius, detail, color, shape = {}) {
  const sy = shape.sy ?? 0.7
  const parts = [
    part(new THREE.IcosahedronGeometry(radius, detail), color, {
      y: radius * sy * 0.55,
      sx: shape.sx ?? 1,
      sy,
      ry: shape.ry ?? 0,
      rough: 0.28,
      shade: 0.3,
      surface: 'stone',
    }),
  ]

  if (shape.glow) {
    parts.push(part(new THREE.IcosahedronGeometry(radius * 0.62, 0), shape.glow, {
      y: radius * sy * 0.75,
      x: radius * 0.3,
      ry: 0.7,
      rough: 0.2,
    }))
  }

  return roundOff(model(parts))
}
