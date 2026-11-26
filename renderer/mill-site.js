// @ts-check

/**
 * Works out where a village's windmill stands: a little way north of the village, if the
 * ground there is dry and open.
 *
 * Both the picture of the mill and the collision against it ask here, so they agree.
 *
 * @param {any} manifest - The world manifest.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {any} landmark - A landmark from the manifest.
 * @returns {{ x: number, y: number } | null} The mill's place in tiles, or `null` if the
 *   landmark isn't a village or has nowhere to put one.
 */
export function millSite(manifest, sampler, landmark) {
  if (landmark.kind !== 'village') {
    return null
  }

  const x = landmark.x + Math.cos(landmark.x * 7.3) * 1.5
  const y = landmark.y - 1.35
  const dry = sampler.heightAt(x, y) > manifest.seaLevel + 0.04

  return dry && sampler.blockedAt(x, y) < 0.5 ? { x, y } : null
}
