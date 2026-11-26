// @ts-check

import * as THREE from 'three'
import {
  modelWorldMatrix, positionLocal, positionView, screenUV, sin, smoothstep, time, uniform,
  vec2, vec3, vec4,
} from 'three/tsl'
import { mulberry32 } from '/shared/rng.mjs'
import { SOLID, SPRITES, createFoliageTexture } from '../textures/foliage-texture.js'

/**
 * Shared material for leaves, needles and fronds. The sprite's transparency cuts each
 * flat card down to the shape of the foliage drawn on it. Foliage moves in the wind: a
 * whole crown heaves slowly, more the higher it is, and each cluster flutters.
 */
export const foliageMaterial = new THREE.MeshStandardNodeMaterial({
  map: createFoliageTexture(),
  alphaTest: 0.38,
  vertexColors: true,
  roughness: 0.8,
  metalness: 0,
})

/** How hard the wind is blowing through the leaves, 0–1. Set it every frame. */
export const foliageWind = uniform(0.2)

const place = modelWorldMatrix.mul(vec4(positionLocal, 1)).xyz
const flutter = sin(time.mul(2.3).add(place.x.mul(0.9)).add(place.z.mul(0.7)).add(place.y))
const heave = sin(time.mul(0.8).add(place.x.mul(0.11)).add(place.z.mul(0.07)))
const reach = positionLocal.y.max(0).mul(0.05)

/** How far the camera is from what it is looking at, in meters. Set it every frame. */
export const foliageFocus = uniform(20)

// Leaves that would hide what the camera is looking at are cut away: a window opens in
// any foliage that stands nearer than the subject and in front of the middle of the
// screen. Leaves right against the lens go too.
const depth = positionView.z.negate()
const offCenter = screenUV.sub(0.5).mul(vec2(1.7, 1)).length()
const inFront = smoothstep(foliageFocus.sub(3), foliageFocus.sub(1), depth)

// From far off a tree is too small on screen to hide anything, and cutting a hole in it
// only bares its trunk, so the window closes as the camera pulls back.
const distant = smoothstep(22, 48, foliageFocus)

// Pulled back like that, the camera can still end up beside a tree, whose crown would
// then fill a corner of the picture. So the distance inside which leaves are dropped
// grows with the camera's own distance from its subject.
const nearFrom = distant.mul(foliageFocus.mul(0.15).sub(0.6)).add(0.6)
const nearTo = distant.mul(foliageFocus.mul(0.4).sub(2.4)).add(2.4)

foliageMaterial.opacityNode = smoothstep(nearFrom, nearTo, depth)
  .mul(smoothstep(0.17, 0.36, offCenter).max(inFront).max(distant))

foliageMaterial.positionNode = positionLocal.add(vec3(
  heave.mul(reach).mul(foliageWind.mul(2.2).add(0.25))
    .add(flutter.mul(0.035).mul(foliageWind.add(0.2))),
  flutter.mul(0.02).mul(foliageWind.add(0.2)),
  heave.mul(reach).mul(0.6).mul(foliageWind.mul(2.2).add(0.25)),
))

/**
 * @typedef {object} Card
 * @property {THREE.Vector3} origin - Middle of the card, or of its base edge if `rooted`.
 * @property {THREE.Vector3} across - Half the card's width, as a vector.
 * @property {THREE.Vector3} along - The card's length, as a vector. A card that is not
 *   rooted extends half of this to each side of its origin.
 * @property {THREE.Vector3} normal - Lighting normal for the whole card. Pointing it out
 *   from the middle of a crown lights the crown like one rounded mass.
 * @property {keyof typeof SPRITES} sprite - Which foliage sprite to show.
 * @property {THREE.Color} color - Card color. It multiplies the sprite.
 * @property {boolean} [rooted] - True to grow the card from its origin, as a bough does.
 */

/**
 * Collects flat foliage cards into one geometry.
 *
 * Every card is added twice, once facing each way, and both copies share the same normal.
 * A card therefore looks the same from the back as from the front, instead of going dark.
 *
 * @returns {{ card: (card: Card) => void,
 *   solid: (shape: THREE.BufferGeometry, color: THREE.Color) => void,
 *   geometry: () => THREE.BufferGeometry }} `card` adds one card. `solid` adds a whole
 *   shape in plain leaf color, with no holes in it: the dim inside of a crown, which has
 *   to be cut away along with the leaves round it when they hide what the camera is
 *   looking at. `geometry` returns everything added so far.
 */
export function createFoliageBuilder() {
  /** @type {number[]} */
  const positions = []
  /** @type {number[]} */
  const normals = []
  /** @type {number[]} */
  const colors = []
  /** @type {number[]} */
  const uvs = []
  const corner = new THREE.Vector3()

  return {
    card: ({ origin, across, along, normal, sprite, color, rooted = false }) => {
      const [u0, u1] = SPRITES[sprite]
      const quad = [[-1, 0], [1, 0], [1, 1], [-1, 0], [1, 1], [-1, 1]]

      for (const [side, lengthwise] of [...quad, ...quad.toReversed()]) {
        corner.copy(origin)
          .addScaledVector(across, side)
          .addScaledVector(along, rooted ? lengthwise : lengthwise - 0.5)
        positions.push(corner.x, corner.y, corner.z)
        normals.push(normal.x, normal.y, normal.z)
        colors.push(color.r, color.g, color.b)
        uvs.push(side < 0 ? u0 : u1, lengthwise)
      }
    },
    solid: (shape, color) => {
      const flat = shape.index ? shape.toNonIndexed() : shape
      const position = flat.getAttribute('position')
      const normal = flat.getAttribute('normal')

      for (let i = 0; i < position.count; i++) {
        positions.push(position.getX(i), position.getY(i), position.getZ(i))
        normals.push(normal.getX(i), normal.getY(i), normal.getZ(i))
        colors.push(color.r, color.g, color.b)
        uvs.push(SOLID[0], SOLID[1])
      }
    },
    geometry: () => {
      const geometry = new THREE.BufferGeometry()

      geometry.setAttribute('position', new THREE.Float32BufferAttribute(positions, 3))
      geometry.setAttribute('normal', new THREE.Float32BufferAttribute(normals, 3))
      geometry.setAttribute('color', new THREE.Float32BufferAttribute(colors, 3))
      geometry.setAttribute('uv', new THREE.Float32BufferAttribute(uvs, 2))
      geometry.computeBoundingSphere()

      return geometry
    },
  }
}

/**
 * Covers a rounded crown with leaf clusters facing outward.
 *
 * @param {ReturnType<typeof createFoliageBuilder>} builder - Builder to add cards to.
 * @param {object} crown
 * @param {number} crown.x - Center x, in meters.
 * @param {number} crown.y - Center y, in meters.
 * @param {number} crown.z - Center z, in meters.
 * @param {number} crown.r - Radius, in meters.
 * @param {string} crown.color - Leaf color.
 * @param {number} [crown.flat] - Height as a share of width. 1 is a ball, 0.3 a parasol.
 * @param {number} [crown.cards] - How many leaf clusters.
 * @param {number} [crown.seed] - Varies the arrangement.
 */
export function leafCrown(builder, { x, y, z, r, color, flat = 0.85, cards = 44, seed = 1 }) {
  const rng = mulberry32(seed * 7919)
  const base = new THREE.Color(color)
  const up = new THREE.Vector3(0, 1, 0)
  const golden = Math.PI * (3 - Math.sqrt(5))

  for (let i = 0; i < cards; i++) {
    const height = 1 - (i + 0.5) / cards * 1.75
    const ring = Math.sqrt(Math.max(0, 1 - height * height))
    const out = new THREE.Vector3(Math.cos(golden * i) * ring, height, Math.sin(golden * i) * ring)
    const depth = r * (0.7 + 0.32 * rng())
    const size = r * (0.62 + 0.3 * rng())
    const sideways = new THREE.Vector3().crossVectors(out, up)

    if (sideways.lengthSq() < 1e-4) {
      sideways.set(1, 0, 0)
    }

    sideways.normalize().applyAxisAngle(out, rng() * Math.PI)

    builder.card({
      origin: new THREE.Vector3(x + out.x * depth, y + out.y * depth * flat, z + out.z * depth),
      across: sideways.clone().multiplyScalar(size / 2),
      along: new THREE.Vector3().crossVectors(out, sideways).multiplyScalar(size),
      normal: out.clone().lerp(up, 0.25).normalize(),
      sprite: 'leaves',
      color: base.clone().multiplyScalar(
        (0.62 + 0.38 * (height * 0.5 + 0.5)) * (0.9 + 0.2 * rng()),
      ),
    })
  }
}

/**
 * Adds one bough or frond: two crossed cards growing from a point, so it has body from
 * every side.
 *
 * @param {ReturnType<typeof createFoliageBuilder>} builder - Builder to add cards to.
 * @param {THREE.Vector3} origin - Where the bough leaves the trunk.
 * @param {THREE.Vector3} along - Direction and length of the bough.
 * @param {number} width - Width of the bough, in meters.
 * @param {THREE.Color} color - Needle or frond color.
 */
export function bough(builder, origin, along, width, color) {
  const up = new THREE.Vector3(0, 1, 0)
  const flat = new THREE.Vector3().crossVectors(along, up)

  if (flat.lengthSq() < 1e-4) {
    flat.set(1, 0, 0)
  }

  flat.normalize()

  const upright = new THREE.Vector3().crossVectors(flat, along).normalize()
  const outward = along.clone().setY(0).normalize()
  const normal = up.clone().multiplyScalar(0.8).addScaledVector(outward, 0.6).normalize()

  builder.card({
    origin,
    across: flat.clone().multiplyScalar(width / 2),
    along,
    normal,
    sprite: 'bough',
    color,
    rooted: true,
  })
  builder.card({
    origin,
    across: upright.multiplyScalar(width * 0.3),
    along,
    normal,
    sprite: 'bough',
    color: color.clone().multiplyScalar(0.82),
    rooted: true,
  })
}

/** Color of the inside of a crown: leaf green in deep shade. */
const CORE_COLOR = new THREE.Color('#3c5c34')

/**
 * Fills the inside of a rounded crown, so daylight can't be seen straight through the
 * tree. It is part of the foliage, not of the trunk, so that it is cut away with the
 * leaves round it when they stand between the camera and what it is looking at.
 *
 * @param {ReturnType<typeof createFoliageBuilder>} builder - Builder to add the core to.
 * @param {object} crown
 * @param {number} crown.x - Center x, in meters.
 * @param {number} crown.y - Center y, in meters.
 * @param {number} crown.z - Center z, in meters.
 * @param {number} crown.r - Radius of the core, in meters.
 * @param {number} [crown.flat] - Height as a share of width.
 * @param {number} [crown.detail] - How finely the core is rounded. 0 is a 20-sided lump.
 */
export function crownCore(builder, { x, y, z, r, flat = 0.85, detail = 2 }) {
  const core = new THREE.IcosahedronGeometry(r, detail)

  core.scale(1, flat, 1)
  core.translate(x, y, z)
  builder.solid(core, CORE_COLOR)
}
