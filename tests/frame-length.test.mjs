// @ts-check

// Every part of the avatar, the camera, the figure, the gate crossing and the speech line
// that is told a frame's length takes it through `frameLength`: a length that is not a
// finite number, or that runs backwards, is a frame of no length, and a very long one is
// the longest step. The weather, the ground, the outdoor life and the interiors hold the
// same in their own test files.

import assert from 'node:assert/strict'
import { test } from 'node:test'
import * as THREE from 'three'
import { LONGEST_STEP } from '../renderer/frame-step.js'
import { createGateCrossing, FADE_OUT_SECONDS } from '../renderer/gate-crossing.js'
import { createSpeech } from '../renderer/key-bindings.js'
import { createWorldSampler } from '../shared/world-sampler.mjs'
import { serveRootImports } from '../tools/fixtures/browser-root.mjs'
import { createWalkWorld } from '../tools/fixtures/walk-world.mjs'

// The avatar, the camera and the collision import `/shared/…` as the browser does; this
// lets Node resolve that, and must come before they are loaded.
serveRootImports()

const { createAvatar } = await import('../renderer/avatar.js')
const { createCameraRig } = await import('../renderer/camera.js')
const { createCharacter } = await import('../renderer/character/character.js')
const { createCollision } = await import('../renderer/collision.js')
const { createSea } = await import('../renderer/sea.js')

/** Length of a frame at 60 frames a second, in seconds. */
const FRAME = 1 / 60

/** Frame lengths no clock should give: each must count as a frame of no length. */
const NO_LENGTH = [NaN, Infinity, -Infinity, -FRAME]

const world = createWalkWorld()
const sampler = createWorldSampler(world)
const sea = createSea(world.manifest)
const collision = createCollision(world, sampler, sea)

test('a frame of no finite length moves the avatar no more than a frame of no length', () => {
  for (const length of NO_LENGTH) {
    const avatar = createAvatar(world, sampler, collision, { x: 0.6, y: 12.3 }, sea)
    const twin = createAvatar(world, sampler, collision, { x: 0.6, y: 12.3 }, sea)

    for (let frame = 0; frame < 30; frame++) {
      avatar.update(FRAME, { x: 1, y: 0 }, false, 0)
      twin.update(FRAME, { x: 1, y: 0 }, false, 0)
    }

    avatar.update(length, { x: 1, y: 0 }, false, 0)
    twin.update(0, { x: 1, y: 0 }, false, 0)
    assert.deepEqual({ ...avatar.state }, { ...twin.state }, `after a frame of ${length} s`)

    // And nothing has stuck: the next frame moves it on as it moves its twin.
    avatar.update(FRAME, { x: 1, y: 0 }, false, 0)
    twin.update(FRAME, { x: 1, y: 0 }, false, 0)
    assert.deepEqual({ ...avatar.state }, { ...twin.state })
    assert.ok(avatar.state.speed > 0)
  }
})

test('a frame however long moves the avatar by the longest step and no further', () => {
  const avatar = createAvatar(world, sampler, collision, { x: 0.6, y: 12.3 }, sea)
  const twin = createAvatar(world, sampler, collision, { x: 0.6, y: 12.3 }, sea)

  avatar.update(3600, { x: 1, y: 0 }, false, 0)
  twin.update(LONGEST_STEP, { x: 1, y: 0 }, false, 0)
  assert.deepEqual({ ...avatar.state }, { ...twin.state })
})

test('a frame of no finite length leaves the camera where a frame of no length does', () => {
  const target = new THREE.Vector3(120, 30, 125)
  const moved = new THREE.Vector3(121, 30, 126)
  const still = { dx: 0, dy: 0, wheel: 0 }

  for (const length of NO_LENGTH) {
    for (const firstPerson of [false, true]) {
      const rig = createCameraRig(world, sampler, 16 / 9)
      const twin = createCameraRig(world, sampler, 16 / 9)

      for (const each of [rig, twin]) {
        if (firstPerson) {
          each.toggleFirstPerson()
        }

        each.update(FRAME, still, target)
      }

      rig.update(length, still, moved)
      twin.update(0, still, moved)
      rig.update(FRAME, still, moved)
      twin.update(FRAME, still, moved)

      const where = rig.camera.position.toArray()

      assert.ok(where.every(Number.isFinite), `the camera is at ${where} after ${length} s`)
      assert.deepEqual(where, twin.camera.position.toArray(), `after a frame of ${length} s`)
      assert.equal(rig.distance(), twin.distance())
    }
  }
})

test('a frame of no finite length leaves the figure posed as a frame of no length does', () => {
  for (const length of NO_LENGTH) {
    for (const pose of /** @type {const} */ (['walking', 'swimming'])) {
      // A figure starts its idle sway at a moment of its own; these two start at the same.
      const random = Math.random

      Math.random = () => 0.25

      const figure = createCharacter()
      const twin = createCharacter()

      Math.random = random

      /** @param {ReturnType<typeof createCharacter>} one */
      const turns = (one) => {
        /** @type {number[]} */
        const angles = []

        one.group.traverse((part) => angles.push(part.rotation.x, part.rotation.z, part.position.y))

        return angles
      }

      for (const each of [figure, twin]) {
        each.animate(FRAME, 3, pose)
      }

      figure.animate(length, 3, pose)
      twin.animate(0, 3, pose)
      figure.animate(FRAME, 3, pose)
      twin.animate(FRAME, 3, pose)
      assert.ok(turns(figure).every(Number.isFinite), `${pose} after a frame of ${length} s`)
      assert.deepEqual(turns(figure), turns(twin), `${pose} after a frame of ${length} s`)
    }
  }
})

test('a gate crossing fades by the longest step in a frame however long, and not at all in one of no length', () => {
  const at = { stone: 3, meters: 1, open: 1, destination: 11, afoot: true }

  for (const length of NO_LENGTH) {
    const crossing = createGateCrossing()

    crossing.update(FRAME, at)
    assert.equal(crossing.state().stage, 'leaving')
    assert.deepEqual(crossing.update(length, at), { dark: 0, arrive: -1 }, `a frame of ${length} s`)
  }

  const crossing = createGateCrossing()

  crossing.update(FRAME, at)
  assert.deepEqual(
    crossing.update(3600, at),
    { dark: LONGEST_STEP / FADE_OUT_SECONDS, arrive: -1 },
  )
})

test('what was said stays on screen through a frame of no finite length', () => {
  for (const length of NO_LENGTH) {
    const speech = createSpeech()

    speech.say('Move along, traveller.')
    speech.tick(length)
    assert.equal(speech.speech(), '“Move along, traveller.”', `after a frame of ${length} s`)
    speech.tick(FRAME)
    assert.equal(speech.speech(), '“Move along, traveller.”')
  }

  // A frame however long takes the longest step from the line's time, not all of it.
  const speech = createSpeech()

  speech.say('Move along, traveller.')
  speech.tick(3600)
  assert.equal(speech.speech(), '“Move along, traveller.”')
})
