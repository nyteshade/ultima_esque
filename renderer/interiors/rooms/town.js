// @ts-check

import { mulberry32 } from '/shared/rng.mjs'
import { REGIONAL } from '../climate.js'
import { person } from '../furniture.js'
import {
  building, cart, fountain, lamp, paving, stall, tree, well,
} from '../yard-items.js'
import { own } from '/shared/own.mjs'

/** Building styles a town can be built in: wall colors, roof colors and timber or stone. */
const STYLES = [
  { walls: ['#d8cdb4', '#cdbf9f', '#e0d6bf'], roofs: ['#9c4a34', '#8a3f2e', '#a85a3a'], timber: false },
  { walls: ['#c9c4b8', '#b9b3a6', '#d6d1c4'], roofs: ['#4f5d7a', '#5a6680', '#465068'], timber: false },
  { walls: ['#8a6a42', '#7a5c38', '#96744a'], roofs: ['#b89a52', '#a88a48', '#c2a45c'], timber: true },
]

const AWNINGS = ['#b5483a', '#3f6f8a', '#c9a24a', '#5a8a4a', '#7a4a7a']

/** What stallholders wear. */
const APRONS = ['#8a7a4a', '#4a6a4a', '#7a4a3a', '#3f5f7a', '#d8c9a3']

/**
 * A walled town: a main street from the gate to a market square, with rows of houses on
 * both sides, a common hall, an inn and a chapel. Every house can be entered.
 *
 * No two towns are the same. A town's seed decides its building style, which side the
 * inn and chapel stand on, which plots are built on and how big each house is, how many
 * stalls the market has, and where its trees grow.
 *
 * @param {number} [seed] - The town's seed.
 * @param {string} [climate] - The climate it stands in. Outside temperate country this
 *   decides how it is built: sandstone and flat roofs in dry country, snow-laden timber
 *   in the cold, thatch in the tropics.
 * @returns {import('../interior.js').RoomPlan} The plan.
 */
export function town(seed = 1, climate = 'temperate') {
  const rng = mulberry32(seed)
  const local = STYLES[Math.floor(rng() * STYLES.length)]
  const region = own(REGIONAL, climate)
  const style = region ?? { ...local, flat: false }
  const leafy = region?.trees ?? true
  const flip = rng() < 0.5 ? -1 : 1
  const pick = (/** @type {string[]} */ list) => list[Math.floor(rng() * list.length)]
  const houses = [-46, -32, -18, 18, 32, 46].flatMap((x) =>
    [30, 12, -8].flatMap((z) => (rng() < 0.84
      ? [building(
        x + (rng() - 0.5) * 4,
        z + (rng() - 0.5) * 4,
        7 + rng() * 3.5,
        6.5 + rng() * 2,
        3.3 + (rng() < 0.3 ? 2.9 : 0) + rng() * 0.6,
        {
          to: 'cottage',
          label: 'house',
          wall: pick(style.walls),
          roof: pick(style.roofs),
          timber: style.timber,
          flat: style.flat,
        },
      )]
      : leafy ? [tree(x + (rng() - 0.5) * 6, z + (rng() - 0.5) * 6, 5.5 + rng() * 3, rng())] : [])))
  const stalls = [[-8, 4], [8, 4], [-8, -8], [8, -8], [-10, -2]]
    .slice(0, 2 + Math.floor(rng() * 4))
    .flatMap(([x, z], index) => [
      stall(x, z, pick(AWNINGS)),
      // Whoever keeps the stall stands behind it through the day and packs up at dusk.
      person(x + 0.3, z - 1.25, 0, {
        tunic: APRONS[index % APRONS.length],
        cloak: APRONS[(index + 2) % APRONS.length],
        hat: index % 2 === 0 ? 'straw' : 'cap',
        skirt: index % 3 === 1,
        girth: 1 + 0.1 * (index % 3),
      }, undefined, { hours: [6.5, 18.5], trade: 'trader' }),
    ])
  const trees = Array.from({ length: leafy ? 3 + Math.floor(rng() * 5) : 0 }, () =>
    tree((rng() < 0.5 ? -1 : 1) * (8 + rng() * 4), 16 + rng() * 22, 5 + rng() * 3, rng()))

  return {
    title: 'town',
    outdoor: true,
    w: 116,
    d: 96,
    h: 5,
    wall: '#a9a59b',
    floor: region?.ground ?? '#6f9a47',
    bare: region?.bare ?? false,
    cold: climate === 'cold' || climate === 'boreal',
    items: [
      paving(0, 12, 9, 72),
      paving(0, -2, 100, 7),
      paving(0, -2, 26, 22, '#bdb39a'),
      rng() < 0.6 ? fountain(0, -2) : well(0, -2),
      ...stalls,
      cart(11 * flip, -3, rng() * 6),
      cart(-20 * flip, 28, rng() * 6),
      lamp(-14, 10),
      lamp(14, 10),
      lamp(-14, -14),
      lamp(14, -14),
      lamp(-6, 34),
      lamp(6, 34),
      person(-4.6, 44.5, Math.PI, { tunic: '#6a6f76', hose: '#4a4f56', cloak: '#6a2f3f' }, undefined, { trade: 'guard' }),
      person(4.6, 44.5, Math.PI, { tunic: '#6a6f76', hose: '#4a4f56', cloak: '#6a2f3f' }, undefined, { trade: 'guard' }),
      well(-24 * flip, 21),
      building(0, -36, 22, 11, 6, {
        to: 'hall', label: 'common hall', roof: region ? pick(style.roofs) : '#6a2f3f', flat: style.flat,
      }),
      building(-32 * flip, -34, 12, 12, 7, {
        to: 'sanctum', label: 'chapel', wall: '#d9d6cc', roof: '#4f5d7a',
      }),
      building(32 * flip, -34, 14, 9, 4.5, {
        to: 'inn', label: 'inn', roof: pick(style.roofs), flat: style.flat, sign: '#6a2f3f',
      }),
      ...houses,
      ...trees,
      ...(leafy ? [tree(-52, -20, 6, rng()), tree(52, -18, 7, rng())] : []),
    ],
  }
}
