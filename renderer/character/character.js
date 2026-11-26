// @ts-check

import * as THREE from 'three'
import { frameLength } from '../frame-step.js'

/** How far one full walking cycle carries the figure, in meters. */
const STRIDE = 1.5

/** Fastest the limbs cycle however fast the figure travels, in cycles per second. */
const MAX_CADENCE = 3.2

/** The lower half of a limb is this share as thick as the upper. */
const LOWER_TAPER = 0.88

/** How fast a swimmer kicks, in radians of the kick a second: nearly a kick a second. */
const KICK_RATE = 5

/** Length of a thigh and of a shin, in meters, from joint to joint. */
const LEG_HALF = 0.44

/** Thickness of a thigh, as a radius in meters. */
const LEG_RADIUS = 0.075

/** Height of a boot, in meters, from its sole to its top. */
const BOOT_HEIGHT = 0.1

/** How far below the ankle or wrist the middle of a boot or hand is, in meters. */
const END_DROP = 0.03

/** How far below the ankle a boot's sole is, in meters: to its middle, then half of it. */
const SOLE_BELOW_ANKLE = END_DROP + BOOT_HEIGHT / 2

/**
 * Length of a boot from heel to toe, in meters, and how far forward of the ankle its
 * middle is.
 */
const BOOT_LENGTH = 0.27
const BOOT_FORWARD = 0.06

/** How far a boot's heel reaches behind the ankle, in meters. */
const HEEL_BEHIND_ANKLE = BOOT_LENGTH / 2 - BOOT_FORWARD

/**
 * How far above level the thighs of someone sitting on the ground are drawn up, in
 * radians: about 35 degrees, the knees a forearm's length off the ground, as one sits by a
 * fire with the feet planted.
 */
const KNEES_UP = 0.6

/**
 * How far forward of straight down the shins of someone sitting on the ground lean, in
 * radians, so that the heels of the boots are on the ground the thighs rest on. The hips
 * are a thigh's thickness above the ground (`seatedAt`), the knees a thigh's length up
 * from there at `KNEES_UP`, and from the knee the shin and the boot's sole reach down
 * `LEG_HALF + SOLE_BELOW_ANKLE` along the shin while the heel reaches
 * `HEEL_BEHIND_ANKLE` behind it: the lean at which that lowest corner comes to the
 * ground. About 60 degrees.
 */
const SHINS_FORWARD = Math.atan2(HEEL_BEHIND_ANKLE, LEG_HALF + SOLE_BELOW_ANKLE)
  + Math.acos((LEG_RADIUS + LEG_HALF * Math.sin(KNEES_UP))
    / Math.hypot(LEG_HALF + SOLE_BELOW_ANKLE, HEEL_BEHIND_ANKLE))

/**
 * Height of the hips above the soles, in meters: a thigh, a shin and what the boot adds
 * under the ankle. It is worked out from those so that the soles are at the figure's own
 * zero, which is what gets put on the ground, whatever length the legs are given.
 */
export const HIP_HEIGHT = LEG_HALF + LEG_HALF + SOLE_BELOW_ANKLE

/**
 * How far a figure's hips come down when it sits with its thighs level, in meters. Place
 * a sitter with its own `seatedAt`.
 */
export const SITTING_DROP = 0.43

/**
 * How hard the wind is blowing on everyone's clothes, 0–1. Set it every frame: to the
 * wind out of doors, to nothing under a roof.
 */
export const clothWind = { value: 0 }

/**
 * What a figure is doing. `sitting` is on a seat, thighs level and shins hanging;
 * `sitting-on-ground` is on the ground itself, knees drawn up and boots planted. Either
 * way it is placed with `seatedAt`.
 *
 * @typedef {'ground' | 'flying' | 'swimming' | 'sitting' | 'sitting-on-ground'} Pose
 */

/**
 * @typedef {object} Character
 * @property {THREE.Group} group - The figure, standing on y = 0 and facing +z.
 * @property {(dt: number, speed: number, pose: Pose) => void} animate - Moves the limbs
 *   for a frame. `speed` is in meters per second.
 * @property {(seat: number) => number} seatedAt - Says how high to put `group` while the
 *   figure is `sitting` or `sitting-on-ground`, so that its thighs rest on a seat. `seat`
 *   is the height of what it sits on, in meters: the ground itself, for one who sits on
 *   it. The answer is in the same measure. It allows for the figure's own build, so a
 *   short sitter is not left in the air nor a tall one sunk.
 */

/**
 * Builds a jointed traveller: head, torso, arms and legs, each limb hinged at the shoulder
 * or hip and again at the elbow or knee.
 *
 * On the ground the legs and arms swing in step with the distance covered, so the feet
 * keep pace with the ground at walking speeds. In flight the figure leans forward with
 * its arms back, and under water it lies forward and kicks.
 *
 * @param {{ skin?: string, hair?: string, tunic?: string, hose?: string, cloak?: string,
 *   skirt?: boolean, hat?: 'hood' | 'straw' | 'cap', girth?: number, height?: number }}
 *   [palette] - What the figure looks like: colors, a skirt in place of bare hose, a hat
 *   or hood, and build as a share of the usual. Anything left out keeps the traveller's.
 * @returns {Character} The figure.
 */
export function createCharacter(palette = {}) {
  const group = new THREE.Group()
  const body = new THREE.Group()
  const materials = {
    skin: new THREE.MeshStandardMaterial({ color: palette.skin ?? '#d9a07a', roughness: 0.8 }),
    hair: new THREE.MeshStandardMaterial({ color: palette.hair ?? '#4a3324', roughness: 0.9 }),
    tunic: new THREE.MeshStandardMaterial({ color: palette.tunic ?? '#3f6b8a', roughness: 0.85 }),
    hose: new THREE.MeshStandardMaterial({ color: palette.hose ?? '#5a4a3a', roughness: 0.9 }),
    leather: new THREE.MeshStandardMaterial({ color: '#3a2a1e', roughness: 0.7 }),
    cloak: new THREE.MeshStandardMaterial({ color: palette.cloak ?? '#6a2f3f', roughness: 0.9 }),
    straw: new THREE.MeshStandardMaterial({ color: '#cdb45e', roughness: 0.95 }),
  }

  /**
   * @param {THREE.BufferGeometry} geometry - Shape.
   * @param {THREE.Material} material - Material.
   * @param {number} x - Offset x.
   * @param {number} y - Offset y.
   * @param {number} z - Offset z.
   * @returns {THREE.Mesh} A shadow-casting mesh.
   */
  const piece = (geometry, material, x, y, z) => {
    const mesh = new THREE.Mesh(geometry, material)

    mesh.position.set(x, y, z)
    mesh.castShadow = true

    return mesh
  }

  /**
   * Builds a two-part limb hanging from a hinge.
   *
   * @param {number} x - Hinge x.
   * @param {number} y - Hinge y.
   * @param {number} length - Length of each half, in meters, from joint to joint.
   * @param {number} radius - Thickness of the upper half, as a radius in meters. The
   *   lower half is `LOWER_TAPER` of it. Each half is a capsule that runs half its own
   *   radius past the joint at either end, so the two close over the joint between them.
   * @param {THREE.Material} upper - Material of the upper half.
   * @param {THREE.Material} lower - Material of the lower half.
   * @param {THREE.Mesh} [end] - A hand or boot to hang off the end.
   * @returns {{ root: THREE.Group, joint: THREE.Group }} The hinge and the mid joint.
   */
  const limb = (x, y, length, radius, upper, lower, end) => {
    const root = new THREE.Group()
    const joint = new THREE.Group()

    root.position.set(x, y, 0)
    joint.position.y = -length
    const lowerRadius = radius * LOWER_TAPER
    const thigh = new THREE.CapsuleGeometry(radius, length - radius, 3, 8)
    const shin = new THREE.CapsuleGeometry(lowerRadius, length - lowerRadius, 3, 8)

    root.add(piece(thigh, upper, 0, -length / 2, 0))
    joint.add(piece(shin, lower, 0, -length / 2, 0))

    if (end) {
      end.position.y += -length
      joint.add(end)
    }

    root.add(joint)
    body.add(root)

    return { root, joint }
  }

  const boot = () => piece(
    new THREE.BoxGeometry(0.13, BOOT_HEIGHT, BOOT_LENGTH),
    materials.leather,
    0,
    -END_DROP,
    BOOT_FORWARD,
  )
  const hand = () =>
    piece(new THREE.SphereGeometry(0.055, 8, 6), materials.skin, 0, -END_DROP, 0)
  const legs = [-1, 1].map((side) =>
    limb(side * 0.1, HIP_HEIGHT, LEG_HALF, LEG_RADIUS, materials.hose, materials.hose, boot()))
  const arms = [-1, 1].map((side) =>
    limb(side * 0.25, 1.48, 0.3, 0.055, materials.tunic, materials.skin, hand()))
  const cloak = piece(new THREE.BoxGeometry(0.46, 0.85, 0.05), materials.cloak, 0, 1.08, -0.15)
  let phase = 0
  let idle = Math.random() * 20
  let lean = 0

  body.add(
    piece(new THREE.CapsuleGeometry(0.19, 0.36, 4, 10), materials.tunic, 0, 1.22, 0),
    piece(new THREE.CylinderGeometry(0.2, 0.22, 0.24, 10), materials.tunic, 0, 0.94, 0),
    piece(new THREE.CylinderGeometry(0.205, 0.205, 0.06, 10), materials.leather, 0, 1.03, 0),
    piece(new THREE.CylinderGeometry(0.06, 0.07, 0.1, 8), materials.skin, 0, 1.56, 0),
    piece(new THREE.SphereGeometry(0.125, 12, 10), materials.skin, 0, 1.7, 0),
    piece(
      new THREE.SphereGeometry(0.132, 12, 8, 0, Math.PI * 2, 0, Math.PI * 0.55),
      materials.hair,
      0,
      1.71,
      -0.012,
    ),
    piece(new THREE.SphereGeometry(0.03, 6, 5), materials.skin, 0, 1.69, 0.125),
    cloak,
    piece(new THREE.SphereGeometry(0.016, 6, 5), materials.leather, -0.045, 1.72, 0.113),
    piece(new THREE.SphereGeometry(0.016, 6, 5), materials.leather, 0.045, 1.72, 0.113),
    piece(new THREE.BoxGeometry(0.05, 0.008, 0.01), materials.leather, 0, 1.655, 0.118),
  )

  if (palette.skirt) {
    body.add(piece(new THREE.CylinderGeometry(0.2, 0.34, 0.62, 12), materials.tunic, 0, 0.62, 0))
  }

  if (palette.hat === 'hood') {
    body.add(piece(new THREE.SphereGeometry(0.15, 12, 8, 0, Math.PI * 2, 0, Math.PI * 0.62),
      materials.cloak, 0, 1.71, -0.02))
  }
  else if (palette.hat === 'straw') {
    body.add(
      piece(new THREE.CylinderGeometry(0.26, 0.28, 0.02, 14), materials.straw, 0, 1.8, 0),
      piece(new THREE.CylinderGeometry(0.11, 0.13, 0.09, 12), materials.straw, 0, 1.85, 0),
    )
  }
  else if (palette.hat === 'cap') {
    body.add(piece(new THREE.CylinderGeometry(0.12, 0.135, 0.07, 12), materials.cloak, 0, 1.82, 0))
  }

  body.scale.set(palette.girth ?? 1, 1, palette.girth ?? 1)
  group.scale.setScalar(palette.height ?? 1)
  group.add(body)

  return {
    group,
    // Seated, the hips are `SITTING_DROP` below where they stand and a thigh's thickness
    // above the seat, and every length of the figure is `height` times the usual.
    seatedAt: (seat) => seat + (palette.height ?? 1) * (LEG_RADIUS - (HIP_HEIGHT - SITTING_DROP)),
    animate: (measured, speed, pose) => {
      const dt = frameLength(measured)
      const moving = Math.min(1, speed / 1.2)
      const hurry = Math.min(1, speed / 7)
      const cadence = Math.min(MAX_CADENCE, speed / STRIDE)
      // On a seat or on the ground, the body is held the same; only the legs differ.
      const seated = pose === 'sitting' || pose === 'sitting-on-ground'
      const wanted = pose === 'swimming'
        ? 1.2
        : pose === 'flying' ? 0.55 : seated ? 0.04 : 0.05 + 0.18 * hurry

      phase += cadence * Math.PI * 2 * dt
      idle += dt

      // Nobody stands quite still: a figure at rest breathes, shifts its weight from
      // foot to foot and lets its arms hang loose.
      body.rotation.z = Math.sin(idle * 0.31) * 0.025 * (1 - moving)
      lean += (wanted - lean) * Math.min(1, dt * 5)
      body.rotation.x = lean

      const swing = pose === 'ground' ? (0.5 + 0.45 * hurry) * moving : 0
      const kick = pose === 'swimming' ? 0.45 : 0
      // A swimmer kicks by the figure's own time, which the frames count out, as its
      // stride is: when no frame time passes, nothing moves.
      const beat = pose === 'swimming' ? idle * KICK_RATE : phase

      legs.forEach(({ root, joint }, index) => {
        const stride = Math.sin(beat + index * Math.PI)

        if (pose === 'sitting-on-ground') {
          // The thighs are drawn up by `KNEES_UP` and the shins lean `SHINS_FORWARD`,
          // whatever the body's own lean, which the hip is turned back by.
          root.rotation.x = -(Math.PI / 2 + KNEES_UP) - lean
          joint.rotation.x = Math.PI / 2 + KNEES_UP - SHINS_FORWARD
        }
        else {
          root.rotation.x = pose === 'sitting' ? -1.5 : -(swing + kick) * stride
          joint.rotation.x = pose === 'sitting'
            ? 1.5
            : (swing * 1.3 + kick * 0.6) * Math.max(0, -Math.cos(beat + index * Math.PI))
        }
      })
      arms.forEach(({ root, joint }, index) => {
        const stride = Math.sin(beat + (index + 1) * Math.PI)

        root.rotation.x = seated
          ? -0.55 + Math.sin(idle * 0.5 + index * 2) * 0.05
          : pose === 'ground'
            ? -swing * 0.8 * stride + Math.sin(idle * 0.9 + index * 2) * 0.04 * (1 - moving)
            : pose === 'flying' ? 0.5 : -2.6
        root.rotation.z = (index === 0 ? -1 : 1) * (pose === 'ground' ? 0.06 : 0.2)
        joint.rotation.x = seated
          ? -0.7
          : pose === 'ground' ? -0.25 - 0.6 * hurry * moving : -0.15
      })
      // A cloak streams behind a runner, and lifts and snaps in a wind.
      const blown = clothWind.value * (0.22 + 0.12 * Math.sin(idle * 6.5) * Math.sin(idle * 2.3))

      cloak.rotation.x = 0.06 + 0.5 * hurry * moving + (pose === 'flying' ? 0.5 : 0)
        + (seated ? 0 : blown)
      // Someone on a seat rises and falls a little with their breath. On the ground the
      // boots are planted, and the breath must not push them into it.
      body.position.y = pose === 'sitting-on-ground'
        ? -SITTING_DROP
        : pose === 'sitting'
          ? -SITTING_DROP + Math.sin(idle * 1.1) * 0.006
          : pose === 'ground'
            ? Math.abs(Math.sin(phase)) * 0.045 * moving + Math.sin(idle * 1.1) * 0.006
            : 0
    },
  }
}
