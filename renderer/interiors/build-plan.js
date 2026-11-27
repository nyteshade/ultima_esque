// @ts-check

import { hazeNode } from '../haze-node.js'
import { foliageMaterial } from '../models/foliage.js'
import { model, modelMaterial } from '../models/paint.js'
import { createFlicker } from './flicker.js'
import {
  doorDaylight, firesFed, folkDaylight, isFlame, LAMP_GLOW, ROOM_PANE, smokeFires, STREET_PANE,
  streetLamp, sunPool, tongueShape, tongueSize, windowGlow,
} from './place-light.js'
import { planLayout } from './plan-layout.js'
import { createResidents } from './residents.js'
import { buildRoomShell, windowRows } from './room-shell.js'
import { createSmoke } from './smoke.js'
import { standingRoom } from './standing-room.js'
import { createTownsfolk } from './townsfolk.js'
import { createYardAnimals } from './yard-animals.js'
import { growYardGrass } from './yard-grass.js'
import { buildYardShell } from './yard-shell.js'
import * as THREE from 'three'
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js'

/** @typedef {import('./interior.js').RoomPlan} RoomPlan */
/** @typedef {import('./interior.js').Interior} Interior */

/**
 * Builds a planned place: its shell, everything in it, its lights and its doors.
 *
 * @param {RoomPlan} plan - The plan.
 * @returns {Interior} The place.
 */
export function buildPlan(plan) {
  const scene = new THREE.Scene()
  const shell = plan.outdoor ? buildYardShell(plan) : buildRoomShell(plan)
  const parts = [...shell, ...plan.items.flatMap((item) => item.parts)]
  const mesh = new THREE.Mesh(model(parts.filter((part) => !part.userData.glass)), modelMaterial)
  const layout = planLayout(plan)
  const halfW = plan.w / 2
  const halfD = plan.d / 2
  const { blocked, spawn } = standingRoom(plan)
  /** @type {THREE.PointLight[]} */
  const flames = []
  const panes = ['lit', 'dark'].map((kind) => {
    const glass = parts.filter((part) => part.userData.glass === kind)
    const material = new THREE.MeshStandardMaterial({ color: '#27384a', roughness: 0.25 })

    if (glass.length > 0) {
      scene.add(new THREE.Mesh(model(glass), material))
    }

    return material
  })
  const sun = new THREE.DirectionalLight('#fff0d2', 3.2)
  const skyLight = new THREE.HemisphereLight('#bcd6ff', '#7a745c', 1.0)
  const daylight = new THREE.PointLight('#fff4dc', 9, 16, 1.6)
  const reach = Math.max(plan.w, plan.d) * 0.75
  const backdrop = new THREE.Color('#15120f')
  const fog = new THREE.Fog('#c4d8ec', 80, 700)
  const lampGlow = new THREE.Color(LAMP_GLOW)
  const pane = plan.outdoor ? STREET_PANE : ROOM_PANE
  const dayPane = new THREE.Color(pane.day)
  const nightPane = new THREE.Color(pane.night)
  const smoke = createSmoke(layout.chimneys)
  /** @type {THREE.Mesh[]} */
  const tongues = []
  /** @type {THREE.PointLight[]} */
  const lamps = []
  /** @type {THREE.InstancedMesh[]} */
  const sunPools = []
  let animals = (/** @type {number} */ dt, /** @type {number} */ day) => {
    void dt
    void day
  }
  /** @type {ReturnType<typeof createTownsfolk> | null} */
  let folk = null

  const leaves = plan.items.flatMap((item) => (item.foliage ? [item.foliage] : []))

  scene.add(mesh)
  scene.background = backdrop

  if (leaves.length > 0) {
    const canopy = new THREE.Mesh(mergeGeometries(leaves), foliageMaterial)

    canopy.castShadow = true
    canopy.receiveShadow = true
    scene.add(canopy)
  }

  if (plan.outdoor) {
    sun.castShadow = true
    sun.shadow.mapSize.set(4096, 4096)
    sun.shadow.bias = -0.0004
    sun.shadow.normalBias = 0.15
    Object.assign(sun.shadow.camera, { left: -reach, right: reach, top: reach, bottom: -reach })
    sun.shadow.camera.far = reach * 4
    sun.shadow.camera.updateProjectionMatrix()
    mesh.castShadow = true
    mesh.receiveShadow = true
    scene.fog = fog
    scene.fogNode = hazeNode(fog)
    scene.add(sun, skyLight)
    folk = createTownsfolk(scene, layout.folk, halfW, halfD, blocked, layout.haunts)
    scene.add(smoke.mesh)

    if (plan.livestock) {
      animals = createYardAnimals(scene, halfW, halfD, blocked)
    }

    for (const { x, y, z } of layout.lamps) {
      const light = new THREE.PointLight('#ffc27a', 0, 26, 1.7)

      light.position.set(x, y, z)
      scene.add(light)
      lamps.push(light)
    }

    if (!plan.bare) {
      scene.add(growYardGrass(halfW, halfD, layout.covered, plan.floor))
    }
  }
  else {
    const ceiling = new THREE.Mesh(
      new THREE.PlaneGeometry(plan.w + 0.8, plan.d + 0.8),
      new THREE.MeshStandardMaterial({ color: '#6b5a44', roughness: 0.95 }),
    )

    // The ceiling faces down and has one side, so it closes the room in when seen from
    // inside and vanishes when the camera looks in from above.
    ceiling.rotation.x = Math.PI / 2
    ceiling.position.y = plan.h + 0.16
    scene.add(ceiling)

    // Sun through a window lays a bright patch on the floor: from the east windows in
    // the morning and the west ones in the afternoon.
    for (const side of [-1, 1]) {
      const pools = new THREE.InstancedMesh(
        new THREE.PlaneGeometry(2.3, 1.0),
        new THREE.MeshBasicMaterial({
          color: '#ffeec2',
          transparent: true,
          opacity: 0,
          blending: THREE.AdditiveBlending,
          depthWrite: false,
        }),
        Math.max(1, windowRows(plan.d).length),
      )
      const matrix = new THREE.Matrix4()
      const flat = new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(1, 0, 0), -Math.PI / 2)

      windowRows(plan.d).forEach((z, index) => {
        matrix.compose(
          new THREE.Vector3(side * (halfW - 1.9), 0.09, z),
          flat,
          new THREE.Vector3(1, 1, 1),
        )
        pools.setMatrixAt(index, matrix)
      })
      pools.userData.side = side
      sunPools.push(pools)
      scene.add(pools)
    }

    daylight.position.set(0, 2.2, halfD - 0.6)
    scene.add(
      daylight,
      new THREE.AmbientLight('#ffe9c8', 0.4),
      new THREE.HemisphereLight('#fff1d6', '#3a2f24', 0.45),
    )

    for (const item of plan.items) {
      if (item.light) {
        const light = new THREE.PointLight(item.light.color, item.light.power, 22, 1.8)

        light.position.set(item.light.x, item.light.y, item.light.z)
        scene.add(light)
        flames.push(light)

        if (isFlame(item.light.color)) {
          const tongue = new THREE.Mesh(
            new THREE.ConeGeometry(0.1, 0.34, 6),
            new THREE.MeshBasicMaterial({ color: '#ffd27a', transparent: true, opacity: 0.85 }),
          )

          tongue.userData.size = tongueSize(item.light.power)
          tongue.position.set(
            item.light.x,
            item.light.y - 0.3 * tongue.userData.size,
            item.light.z,
          )
          scene.add(tongue)
          tongues.push(tongue)
        }
      }
    }
  }

  const flicker = createFlicker(flames)
  const residents = createResidents(scene, plan.items)
  const visitor = { x: 0, z: 1e6 }

  return {
    title: plan.title,
    outdoor: Boolean(plan.outdoor),
    cold: Boolean(plan.cold),
    hearth: plan.items.some((/** @type {any} */ item) => item.made?.kind === 'hearth'),
    scene,
    animate: (seconds, dt, air) => {
      const night = 1 - air.light.day

      // Where people sleep, the fire is banked for the night and the room goes dim.
      const fed = firesFed(layout.sleepers, air.light.hour)

      flicker(seconds, fed)
      // Rain empties the streets as surely as nightfall does.
      folk?.update(
        dt,
        folkDaylight(air.light.day, air.conditions.fall, Boolean(plan.cold)),
        visitor,
      )
      animals(dt, air.light.day)
      smoke.update(seconds, smokeFires(air.light.hour))
      residents.update(dt, air, visitor)
      tongues.forEach((tongue, index) => {
        const shape = tongueShape(seconds, index, tongue.userData.size, fed)

        tongue.scale.set(shape.wide, shape.tall, shape.wide)
        tongue.rotation.z = shape.lean
      })
      panes[0].color.lerpColors(dayPane, nightPane, night)
      panes[0].emissive.copy(lampGlow)
      // Most households are abed by one in the morning: the windows dim then, and
      // brighten again as people rise before dawn.
      panes[0].emissiveIntensity = windowGlow(Boolean(plan.outdoor), night, air.light.hour)
      panes[1].color.lerpColors(dayPane, plan.outdoor ? dayPane : nightPane, night)

      // Street lamps burn oil: each wavers a little, out of step with the next.
      lamps.forEach((light, index) => {
        light.intensity = streetLamp(seconds, index, night)
      })

      if (plan.outdoor) {
        sun.position.copy(air.direction).multiplyScalar(reach * 1.4)
        sun.color.copy(air.light.lightColor)
        sun.intensity = 3.4 * air.sunLevel
        skyLight.intensity = air.skyLevel
        backdrop.copy(air.haze)
        fog.color.copy(air.haze)
        fog.near = 90 * air.conditions.visibility
        fog.far = 900 * air.conditions.visibility
      }
      else {
        daylight.intensity = doorDaylight(air.light.day, air.conditions.sun)

        for (const pools of sunPools) {
          const glow = /** @type {THREE.MeshBasicMaterial} */ (pools.material)

          glow.opacity = sunPool(
            pools.userData.side, air.light.sun.x, air.light.day, air.conditions.sun,
          )
        }
      }
    },
    onMove: (x, z) => {
      visitor.x = x
      visitor.z = z
    },
    people: () => [
      ...residents.awake(),
      ...(folk?.abroad() ?? []),
    ],
    spawn,
    doors: layout.doors,
    blocked,
    camera: {
      clearanceAt: layout.clearanceAt,
      maxDistance: layout.maxDistance,
      confine: (position, focus) => {
        const kept = layout.confine(position, focus)

        position.set(kept.x, kept.y, kept.z)
      },
      yaw: 0,
      pitch: layout.pitch,
    },
  }
}
