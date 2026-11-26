// @ts-check

import * as THREE from 'three'
import { farmhandsOf, scarecrowOf } from './bystanders.js'
import { createCharacter } from './character/character.js'
import { standingPlace } from './chunk-place.js'
import { farmhandHeading, farmhandLook, HOE, hoeStroke } from './farmhand-work.js'
import { frameStep } from './frame-step.js'
import { lampGlass } from './models/glass.js'
import { modelMaterial } from './models/paint.js'
import { buildScarecrow } from './models/scarecrow.js'
import { FARMHANDS_UNTIL, outOfDoors } from './out-of-doors.js'
import { outlook } from './weather/outlook.js'

/** The scarecrow model, built the first time one is needed and shared after that. */
let scarecrowShape = /** @type {THREE.BufferGeometry | null} */ (null)

/**
 * Puts a village's people to work in its fields: a few figures in straw hats out among
 * the crops, bending to the hoe, and a scarecrow in another field. The people are out
 * from morning till the lamps are lit.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @param {number} cx - Chunk column the landmark is in.
 * @param {number} cy - Chunk row the landmark is in.
 * @returns {THREE.Group | null} The workers, positioned relative to the chunk's corner in
 *   meters, with `userData.tick` to call each frame with the time, or `null` if the
 *   landmark is no village or has no fields.
 */
export function buildChunkFarmhands(manifest, sampler, landmark, cx, cy) {
  const spots = farmhandsOf(manifest, sampler, landmark)

  if (spots.length === 0) {
    return null
  }

  // The workers come and go with the daylight. The scarecrow stands there always.
  const standing = new THREE.Group()
  const group = new THREE.Group()

  standing.add(group)
  const hands = spots.map(({ x, y, key }) => {
    const figure = createCharacter(farmhandLook(key))
    const hoe = new THREE.Mesh(
      new THREE.CylinderGeometry(HOE.radius, HOE.radius, HOE.length, 5),
      modelMaterial,
    )
    const place = standingPlace(manifest, sampler, cx, cy, x, y)

    hoe.position.set(HOE.x, HOE.y, HOE.z)
    hoe.rotation.x = HOE.tilt
    figure.group.add(hoe)
    figure.group.position.set(place.x, place.y, place.z)
    figure.group.rotation.order = 'YXZ'
    figure.group.rotation.y = farmhandHeading(key)
    group.add(figure.group)

    return figure
  })
  const crow = scarecrowOf(manifest, sampler, landmark)

  if (crow) {
    const scarecrow = new THREE.Mesh(scarecrowShape ??= buildScarecrow(), modelMaterial)

    const place = standingPlace(manifest, sampler, cx, cy, crow.x, crow.y)

    scarecrow.position.set(place.x, place.y, place.z)
    scarecrow.rotation.y = crow.turn
    scarecrow.castShadow = true
    standing.add(scarecrow)
  }

  let last = 0

  standing.userData.tick = (/** @type {number} */ seconds) => {
    const dt = frameStep(seconds, last)

    last = seconds
    group.visible = outOfDoors(lampGlass.emissiveIntensity, outlook.fall, FARMHANDS_UNTIL)

    if (!group.visible) {
      return
    }

    hands.forEach((figure, index) => {
      figure.animate(dt, 0, 'ground')
      figure.group.rotation.x = hoeStroke(seconds, index).lean
    })
  }

  return standing
}
