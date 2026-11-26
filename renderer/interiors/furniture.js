// @ts-check

import { labelled } from './labelled.js'
import { altar as altarBuilder } from './furniture/altar.js'
import { banner as bannerBuilder } from './furniture/banner.js'
import { barrel as barrelBuilder } from './furniture/barrel.js'
import { bed as bedBuilder } from './furniture/bed.js'
import { bench as benchBuilder } from './furniture/bench.js'
import { bones as bonesBuilder } from './furniture/bones.js'
import { boulder as boulderBuilder } from './furniture/boulder.js'
import { brazier as brazierBuilder } from './furniture/brazier.js'
import { candle as candleBuilder } from './furniture/candle.js'
import { cat as catBuilder } from './furniture/cat.js'
import { chest as chestBuilder } from './furniture/chest.js'
import { counter as counterBuilder } from './furniture/counter.js'
import { crate as crateBuilder } from './furniture/crate.js'
import { hearth as hearthBuilder } from './furniture/hearth.js'
import { mushrooms as mushroomsBuilder } from './furniture/mushrooms.js'
import { person as personBuilder } from './furniture/person.js'
import { pillar as pillarBuilder } from './furniture/pillar.js'
import { rack as rackBuilder } from './furniture/rack.js'
import { rug as rugBuilder } from './furniture/rug.js'
import { sconce as sconceBuilder } from './furniture/sconce.js'
import { shelves as shelvesBuilder } from './furniture/shelves.js'
import { stalagmite as stalagmiteBuilder } from './furniture/stalagmite.js'
import { stool as stoolBuilder } from './furniture/stool.js'
import { table as tableBuilder } from './furniture/table.js'
import { tableware as tablewareBuilder } from './furniture/tableware.js'
import { throne as throneBuilder } from './furniture/throne.js'
import { tomb as tombBuilder } from './furniture/tomb.js'

/**
 * Everything a room or dungeon can be furnished with. Each item is built by its own file
 * in `furniture/`; this file gathers them so a room plan can import what it needs from
 * one place, and has each say what it built (`made`), so a plan can be read as well as
 * drawn.
 */

/** @typedef {import('./furniture/common.js').Item} Item */

export const altar = labelled('altar', altarBuilder)

export const banner = labelled('banner', bannerBuilder)

export const barrel = labelled('barrel', barrelBuilder)

export const bed = labelled('bed', bedBuilder)

export const bench = labelled('bench', benchBuilder)

export const bones = labelled('bones', bonesBuilder)

export const boulder = labelled('boulder', boulderBuilder)

export const brazier = labelled('brazier', brazierBuilder)

export const candle = labelled('candle', candleBuilder)

export const cat = labelled('cat', catBuilder)

export const chest = labelled('chest', chestBuilder)

export const counter = labelled('counter', counterBuilder)

export const crate = labelled('crate', crateBuilder)

export const hearth = labelled('hearth', hearthBuilder)

export const mushrooms = labelled('mushrooms', mushroomsBuilder)

export const person = labelled('person', personBuilder)

export const pillar = labelled('pillar', pillarBuilder)

export const rack = labelled('rack', rackBuilder)

export const rug = labelled('rug', rugBuilder)

export const sconce = labelled('sconce', sconceBuilder)

export const shelves = labelled('shelves', shelvesBuilder)

export const stalagmite = labelled('stalagmite', stalagmiteBuilder)

export const stool = labelled('stool', stoolBuilder)

export const table = labelled('table', tableBuilder)

export const tableware = labelled('tableware', tablewareBuilder)

export const throne = labelled('throne', throneBuilder)

export const tomb = labelled('tomb', tombBuilder)
