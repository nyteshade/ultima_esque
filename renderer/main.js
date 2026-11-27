// @ts-check

// The entry point: it loads the world, makes one of everything, wires them together and
// runs the frame loop. It stays whole because that wiring is one job read top to bottom:
// every part it makes is in its own file, and what remains here is the order they are
// built in and the order they are called in each frame. Anything that grows a rule of
// its own (what a key does, what a place is like, what the sky is doing) is moved out.

import * as THREE from 'three'
import { own } from '/shared/own.mjs'
import { loadWorld } from '/shared/world-loader.mjs'
import { createWorldSampler } from '/shared/world-sampler.mjs'
import { createAtmosphere } from './atmosphere.js'
import { listenIndoors, listenOutdoors } from './audio/listener.js'
import { createSoundscape } from './audio/soundscape.js'
import { createAvatar } from './avatar.js'
import { createBystanders } from './bystanders.js'
import { createCameraRig, ZOOM_PRESETS } from './camera.js'
import { clothWind } from './character/character.js'
import { createChunks } from './chunks.js'
import { createCollision } from './collision.js'
import { frameLength } from './frame-step.js'
import { createGrass } from './grass/grass.js'
import { hazeNode } from './haze-node.js'
import { createHud } from './hud.js'
import { createInput } from './input.js'
import { createIndoorWalk } from './interiors/indoor-walk.js'
import { bindKeys } from './keys.js'
import { createLantern } from './lantern.js'
import { createLighting } from './lighting.js'
import { foliageFocus } from './models/foliage.js'
import { lightLamps } from './models/glass.js'
import { createOutdoorLife } from './outdoor-life.js'
import { createPlaces } from './places.js'
import { createPost } from './post.js'
import { HORIZON_COLOR } from './sky.js'
import { createSea } from './sea.js'
import { turnSwell } from './sea-surface-node.js'
import { turnTide } from './tide.js'
import { SEA_TINT, UNDERWATER_COLOR, underwaterHaze } from './underwater.js'
import { createWater } from './water.js'
import { DRIVEN_IN } from './weather/outlook.js'
import { createWaystoneTravel } from './waystone-travel.js'
import { whereabouts } from './whereabouts.js'
import { requireDrawableWorld } from './world-shape.js'

const WORLD_URL = '/build/worlds/meridian/'

/** What water does to the color of the light that passes down through it. */
const SEA_LIGHT = new THREE.Color(...SEA_TINT)

/** How dry each kind of country is, 0–1. Country not listed gets its full share of rain. */
const ARID = /** @type {Record<string, number>} */ ({ desert: 1, savanna: 0.5, lava: 0.6 })

/** Where to look round the avatar for the sea, in tiles, to tell whether it is on a coast. */
const SEAWARD = [[5, 0], [-5, 0], [0, 5], [0, -5]]

/** How far under the sea, in tiles, ground must be to count as open sea and not shallows. */
const SEA_DEPTH = 0.3

/**
 * Finds a place to stand near a point by searching outward in a spiral.
 *
 * @param {import('./collision.js').Collision} collision - Collision checks.
 * @param {number} x - Where to start looking, in tiles.
 * @param {number} y - Where to start looking, in tiles.
 * @returns {{ x: number, y: number }} The nearest open spot found.
 */
function findOpenSpot(collision, x, y) {
  for (let ring = 0; ring < 40; ring++) {
    for (let step = 0; step < 16; step++) {
      const turn = step / 16 * Math.PI * 2
      const px = x + Math.cos(turn) * ring * 0.5
      const py = y + Math.sin(turn) * ring * 0.5

      if (!collision.blocked(px, py)) {
        return { x: px, y: py }
      }
    }
  }

  return { x, y }
}

/**
 * Loads the world file and runs the walkable scene.
 *
 * This file only wires the parts together and runs the frame loop. What each part does
 * is in its own module: `atmosphere.js` for the sky, clock and weather, `places.js` for
 * going in and out of towns, buildings and dungeons, and so on.
 */
async function start() {
  const world = await loadWorld(async (file) => {
    const response = await fetch(WORLD_URL + file)

    if (!response.ok) {
      throw new Error(`${file}: HTTP ${response.status}. Run "npm run build:world" first.`)
    }

    return response.arrayBuffer()
  })
  const { manifest } = world

  requireDrawableWorld(manifest)

  const ts = manifest.tileSizeMeters
  const sampler = createWorldSampler(world)
  // The sea at this moment, set once a frame: everything that floats in its surface or
  // stands on its ice asks it where the surface is.
  const sea = createSea(manifest)
  const collision = createCollision(world, sampler, sea)
  const renderer = new THREE.WebGPURenderer({ antialias: true })

  await renderer.init()
  renderer.setPixelRatio(Math.min(2, window.devicePixelRatio))
  renderer.toneMapping = THREE.ACESFilmicToneMapping
  renderer.toneMappingExposure = 0.93
  document.body.prepend(renderer.domElement)

  const scene = new THREE.Scene()
  const fog = new THREE.Fog(HORIZON_COLOR, 200, 1200)
  const backdrop = new THREE.Color(HORIZON_COLOR)
  const deepWater = new THREE.Color()
  const seaLight = new THREE.Color()
  const lighting = createLighting(scene, renderer)
  const chunks = createChunks(world, sampler, scene)
  const water = createWater(manifest)
  const grass = createGrass(world, sampler, scene)
  const life = createOutdoorLife(world, sampler, scene, collision, sea)
  const lantern = createLantern()
  const home = manifest.landmarks.reduce((/** @type {any} */ best, /** @type {any} */ l) =>
    (l.footprintTiles > best.footprintTiles ? l : best))
  const avatar = createAvatar(
    world,
    sampler,
    collision,
    findOpenSpot(collision, home.x, home.y + home.footprintTiles / 2 + 1),
    sea,
  )
  const rig = createCameraRig(world, sampler, window.innerWidth / window.innerHeight)
  const input = createInput(renderer.domElement)
  const walk = createIndoorWalk(avatar)
  const places = createPlaces({ manifest, sampler, avatar, walk, rig, overworld: scene })
  const gates = createWaystoneTravel({ manifest, sampler, collision, avatar, scene })
  const sound = createSoundscape(new URLSearchParams(window.location.search).has('quiet'))
  const atmosphere = createAtmosphere({
    lightDirection: lighting.sunDirection,
    rig,
    onThunder: (delay) => sound.thunder(delay),
    map: { width: manifest.widthTiles * ts, depth: manifest.heightTiles * ts },
  })
  const post = createPost(renderer, scene, rig.camera)
  const backend = /** @type {any} */ (renderer.backend).isWebGPUBackend ? 'WebGPU' : 'WebGL 2'
  const hudElement = /** @type {HTMLElement} */ (document.getElementById('hud'))
  const hud = createHud(hudElement, world, sampler, backend)
  const target = new THREE.Vector3()
  let last = performance.now()

  scene.background = backdrop
  scene.fog = fog
  scene.fogNode = hazeNode(fog)
  scene.add(water.mesh, avatar.mesh)
  rig.setViewWidth(ZOOM_PRESETS.middle)

  const resize = () => {
    renderer.setSize(window.innerWidth, window.innerHeight)
    rig.resize(window.innerWidth / window.innerHeight)
  }

  window.addEventListener('resize', resize)
  resize()

  for (const event of ['keydown', 'pointerdown']) {
    window.addEventListener(event, () => sound.wake())
  }

  const bystanders = createBystanders(manifest, sampler)
  const keys = bindKeys({ input, rig, avatar, atmosphere, sound, places, life, bystanders })

  for (const id of ['hud', 'help']) {
    /** @type {HTMLElement} */ (document.getElementById(id)).hidden = false
  }

  /** @type {HTMLElement} */ (document.getElementById('status')).remove()

  const frame = () => {
    const now = performance.now()
    const frameMs = now - last
    const dt = frameLength(frameMs / 1000)
    const here = whereabouts(
      manifest, sampler, avatar.state.x, avatar.state.y, avatar.state.altitude,
    )
    const { terrain, latitude } = here
    const air = atmosphere.advance(dt, now, own(ARID, terrain) ?? 0)
    const room = places.current()

    // Lamp glass is shared by everything that carries a light, indoors and out.
    lightLamps(air.light.day, air.light.hour)
    // The sea of this frame, for the rules and for the picture alike: its tide by the
    // hour and its swell by the clock.
    sea.seconds = now / 1000
    sea.tide = turnTide(air.light.hour)
    turnSwell(sea.seconds, manifest.widthTiles * ts, manifest.heightTiles * ts)

    keys.tick(dt)

    foliageFocus.value = rig.firstPerson() ? 0 : rig.distance()
    clothWind.value = !room || room.outdoor ? air.conditions.wind : 0
    const freezing = room ? Boolean(room.cold) : here.freezing

    last = now

    if (room) {
      const door = places.doorHere()

      walk.update(dt, input.move(), input.running(), rig.yaw(), room)
      room.onMove?.(walk.position.x, walk.position.z)
      room.animate?.(now / 1000, dt, air)
      target.set(walk.position.x, 1.5, walk.position.z)
      rig.update(dt, input.takeLook(), target)

      if (room.outdoor) {
        atmosphere.dress({ stage: room.scene, dt, now, seaHeight: 0, freezing })
      }

      // The lantern lights a yard after dark and a dungeon always. Under a roof with a
      // fire burning it is not needed.
      const need = room.outdoor ? 1 - air.light.day : /cavern|crypt/.test(room.title) ? 0.6 : 0

      lantern(room.scene, walk.position.x, 0, walk.position.z, need, now)

      sound.update(dt, listenIndoors(room, walk.speed(), air, freezing, Boolean(room.hearth)))
      post.render(room.scene)
      hud.update(frameMs, avatar.state, rig.viewWidthTiles(), {
        indoors: places.path(),
        weather: atmosphere.weather.name(),
        hour: air.light.hour,
        prompt: keys.speech() || (places.personHere()
          ? 'Press E to talk'
          : door ? `Press E to ${door.label}` : ''),
      })

      return
    }

    const landmark = places.doorway()
    const hailed = !avatar.state.flying
      && (life.travellerNear(avatar.state.x, avatar.state.y)
        ?? bystanders(
          avatar.state.x,
          avatar.state.y,
          air.conditions.fall < DRIVEN_IN ? air.light.day : 0,
        ))

    const gateNotice = gates.update(dt, air.light, now / 1000)

    avatar.update(dt, input.move(), input.running(), rig.yaw(), input.depth())
    target.set(avatar.state.x * ts, avatar.state.altitude + 1.5, avatar.state.y * ts)
    rig.update(dt, input.takeLook(), target)

    water.sky.copy(air.haze)
    water.update(
      target.x,
      target.z,
      now / 1000,
      freezing ? 0 : air.conditions.fall,
      air.conditions.wind,
    )

    // Under the sea is under its surface where the camera is, which the tide and the
    // swell carry above and below mean sea level.
    const underwater = rig.camera.position.y
      < manifest.seaLevel * ts + sea.riseAt(rig.camera.position.x, rig.camera.position.z)

    grass.update(target.x, target.z, air.conditions.wind, !avatar.state.flying)
    lighting.update(target, rig.distance())
    // Water takes the red out of light, so everything seen from under it is blue-green.
    lighting.setLight(
      underwater ? seaLight.copy(air.light.lightColor).multiply(SEA_LIGHT) : air.light.lightColor,
      air.sunLevel,
      air.skyLevel,
    )
    atmosphere.dress({
      stage: scene,
      dt,
      now,
      seaHeight: manifest.seaLevel * ts,
      hidden: underwater,
      freezing,
      latitude,
      coast: SEAWARD.some(([dx, dy]) =>
        sampler.heightAt(avatar.state.x + dx, avatar.state.y + dy) < manifest.seaLevel - SEA_DEPTH)
        ? 1
        : 0,
    })
    life.update({
      dt, camera: rig.camera, avatar: avatar.state, target, terrain, underwater, freezing, air,
    })

    const dark = avatar.state.flying || underwater ? 0 : 1 - air.light.day

    // The camera's focus is at the avatar's chest, 1.5 m up; the lantern wants its feet.
    lantern(scene, target.x, target.y - 1.5, target.z, dark, now)

    if (underwater) {
      const haze = underwaterHaze(rig.distance())

      fog.color.copy(deepWater.set(UNDERWATER_COLOR).multiplyScalar(air.dim))
      fog.near = haze.near
      fog.far = haze.far
    }
    else {
      // Mist gathers on mild mornings and burns off as the sun climbs. Dry country has
      // none to gather.
      const mist = Math.max(0, 1 - Math.abs(air.light.hour - 6.4) / 1.5)
        * (1 - (own(ARID, terrain) ?? 0)) * (freezing ? 0.4 : 1)
      const sight = air.conditions.visibility * (1 - 0.6 * mist) * (1 - 0.6 * air.dust)

      fog.color.copy(air.haze)
      fog.near = (rig.distance() + 120) * sight * (1 - 0.7 * mist)
      fog.far = sight
        * Math.min(manifest.widthTiles * ts * 0.4, rig.distance() * 1.6 + 700)
    }

    backdrop.copy(fog.color)
    chunks.update(
      avatar.state.x,
      avatar.state.y,
      fog.far / ts + 6,
      freezing ? 0 : air.conditions.fall,
      now / 1000,
    )
    sound.update(dt, listenOutdoors({
      sampler,
      avatar: avatar.state,
      tileSize: ts,
      seaLevel: manifest.seaLevel,
      terrain,
      freezing,
      underwater,
      air,
      fire: life.fireside(avatar.state.x, avatar.state.y),
    }))
    post.render(scene)
    hud.update(frameMs, avatar.state, rig.viewWidthTiles(), {
      indoors: '',
      weather: atmosphere.weather.name(),
      hour: air.light.hour,
      ground: here.onIce ? 'sea ice' : undefined,
      prompt: landmark
        ? `Press E to enter ${landmark.name}`
        : keys.speech() || (hailed ? 'Press E to talk' : gateNotice),
    })
  }

  // If a frame fails, say so on screen and stop. A picture that has silently frozen
  // looks like a hang; one that says what went wrong can be reported and fixed.
  renderer.setAnimationLoop(() => {
    try {
      frame()
    }
    catch (error) {
      renderer.setAnimationLoop(null)
      hudElement.textContent = `Stopped: ${/** @type {Error} */ (error).message}\n`
        + 'Reload the page to start again.'

      throw error
    }
  })

  // For poking at the running scene from the browser console.
  Object.assign(window, {
    overland: {
      world,
      avatar,
      rig,
      chunks,
      hud,
      renderer,
      collision,
      grass,
      walk,
      sound,
      weather: atmosphere.weather,
      daylight: atmosphere.daylight,
      place: places.current,
    },
  })
}

start().catch((error) => {
  const status = document.getElementById('status')

  console.error(error)

  if (status) {
    status.textContent = `Could not start.\n${error.message}`
  }
})
