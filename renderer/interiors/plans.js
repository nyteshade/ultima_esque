// @ts-check

import { citadelYard } from './rooms/citadel-yard.js'
import { cottage } from './rooms/cottage.js'
import { greatHall } from './rooms/great-hall.js'
import { barracks } from './rooms/barracks.js'
import { hall } from './rooms/hall.js'
import { inn } from './rooms/inn.js'
import { keepYard } from './rooms/keep-yard.js'
import { sanctum } from './rooms/sanctum.js'
import { throneHall } from './rooms/throne-hall.js'
import { town } from './rooms/town.js'
import { villageGreen } from './rooms/village-green.js'

/**
 * Plans for every place that isn't generated. A key may carry a seed after an `@`, as in
 * `town@1234`, for plans that lay themselves out differently for each seed.
 */
export const PLANS = Object.freeze({
  town,
  village: villageGreen,
  keep: keepYard,
  citadel: citadelYard,
  hall,
  inn,
  barracks,
  cottage,
  sanctum,
  'great-hall': greatHall,
  'throne-hall': throneHall,
})
