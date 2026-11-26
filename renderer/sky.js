// @ts-check

import * as THREE from 'three'
import { smoothstep } from '/shared/noise.mjs'
import { mulberry32 } from '/shared/rng.mjs'
import { createMoonFace } from './moon.js'

/** Sky colors by day, from the haze at the horizon up to the zenith. */
export const HORIZON_COLOR = '#c4d8ec'
const ZENITH_COLOR = '#3d78c8'

/** Color of the whole sky under heavy cloud, and of the haze that goes with it. */
export const OVERCAST_COLOR = '#99a2aa'

/**
 * Paints the night sky: a deep blue that lightens a little toward the horizon, scattered
 * with stars of different brightness and a faint band where they crowd together.
 *
 * @returns {THREE.CanvasTexture} The sky, laid out to wrap once around a sphere.
 */
function createStarTexture() {
  const canvas = document.createElement('canvas')

  canvas.width = 4096
  canvas.height = 2048

  const context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext('2d'))
  const rng = mulberry32(31337)
  const fill = context.createLinearGradient(0, 0, 0, canvas.height)

  fill.addColorStop(0, '#03060f')
  fill.addColorStop(0.5, '#0a1224')
  fill.addColorStop(1, '#0a1224')
  context.fillStyle = fill
  context.fillRect(0, 0, canvas.width, canvas.height)

  for (let star = 0; star < 5200; star++) {
    const banded = rng() < 0.35
    const x = rng() * canvas.width
    const y = banded
      ? canvas.height
        * (0.28 + 0.1 * Math.sin(x / canvas.width * Math.PI * 2) + 0.06 * (rng() - 0.5))
      : Math.acos(rng()) / Math.PI * canvas.height
    const bright = rng()
    const size = bright > 0.985 ? 2 : 1

    context.fillStyle = `hsl(${200 + rng() * 50} 40% ${55 + bright * 45}%)`
    context.globalAlpha = 0.35 + 0.65 * bright
    context.fillRect(x, y, size, size)
  }

  const texture = new THREE.CanvasTexture(canvas)

  texture.colorSpace = THREE.SRGBColorSpace

  return texture
}

/**
 * Paints a soft round glow that fades from its middle to nothing at its edge.
 *
 * @returns {THREE.CanvasTexture} The glow.
 */
function createGlowTexture() {
  const canvas = document.createElement('canvas')

  canvas.width = 128
  canvas.height = 128

  const context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext('2d'))
  const fade = context.createRadialGradient(64, 64, 0, 64, 64, 64)

  fade.addColorStop(0, 'rgb(255 255 255 / 100%)')
  fade.addColorStop(0.25, 'rgb(255 255 255 / 45%)')
  fade.addColorStop(1, 'rgb(255 255 255 / 0%)')
  context.fillStyle = fade
  context.fillRect(0, 0, 128, 128)

  const texture = new THREE.CanvasTexture(canvas)

  texture.colorSpace = THREE.SRGBColorSpace

  return texture
}

/**
 * Paints the haze at the horizon: solid at and below eye level, thinning to nothing
 * a little way up the sky.
 *
 * @returns {THREE.CanvasTexture} White, with the haze's thickness as its transparency.
 */
function createHazeTexture() {
  const canvas = document.createElement('canvas')

  canvas.width = 4
  canvas.height = 128

  const context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext('2d'))
  const fill = context.createLinearGradient(0, 0, 0, canvas.height)

  fill.addColorStop(0, 'rgba(255, 255, 255, 0)')
  fill.addColorStop(0.35, 'rgba(255, 255, 255, 0.22)')
  fill.addColorStop(0.62, 'rgba(255, 255, 255, 0.8)')
  fill.addColorStop(0.7, 'rgba(255, 255, 255, 1)')
  fill.addColorStop(1, 'rgba(255, 255, 255, 1)')
  context.fillStyle = fill
  context.fillRect(0, 0, canvas.width, canvas.height)

  const texture = new THREE.CanvasTexture(canvas)

  texture.colorSpace = THREE.SRGBColorSpace

  return texture
}

/**
 * Creates the sky: a daytime dome that fades from horizon haze to deep blue, a night dome
 * of stars that shows through as the light goes, a sun with a glow, a moon, and a gray
 * veil for overcast weather. A band of haze rings the horizon in the same color the
 * distance fades to, so far hills melt into the sky at any hour instead of standing out
 * against it. The whole sky follows the camera, so it is always far away.
 *
 * @returns {{ group: THREE.Group, update: (camera: THREE.Camera,
 *   daylight: import('./daylight.js').Daylight, gray: number, haze: THREE.Color) => void }}
 *   The sky and the function that sets it for the time of day, for how overcast it is,
 *   0–1, and for the color of the distant haze.
 */
export function createSky() {
  const radius = 3400
  const geometry = new THREE.SphereGeometry(radius, 48, 24)
  const position = geometry.getAttribute('position')
  const colors = new Float32Array(position.count * 3)
  const horizon = new THREE.Color(HORIZON_COLOR)
  const zenith = new THREE.Color(ZENITH_COLOR)
  const color = new THREE.Color()

  for (let i = 0; i < position.count; i++) {
    const up = Math.max(0, position.getY(i) / radius)

    color.copy(horizon).lerp(zenith, Math.pow(smoothstep(0, 1, up), 0.6))
    colors.set([color.r, color.g, color.b], i * 3)
  }

  geometry.setAttribute('color', new THREE.BufferAttribute(colors, 3))

  /**
   * @param {THREE.BufferGeometry} shape - Shape.
   * @param {THREE.MeshBasicMaterialParameters} look - Material settings.
   * @param {number} order - Draw order. Lower draws first.
   * @returns {THREE.Mesh<THREE.BufferGeometry, THREE.MeshBasicMaterial>} A sky layer.
   */
  const layer = (shape, look, order) => {
    const mesh = new THREE.Mesh(shape, new THREE.MeshBasicMaterial({
      fog: false,
      depthWrite: false,
      ...look,
    }))

    mesh.renderOrder = order

    return mesh
  }
  const dome = layer(geometry, { vertexColors: true, side: THREE.BackSide }, -8)
  const stars = layer(new THREE.SphereGeometry(radius * 0.99, 48, 24), {
    map: createStarTexture(),
    side: THREE.BackSide,
    transparent: true,
  }, -7)
  const glow = layer(new THREE.CircleGeometry(radius * 0.3, 32), {
    map: createGlowTexture(),
    transparent: true,
    blending: THREE.AdditiveBlending,
  }, -6)
  const disc = layer(new THREE.CircleGeometry(radius * 0.022, 32), { color: '#fffbe8' }, -5)
  const face = createMoonFace()
  const moon = layer(new THREE.PlaneGeometry(radius * 0.044, radius * 0.044), {
    map: face.texture,
    transparent: true,
  }, -5)
  let drawnPhase = -1
  const veil = layer(new THREE.SphereGeometry(radius * 0.97, 24, 12), {
    side: THREE.BackSide,
    transparent: true,
  }, -4)
  const ring = new THREE.CylinderGeometry(radius * 0.96, radius * 0.96, radius * 0.5, 48, 1, true)
  const band = layer(ring, {
    map: createHazeTexture(),
    side: THREE.BackSide,
    transparent: true,
  }, -6.5)
  const group = new THREE.Group()
  const warm = new THREE.Color('#ffc79a')
  const white = new THREE.Color('#ffffff')
  const overcast = new THREE.Color(OVERCAST_COLOR)

  band.position.y = radius * 0.15
  group.add(dome, stars, band, glow, disc, moon, veil)

  return {
    group,
    update: (camera, daylight, gray, haze) => {
      const light = 0.03 + 0.97 * daylight.day

      // Under heavy cloud the haze sits in front of the overcast, so the far hills
      // still fade into the sky and not into something a shade darker.
      band.material.color.copy(haze)
      band.renderOrder = gray > 0.3 ? -3.5 : -6.5

      group.position.copy(camera.position)
      dome.material.color.lerpColors(white, warm, daylight.dusk * 0.55).multiplyScalar(light)
      stars.material.opacity = (1 - daylight.day) * (1 - gray)
      stars.visible = stars.material.opacity > 0.01
      veil.material.opacity = gray
      veil.material.color.copy(overcast).multiplyScalar(0.06 + 0.94 * daylight.day)
      veil.visible = gray > 0.01

      for (const body of [disc, glow]) {
        body.position.copy(daylight.sun).multiplyScalar(radius * 0.96)
        body.lookAt(camera.position)
        body.visible = daylight.sun.y > -0.06 && gray < 0.4
      }

      glow.material.color.copy(daylight.lightColor)
      glow.material.opacity = (0.55 + 0.45 * daylight.dusk) * (1 - gray)
      moon.position.copy(daylight.moon).multiplyScalar(radius * 0.96)
      moon.lookAt(camera.position)
      moon.visible = daylight.moon.y > 0 && gray < 0.4

      if (Math.abs(daylight.moonPhase - drawnPhase) > 0.01) {
        drawnPhase = daylight.moonPhase
        face.draw(drawnPhase)
      }
    },
  }
}
