// @ts-check

import { labelled } from './labelled.js'
import { building as buildingBuilder } from './yard/building.js'
import { cart as cartBuilder } from './yard/cart.js'
import { fence as fenceBuilder } from './yard/fence.js'
import { fountain as fountainBuilder } from './yard/fountain.js'
import { haystack as haystackBuilder } from './yard/haystack.js'
import { hedge as hedgeBuilder } from './yard/hedge.js'
import { lamp as lampBuilder } from './yard/lamp.js'
import { paving as pavingBuilder } from './yard/paving.js'
import { plot as plotBuilder } from './yard/plot.js'
import { seat as seatBuilder } from './yard/seat.js'
import { stall as stallBuilder } from './yard/stall.js'
import { statue as statueBuilder } from './yard/statue.js'
import { tree as treeBuilder } from './yard/tree.js'
import { washing as washingBuilder } from './yard/washing.js'
import { well as wellBuilder } from './yard/well.js'
import { woodpile as woodpileBuilder } from './yard/woodpile.js'

/**
 * Everything an open-air place such as a town can be built from. Each item is built by
 * its own file in `yard/`; this file gathers them so a plan can import what it needs
 * from one place, and has each say what it built (`made`), so a plan can be read as well
 * as drawn.
 */

export const building = labelled('building', buildingBuilder)

export const cart = labelled('cart', cartBuilder)

export const fence = labelled('fence', fenceBuilder)

export const fountain = labelled('fountain', fountainBuilder)

export const haystack = labelled('haystack', haystackBuilder)

export const hedge = labelled('hedge', hedgeBuilder)

export const lamp = labelled('lamp', lampBuilder)

export const paving = labelled('paving', pavingBuilder)

export const plot = labelled('plot', plotBuilder)

export const seat = labelled('seat', seatBuilder)

export const stall = labelled('stall', stallBuilder)

export const statue = labelled('statue', statueBuilder)

export const tree = labelled('tree', treeBuilder)

export const washing = labelled('washing', washingBuilder)

export const well = labelled('well', wellBuilder)

export const woodpile = labelled('woodpile', woodpileBuilder)
