// @ts-check

import * as THREE from 'three'
import { bloom } from 'three/addons/tsl/display/BloomNode.js'
import { ao } from 'three/addons/tsl/display/GTAONode.js'
import {
  cameraFar, cameraNear, cameraProjectionMatrixInverse, float, getViewPosition,
  interleavedGradientNoise, mix, pass, projectionDepth, renderOutput, screenCoordinate,
  screenUV, smoothstep, uniform, vec4,
} from 'three/tsl'

/**
 * One step between two colors the canvas can hold: it keeps eight bits of each of red,
 * green and blue, so the largest number is 255. `native/render/src/post/dither.rs` works
 * the same step out for the native renderer's targets.
 */
const COLOR_STEP = 1 / 255

/**
 * Creates the final steps of drawing a frame. The scene is drawn, then two things are
 * added to it:
 *
 * - Soft shadow where surfaces crowd together, worked out from the depth of the picture:
 *   under eaves, round the foot of a tree, in the corner of a room. It fades out with
 *   distance as the scene's haze takes over.
 * - A glow spilling from whatever is very bright, such as the sun, a flame or a lamp-lit
 *   window.
 * - A slight darkening toward the corners of the picture, as a lens gives.
 *
 * Last, once the tone curve has brought the picture onto the screen, a grain of one step
 * of the screen's colors is added, which keeps a slow fade such as the dusk sky's from
 * showing as bands.
 *
 * @param {any} renderer - The renderer.
 * @param {THREE.Scene} scene - The scene to start with.
 * @param {THREE.Camera} camera - The camera every scene is seen through.
 * @returns {{ render: (stage: THREE.Scene) => void }} Draws a frame of the given scene.
 */
export function createPost(renderer, scene, camera) {
  const pipeline = new THREE.RenderPipeline(renderer)
  const view = pass(scene, camera)
  const color = view.getTextureNode()

  const occlusion = ao(view.getTextureNode('depth'), null, camera)

  occlusion.resolutionScale = 0.5
  occlusion.radius.value = 1.4
  occlusion.thickness.value = 2.5
  occlusion.samples.value = 12

  // What the haze has hidden casts no visible shadow. Without this, distant trees and
  // rocks that have faded into fog would still show as dark specks of soft shadow. The
  // fade is by distance from the eye, as the haze is: by depth straight ahead, a point
  // toward a corner of the picture is up to a quarter nearer than it is, and its soft
  // shadow would still darken ground the haze has nearly hidden.
  // native/render/src/post/occlusion.wgsl fades the same way.
  const hazeNear = uniform(100)
  const hazeFar = uniform(1000)
  const depth = projectionDepth(view.getTextureNode('depth').r, cameraNear, cameraFar)
  const fromEye = getViewPosition(screenUV, depth, cameraProjectionMatrixInverse).length()
  const lost = smoothstep(hazeNear, hazeFar, fromEye)
  const soft = mix(occlusion.getTextureNode().r, float(1), lost)
  const shaded = color.mul(soft.mul(0.85).add(0.15))

  // A lens gathers a little less light toward its corners.
  const corner = screenUV.sub(0.5).length()
  const vignette = smoothstep(0.42, 0.95, corner).mul(0.34).oneMinus()

  // The tone curve and the screen's encoding are applied here instead of by the pipeline,
  // so that the grain can follow them: the canvas's steps are even in what it stores, so
  // that is where a grain of one step, from half under to half over, hides them. The grain
  // is the same each frame for the same pixel.
  const onScreen = renderOutput(shaded.add(bloom(shaded, 0.42, 0.5, 0.9)).mul(vignette))
  const grain = interleavedGradientNoise(screenCoordinate).sub(0.5).mul(COLOR_STEP)

  pipeline.outputColorTransform = false
  pipeline.outputNode = vec4(onScreen.rgb.add(grain), onScreen.a)

  return {
    render: (stage) => {
      const fog = /** @type {THREE.Fog | null} */ (stage.fog)

      hazeNear.value = fog ? fog.near * 0.5 : 1e5
      hazeFar.value = fog ? fog.near + (fog.far - fog.near) * 0.55 : 1e6
      view.scene = stage
      pipeline.render()
    },
  }
}
