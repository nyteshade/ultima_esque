// @ts-check

import * as THREE from 'three'
import {
  GATE_HEIGHT, GATE_WIDTH, gateLights, LAMP_DECAY, LAMP_REACH,
} from './gate-light.js'

/**
 * Draws the gates that stand at the waystones by night: an upright oval of light at each
 * stone whose gate is open, the colour the moon gives it, and a lamp at the nearest one
 * so it lights the ground about it. Which gates are seen, where, how bright and what colour
 * is the rule in `gate-light.js`.
 *
 * @param {THREE.Scene} scene - Scene of the world outside.
 * @param {any} manifest - The world manifest.
 * @param {import('./waystone-gates.js').GateRings} rings - The waystones, in rings.
 * @returns {(x: number, y: number, sky: { sunHeight: number, moonHeight: number,
 *   moonPhase: number }, seconds: number) => void} Call each frame with where the avatar
 *   is, in tiles, the sky and the frame's time.
 */
export function createGateLights(scene, manifest, rings) {
  const shape = new THREE.CircleGeometry(0.5, 40)
  const lamp = new THREE.PointLight('#ffffff', 0, LAMP_REACH, LAMP_DECAY)
  const gates = rings.stones.map(() => {
    const material = new THREE.MeshBasicMaterial({
      transparent: true,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
      side: THREE.DoubleSide,
    })
    const gate = new THREE.Group()

    // Two ovals crossed at right angles, so the gate is seen from every side.
    for (const turn of [0, Math.PI / 2]) {
      const oval = new THREE.Mesh(shape, material)

      oval.scale.set(GATE_WIDTH, GATE_HEIGHT, 1)
      oval.rotation.y = turn
      gate.add(oval)
    }

    gate.visible = false
    scene.add(gate)

    return { gate, material }
  })

  scene.add(lamp)

  return (x, y, sky, seconds) => {
    const lights = gateLights(manifest, rings, x, y, sky, seconds)

    for (const { gate } of gates) {
      gate.visible = false
    }

    for (const { stone, position, color } of lights.gates) {
      const { gate, material } = gates[stone]

      gate.visible = true
      gate.position.set(position[0], position[1], position[2])
      material.color.setRGB(color[0], color[1], color[2])
    }

    lamp.intensity = lights.lamp ? lights.lamp.intensity : 0

    if (lights.lamp) {
      lamp.position.set(lights.lamp.position[0], lights.lamp.position[1], lights.lamp.position[2])
      lamp.color.setRGB(lights.lamp.color[0], lights.lamp.color[1], lights.lamp.color[2])
    }
  }
}
