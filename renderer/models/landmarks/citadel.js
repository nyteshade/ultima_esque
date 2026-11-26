// @ts-check

import { model } from '../paint.js'
import { pennant, tower, wall } from './parts.js'

/**
 * A citadel three tiles wide: a walled court with west and east towers, a gatehouse
 * facing south and a tall central keep.
 *
 * @returns {import('three').BufferGeometry} The model.
 */
export function citadel() {
  const pale = '#c3bdb0'
  const roof = '#6a2f3f'

  return model([
    wall({ x: 0, z: -4, w: 26, h: 5, d: 1 }),
    wall({ x: -8, z: 4, w: 10, h: 5, d: 1 }),
    wall({ x: 8, z: 4, w: 10, h: 5, d: 1 }),
    wall({ x: -13, z: 0, w: 1, h: 5, d: 8 }),
    wall({ x: 13, z: 0, w: 1, h: 5, d: 8 }),
    wall({ x: -2.4, z: 4, w: 1.8, h: 7.5, d: 2, color: pale }),
    wall({ x: 2.4, z: 4, w: 1.8, h: 7.5, d: 2, color: pale }),
    wall({ x: 0, z: 4, w: 3, h: 2, d: 1.6, color: '#15120f', plain: true }),
    wall({ x: 0, z: -0.5, w: 7, h: 12, d: 5, color: pale }),
    ...tower({ x: 0, z: -0.5, r: 1.8, h: 17, wall: pale, roof }),
    ...tower({ x: -12, z: 0, r: 2.6, h: 12, roof }),
    ...tower({ x: 12, z: 0, r: 2.6, h: 12, roof }),
    ...tower({ x: -13, z: -4, r: 1.3, h: 7, roof }),
    ...tower({ x: 13, z: -4, r: 1.3, h: 7, roof }),
    ...pennant({ x: 0, y: 20.9, z: -0.5, color: roof }),
    ...pennant({ x: -12, y: 17.2, z: 0, color: roof }),
    ...pennant({ x: 12, y: 17.2, z: 0, color: roof }),
  ])
}
