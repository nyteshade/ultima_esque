// @ts-check

import { person } from '../furniture.js'
import {
  building, fountain, hedge, lamp, paving, seat, stall, statue, tree,
} from '../yard-items.js'

/**
 * The citadel's great court: the throne hall at its head, a chapel, barracks and the
 * houses of the household around a fountain, with an avenue of trees leading up from
 * the gate between hedged gardens, and guards at the gate and the hall door.
 *
 * @returns {import('../interior.js').RoomPlan} The plan.
 */
export function citadelYard() {
  const pale = '#c3bdb0'
  const roof = '#6a2f3f'

  return {
    title: 'great court',
    outdoor: true,
    w: 130,
    d: 110,
    h: 10,
    wall: pale,
    floor: '#86955f',
    items: [
      paving(0, 14, 12, 82, '#c9c1ab'),
      paving(0, -6, 110, 9, '#c9c1ab'),
      fountain(0, -6),
      building(0, -40, 38, 20, 12, { to: 'throne-hall', label: 'throne hall', wall: pale, roof }),
      building(-44, -38, 16, 16, 9, { to: 'sanctum', label: 'chapel', wall: '#d9d6cc', roof: '#4f5d7a' }),
      building(44, -38, 20, 12, 6, { to: 'great-hall', label: 'guard hall', wall: pale, roof }),
      building(-48, 8, 14, 22, 5.5, { to: 'barracks', label: 'barracks', wall: pale, roof }),
      building(48, 8, 14, 22, 5.5, { to: 'barracks', label: 'barracks', wall: pale, roof }),
      ...[-28, 28].flatMap((x) => [22, 38].map((z) =>
        building(x, z, 10, 8, 4, { to: 'cottage', label: 'house', wall: '#d8cdb4', roof }))),
      stall(-14, 2, roof),
      stall(14, 2, '#3f6f8a'),
      tree(-18, -22, 8),
      tree(18, -22, 8),
      tree(-18, 46, 7),
      tree(18, 46, 7),
      // An avenue of trees and lamps up to the fountain, with gardens laid out to
      // either side of it.
      ...[18, 30, 42].flatMap((z) => [tree(-10, z, 6.5, z * 0.01), tree(10, z, 6.5, z * 0.02)]),
      ...[12, 24, 36, 48].flatMap((z) => [lamp(-7.2, z), lamp(7.2, z)]),
      ...[-1, 1].flatMap((side) => [
        hedge(side * 25, 4, 14, 1.2),
        hedge(side * 25, 14, 14, 1.2),
        hedge(side * 32.6, 9, 1.2, 11.2),
        statue(side * 25, 9),
        seat(side * 20.5, 9, true),
        seat(side * 29.5, 9, true),
        seat(side * 9, -11.8),
        lamp(side * 30, -11.5),
        lamp(side * 50, -11.5),
      ]),
      person(-5.4, 50, Math.PI, { tunic: '#6a6f76', hose: '#4a4f56', cloak: roof }, undefined, { trade: 'guard' }),
      person(5.4, 50, Math.PI, { tunic: '#6a6f76', hose: '#4a4f56', cloak: roof }, undefined, { trade: 'guard' }),
      person(-3, -29, 0, { tunic: '#6a6f76', hose: '#4a4f56', cloak: roof }, undefined, { trade: 'guard' }),
      person(3, -29, 0, { tunic: '#6a6f76', hose: '#4a4f56', cloak: roof }, undefined, { trade: 'guard' }),
    ],
  }
}
