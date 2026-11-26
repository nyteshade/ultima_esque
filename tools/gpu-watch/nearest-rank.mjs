// @ts-check

/**
 * The nearest-rank percentile: the smallest sample with at least `share` of the samples at
 * or below it. Always one of the samples, never a blend of two. The same rule as
 * `FrameStats::of` in native/game/src/bench/frame_stats.rs, so figures printed here agree
 * with a bench's own report.
 *
 * @param {number[]} samples Any order; not changed.
 * @param {number} share 0 to 1: 0.5 is the median, 0.95 the 95th percentile.
 * @returns {number} NaN when there are no samples.
 */
export function nearestRank(samples, share) {
  if (samples.length === 0) {
    return Number.NaN
  }

  const sorted = [...samples].sort((a, b) => a - b)
  const rank = Math.max(1, Math.ceil(share * sorted.length))

  return sorted[Math.min(rank, sorted.length) - 1]
}
