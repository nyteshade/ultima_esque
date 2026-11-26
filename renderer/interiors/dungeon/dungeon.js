// @ts-check

import * as THREE from 'three'
import { model, modelMaterial, part } from '../../models/paint.js'
import { createFlicker } from '../flicker.js'
import { GRID } from './layout.js'
import { CELL, DEPTH, planLevel, WALL_HEIGHT } from './level-plan.js'
import { roughWall } from './rough-wall.js'
import { createVermin } from './vermin.js'

export { DEPTH }

/**
 * Builds one level of a dungeon: walls around every room and corridor, a way up, a way
 * down (except on the deepest level), and the things that furnish and light it. Where
 * everything stands is decided by `planLevel`; this draws it.
 *
 * It is dark. A lantern follows the avatar, and wall torches or glowing mushrooms light
 * some of the rooms. The camera rises to look over the walls instead of passing through them.
 *
 * @param {'cave' | 'crypt'} style - `cave` or `crypt`.
 * @param {number} seed - The dungeon's seed.
 * @param {number} level - Level number, from 1.
 * @returns {import('../interior.js').Interior} The level.
 */
export function buildDungeon(style, seed, level) {
  const plan = planLevel(style, seed, level)
  const { look, wayDown, items } = plan
  const parts = [part(new THREE.BoxGeometry(GRID * CELL, 0.4, GRID * CELL), look.floor, {
    y: -0.2, surface: 'stone', repeat: 22,
  })]
  const stone = new THREE.Color(look.floor)

  for (const flag of plan.flags) {
    parts.push(part(
      new THREE.BoxGeometry(CELL / 2 - 0.07, 0.06, CELL / 2 - 0.07),
      `#${stone.clone().multiplyScalar(flag.worn * 1.25).getHexString()}`,
      { x: flag.x, y: 0.03, z: flag.z },
    ))
  }

  for (const wall of plan.walls) {
    parts.push(look.masonry
      ? part(new THREE.BoxGeometry(CELL, WALL_HEIGHT, CELL), look.wall, {
        x: wall.x, y: WALL_HEIGHT / 2, z: wall.z, surface: 'masonry', swap: true, repeat: CELL / 3,
      })
      : roughWall(wall.x, wall.z, CELL, WALL_HEIGHT, look.wall))
  }

  for (const step of plan.steps) {
    parts.push(part(new THREE.BoxGeometry(2.2, step.h, 0.5), '#b9b3a6', {
      x: step.x, y: step.y, z: step.z,
    }))
  }

  if (plan.pit) {
    parts.push(
      part(new THREE.BoxGeometry(2.6, 0.08, 2.6), '#050505', { x: wayDown.x, y: 0.04, z: wayDown.z }),
      part(new THREE.BoxGeometry(3.0, 0.3, 0.3), '#b9b3a6', {
        x: wayDown.x, y: 0.15, z: wayDown.z - 1.45,
      }),
      ...[-1.45, 1.45].map((side) => part(new THREE.BoxGeometry(0.3, 0.3, 3.0), '#b9b3a6', {
        x: wayDown.x + side, y: 0.15, z: wayDown.z,
      })),
    )
  }

  const scene = new THREE.Scene()
  const lantern = new THREE.PointLight('#ffd9a0', 34, 30, 1.5)

  scene.background = new THREE.Color('#07080a')
  scene.add(new THREE.Mesh(
    model([...parts, ...items.flatMap((item) => item.parts)]),
    modelMaterial,
  ))
  scene.add(
    new THREE.AmbientLight('#b9c6ff', 0.32),
    new THREE.HemisphereLight('#c9d4ff', '#2a2622', 0.35),
    lantern,
  )

  const flames = plan.lights.map(({ x, y, z, color, power }) => {
    const light = new THREE.PointLight(color, power, 20, 1.8)

    light.position.set(x, y, z)
    scene.add(light)

    return light
  })

  if (plan.pools.length > 0) {
    const pools = new THREE.InstancedMesh(
      new THREE.CircleGeometry(1, 14),
      new THREE.MeshStandardMaterial({ color: '#22323a', roughness: 0.08, metalness: 0.55 }),
      plan.pools.length,
    )
    const matrix = new THREE.Matrix4()
    const flat = new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(1, 0, 0), -Math.PI / 2)

    plan.pools.forEach((pool, index) => {
      matrix.compose(
        new THREE.Vector3(pool.x, 0.012, pool.z),
        flat,
        new THREE.Vector3(pool.wide, pool.long, 1),
      )
      pools.setMatrixAt(index, matrix)
    })
    scene.add(pools)
  }

  if (plan.daylight) {
    // Daylight falls down the way in.
    const daylight = new THREE.PointLight('#cfe0ff', 16, 14, 1.6)

    daylight.position.set(plan.daylight.x, plan.daylight.y, plan.daylight.z)
    scene.add(daylight)
  }

  const flicker = createFlicker(flames)
  const vermin = createVermin(scene, plan.dens, plan.blocked, plan.verminSeed)

  return {
    title: plan.title,
    scene,
    animate: (seconds, dt) => {
      flicker(seconds)
      vermin(dt)
    },
    spawn: plan.spawn,
    doors: plan.doors,
    blocked: plan.blocked,
    onMove: (x, z) => lantern.position.set(x, 3.2, z),
    camera: {
      clearanceAt: plan.clearanceAt,
      maxDistance: 10,
      confine: (position) => {
        position.y = Math.min(18, position.y)
      },
      yaw: 0,
      pitch: 0.95,
    },
  }
}
