// @ts-check

import * as THREE from 'three'

/**
 * Builds one grazing animal: a barrel body on four hinged legs, with ears, a tail and a
 * neck that can lower its head to the grass.
 *
 * @param {{ coat: string, belly: string, size: number, horns: boolean, antlers?: boolean,
 *   hump?: boolean }} kind - Its look: colors, size as a share of a cow's, and whether it
 *   has short horns, a stag's antlers or a camel's hump and long neck.
 * @returns {{ group: THREE.Group, legs: THREE.Group[], neck: THREE.Group }} The animal,
 *   standing on y = 0 and facing +z.
 */
export function buildGrazer(kind) {
  const group = new THREE.Group()
  const coat = new THREE.MeshStandardMaterial({ color: kind.coat, roughness: 0.95 })
  const belly = new THREE.MeshStandardMaterial({ color: kind.belly, roughness: 0.95 })
  const dark = new THREE.MeshStandardMaterial({ color: '#2f2a25', roughness: 0.8 })
  const body = new THREE.Mesh(new THREE.CapsuleGeometry(0.26, 0.7, 4, 10), coat)
  const under = new THREE.Mesh(new THREE.CapsuleGeometry(0.22, 0.6, 3, 8), belly)
  const neck = new THREE.Group()
  const throat = new THREE.Mesh(new THREE.CapsuleGeometry(0.1, 0.34, 3, 8), coat)
  const head = new THREE.Mesh(new THREE.CapsuleGeometry(0.09, 0.2, 3, 8), coat)

  body.rotation.x = Math.PI / 2
  body.position.y = 0.88
  under.rotation.x = Math.PI / 2
  under.position.y = 0.8
  neck.position.set(0, 1.0, 0.45)
  throat.position.set(0, 0.2, 0.1)
  throat.rotation.x = 0.5
  head.position.set(0, 0.42, 0.26)
  head.rotation.x = Math.PI / 2 - 0.2
  neck.add(throat, head)

  if (kind.horns) {
    for (const side of [-1, 1]) {
      const horn = new THREE.Mesh(new THREE.ConeGeometry(0.02, 0.24, 5), dark)

      horn.position.set(side * 0.07, 0.56, 0.18)
      horn.rotation.z = -side * 0.4
      neck.add(horn)
    }
  }

  if (kind.antlers) {
    // Antlers: a beam swept up and back on each side, with two tines off it.
    for (const side of [-1, 1]) {
      const beam = new THREE.Mesh(new THREE.CylinderGeometry(0.012, 0.022, 0.42, 5), dark)

      beam.position.set(side * 0.12, 0.72, 0.1)
      beam.rotation.set(-0.5, 0, -side * 0.55)
      neck.add(beam)

      for (const [up, lean] of [[0.66, 0.9], [0.8, -0.2]]) {
        const tine = new THREE.Mesh(new THREE.ConeGeometry(0.012, 0.2, 4), dark)

        tine.position.set(side * (0.1 + (up - 0.6) * 0.5), up, 0.16 - (up - 0.6) * 0.5)
        tine.rotation.set(lean, 0, -side * 0.2)
        neck.add(tine)
      }
    }
  }

  for (const side of [-1, 1]) {
    const ear = new THREE.Mesh(new THREE.ConeGeometry(0.035, 0.11, 4), coat)

    ear.position.set(side * 0.1, 0.5, 0.13)
    ear.rotation.z = -side * 1.1
    neck.add(ear)
  }

  const tail = new THREE.Mesh(new THREE.CylinderGeometry(0.02, 0.012, 0.34, 5), coat)

  tail.position.set(0, 0.8, -0.63)
  tail.rotation.x = -0.35
  group.add(tail)

  if (kind.hump) {
    const hump = new THREE.Mesh(new THREE.SphereGeometry(0.24, 10, 8), coat)

    hump.position.set(0, 1.14, -0.05)
    hump.scale.set(0.8, 1, 1.2)
    group.add(hump)
    neck.scale.set(1, 1.5, 1)
  }

  const legs = [[-0.15, 0.36], [0.15, 0.36], [-0.15, -0.36], [0.15, -0.36]].map(([x, z]) => {
    const hinge = new THREE.Group()
    const shank = new THREE.Mesh(new THREE.CylinderGeometry(0.045, 0.035, 0.68, 6), coat)
    const hoof = new THREE.Mesh(new THREE.CylinderGeometry(0.04, 0.045, 0.07, 6), dark)

    hinge.position.set(x, 0.72, z)
    shank.position.y = -0.34
    hoof.position.y = -0.69
    hinge.add(shank, hoof)
    group.add(hinge)

    return hinge
  })

  group.add(body, under, neck)
  group.scale.setScalar(kind.size)
  group.traverse((child) => {
    child.castShadow = true
  })

  return { group, legs, neck }
}
