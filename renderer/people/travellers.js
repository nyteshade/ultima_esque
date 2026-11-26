// @ts-check

import { createCharacter } from '../character/character.js'
import { abedNow } from '../models/glass.js'
import { outlook } from '../weather/outlook.js'
import { GRAZER_LEGS, legSwing, MULE_NECK } from '../wildlife/grazer-gait.js'
import { lightCampfire } from './campfire.js'
import { loadPackMule } from './pack-mule.js'
import { ASLEEP_LEAN, ASLEEP_LIFT, createRoadWalkers } from './road-walkers.js'

/**
 * Puts travellers on the roads.
 *
 * Where a traveller appears, how they follow the road, camp and sleep, and how a pack
 * mule follows on its lead, is the rule in `road-walkers.js`; this builds the figures,
 * the mules and the campfires and sets each as the rule has it.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {import('three').Scene} scene - Scene to add the travellers to.
 * @param {(x: number, y: number) => number} groundAt - Height to stand at, in tiles.
 * @returns {{ update: (dt: number, x: number, y: number, day: number) => void,
 *   near: (x: number, y: number) => { x: number, y: number } | undefined,
 *   fireside: (x: number, y: number) => number }} Call `update` each frame with the frame
 *   time, the avatar's position in tiles and how much daylight there is, 0–1. `near`
 *   gives the traveller within speaking distance of a point, in tiles, if there is one.
 *   `fireside` says how loud the nearest campfire is from a point, 0–1.
 */
export function createTravellers(world, sampler, scene, groundAt) {
  const walkers = createRoadWalkers(world.manifest, sampler, groundAt)
  /** @type {Map<number, { figure: any, fire: any, mule: any }>} */
  const drawn = new Map()

  const update = (/** @type {number} */ dt, /** @type {number} */ x, /** @type {number} */ y,
    /** @type {number} */ day) => {
    const out = walkers.update(dt, x, y, day, abedNow(), outlook.fall)
    const onTheRoad = new Set(out.map((walker) => walker.id))

    for (const [id, { figure, fire, mule }] of drawn) {
      if (!onTheRoad.has(id)) {
        scene.remove(figure.group)

        if (fire) {
          scene.remove(fire.group)
        }

        if (mule) {
          scene.remove(mule.group)
        }

        drawn.delete(id)
      }
    }

    for (const walker of out) {
      if (!drawn.has(walker.id)) {
        const figure = createCharacter(walker.look)
        const mule = walker.mule ? loadPackMule(scene, walker.mule.x, walker.mule.y) : null

        scene.add(figure.group)
        drawn.set(walker.id, { figure, fire: null, mule })
      }

      const model = /** @type {{ figure: any, fire: any, mule: any }} */ (drawn.get(walker.id))
      const { group } = model.figure

      group.rotation.y = walker.turn
      group.position.set(walker.px, walker.py, walker.pz)
      model.figure.animate(
        dt,
        walker.speed,
        // By the fire there is no seat: a camper sits on the ground, knees drawn up.
        walker.seated && !walker.asleep ? 'sitting-on-ground' : 'ground',
      )
      group.rotation.order = 'YXZ'
      group.rotation.x = walker.asleep ? ASLEEP_LEAN : 0

      if (walker.asleep) {
        group.position.y += ASLEEP_LIFT
      }
      else if (walker.seated) {
        // A camper sits on the ground itself.
        group.position.y = model.figure.seatedAt(group.position.y)
      }

      if (walker.fire) {
        const { fire } = walker

        model.fire ??= lightCampfire(scene)
        model.fire.group.visible = fire.burning
        model.fire.group.position.set(fire.x, fire.y, fire.z)
        model.fire.light.intensity = fire.light
        model.fire.flame.scale.set(fire.flame[0], fire.flame[1], fire.flame[2])
      }

      if (walker.mule && model.mule) {
        const { mule } = walker

        model.mule.group.rotation.y = mule.turn
        model.mule.group.position.set(mule.px, mule.py, mule.pz)

        for (let leg = 0; leg < GRAZER_LEGS; leg++) {
          model.mule.legs[leg].rotation.x = legSwing(mule.stride, leg, mule.swing)
        }

        model.mule.neck.rotation.x = MULE_NECK
      }
    }
  }

  return { update, fireside: walkers.fireside, near: walkers.near }
}
