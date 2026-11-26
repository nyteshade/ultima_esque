// @ts-check

import { fog as hazed, positionView, reference, renderGroup, smoothstep } from 'three/tsl'

/**
 * Makes the node that fades a scene into its haze by how far each point is from the eye,
 * whichever way the eye looks. Set it as the scene's `fogNode`, beside the `fog` it reads.
 *
 * three.js's own fog measures how far ahead of the camera a point is. The ground is
 * built out to a distance round the avatar, so toward a corner of a wide picture, where a
 * point is further off than it is ahead, the ground's far edge showed before the haze was
 * complete. `haze_at` in `native/render/src/scene/frame.wgsl` is the same measure.
 *
 * @param {import('three').Fog} fog - The haze's colour and the distances from the eye, in
 *   meters, where it begins (`near`) and where it is complete (`far`). They are read each
 *   frame, so the fog can go on being set as before.
 * @returns {any} The node.
 */
export function hazeNode(fog) {
  return hazed(
    reference('color', 'color', fog).setGroup(renderGroup),
    smoothstep(
      reference('near', 'float', fog).setGroup(renderGroup),
      reference('far', 'float', fog).setGroup(renderGroup),
      positionView.length(),
    ),
  )
}
