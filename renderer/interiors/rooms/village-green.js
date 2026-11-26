// @ts-check

import { mulberry32 } from '/shared/rng.mjs'
import { REGIONAL } from '../climate.js'
import {
  building, cart, fence, haystack, paving, plot, tree, washing, well, woodpile,
} from '../yard-items.js'
import { own } from '/shared/own.mjs'

/**
 * A village: a handful of cottages around a green with a well, behind a low wall. Its
 * seed decides how many cottages there are, where they stand and what they are roofed
 * with, so no two villages are alike.
 *
 * @param {number} [seed] - The village's seed.
 * @param {string} [climate] - The climate it stands in, which decides how it is built.
 * @returns {import('../interior.js').RoomPlan} The plan.
 */
export function villageGreen(seed = 1, climate = 'temperate') {
  const rng = mulberry32(seed)
  const region = own(REGIONAL, climate)
  const roof = region?.roofs[0] ?? (rng() < 0.7 ? '#b89a52' : '#7a4a3a')
  const timber = region?.timber ?? rng() < 0.4
  const leafy = region?.trees ?? true
  const plots = [[-22, 12], [22, 12], [-24, -10], [24, -10], [-8, -22], [10, -22], [0, 20]]
    .filter(() => rng() < 0.8)
    .slice(0, 6)

  return {
    title: 'village',
    outdoor: true,
    livestock: true,
    w: 70,
    d: 60,
    h: 2,
    wall: '#8e8a7c',
    floor: region?.ground ?? '#7aa04c',
    bare: region?.bare ?? false,
    cold: climate === 'cold' || climate === 'boreal',
    items: [
      paving(0, 14, 5, 30, '#a89a78'),
      well((rng() - 0.5) * 8, -2 + (rng() - 0.5) * 4),
      ...plots.filter(([x, z]) => Math.abs(x) > 4 || z < 10).map(([x, z]) =>
        building(
          x + (rng() - 0.5) * 4,
          z + (rng() - 0.5) * 3,
          7.5 + rng() * 2.5,
          6.5 + rng(),
          3.1 + rng() * 0.5,
          {
            to: 'cottage',
            label: 'cottage',
            wall: region?.walls[0] ?? (timber ? '#8a6a42' : '#c8b996'),
            roof,
            timber,
            flat: region?.flat ?? false,
          },
        )),
      plot(-26, -4, 7, 5),
      plot(27, 10, 6, 6),
      washing(-17, -14, 5),
      washing(19, 18, 4),
      woodpile(-22, 12),
      woodpile(24, -6),
      cart(10, 18, rng() * 6),
      haystack(-30, 22),
      haystack(-27, 25),
      haystack(30, -24),
      fence(-14, 26, 12),
      fence(16, 26, 12),
      ...Array.from({ length: leafy ? 2 + Math.floor(rng() * 4) : 0 }, () =>
        tree((rng() - 0.5) * 24, (rng() - 0.5) * 12, 5 + rng() * 3, rng())),
      ...(leafy ? [tree(30, 24, 5, rng())] : []),
    ],
  }
}
