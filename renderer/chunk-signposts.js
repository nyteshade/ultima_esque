// @ts-check

import * as THREE from 'three'
import { modelMaterial } from './models/paint.js'
import { buildSignpost } from './models/signpost.js'
import { signpostSites } from './signpost-sites.js'

/**
 * Builds the signposts that stand inside one chunk, one at each place where roads meet.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @returns {THREE.Mesh[]} The posts, positioned relative to the chunk's corner, in meters.
 */
export function buildChunkSignposts(manifest, sampler, cx, cy) {
  return signpostSites(manifest, sampler, cx, cy).map((site) => {
    const post = new THREE.Mesh(buildSignpost(site.ways), modelMaterial)

    post.position.set(site.x, site.y, site.z)
    post.castShadow = true

    return post
  })
}
