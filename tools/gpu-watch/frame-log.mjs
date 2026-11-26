// @ts-check

import { readTsv } from './read-tsv.mjs'

/**
 * One frame of a bench, from a `--frame-log` file. Times are in milliseconds.
 *
 * @typedef {object} Frame
 * @property {number} index Which frame of the route.
 * @property {number} beganUnix When it began, by the system's clock, since 1970.
 * @property {number} began When it began, by the steady clock, since the run's first frame.
 * @property {number} cpu From its beginning until it had been handed to the GPU.
 * @property {number} whole From its beginning until the wait for the GPU returned.
 * @property {number | null} gpuSum The GPU times of its passes added up; null if none.
 * @property {number | null} gpuBegan When the GPU began its first pass, by the GPU's clock.
 * @property {number | null} gpuEnded When the GPU ended its last pass, by the GPU's clock.
 */

/**
 * A time from a log, or null where the log has a dash.
 *
 * @param {string} cell
 * @returns {number | null}
 */
function time(cell) {
  const value = Number(cell)

  return cell === '' || cell === '-' || Number.isNaN(value) ? null : value
}

/**
 * Reads the file `game --bench ROUTE --frame-log FILE` wrote.
 *
 * @param {string} path
 * @returns {Frame[]}
 */
export function readFrameLog(path) {
  const rows = readTsv(path, [
    'frame', 'began_unix_ms', 'began_ms', 'cpu_ms', 'whole_ms',
    'gpu_frame_began_ms', 'gpu_frame_ended_ms',
  ])

  return rows.map((row) => {
    const passes = Object.keys(row)
      .filter((column) => /^gpu_.+_ms$/.test(column) && !column.startsWith('gpu_frame_'))
      .map((column) => time(row[column]))
      .filter((value) => value !== null)

    return {
      index: Number(row.frame),
      beganUnix: Number(row.began_unix_ms),
      began: Number(row.began_ms),
      cpu: Number(row.cpu_ms),
      whole: Number(row.whole_ms),
      gpuSum: passes.length > 0 ? passes.reduce((sum, value) => sum + value, 0) : null,
      gpuBegan: time(row.gpu_frame_began_ms),
      gpuEnded: time(row.gpu_frame_ended_ms),
    }
  })
}

/**
 * How far the GPU's clock is from the steady clock of a run, worked out from the run itself.
 *
 * The GPU stamps a frame's passes with its own clock, which runs at the same rate as the
 * clock the program times its frames on but counts from another moment. The GPU cannot end
 * a frame after the program's wait for it returned, nor begin it before the program began
 * the frame's own work. So for every frame, with `offset` being what must be added to a GPU
 * time to get a steady-clock time:
 *
 *   gpuEnded + offset <= began + whole   so  offset <= began + whole - gpuEnded
 *   gpuBegan + offset >= began           so  offset >= began - gpuBegan
 *
 * The smallest of the first over all frames is `high`, the largest of the second is `low`,
 * and the offset lies between them. `high` is the one used: it is exact but for the time
 * the quickest report of the run took to reach the program, whereas `low` is loose by a
 * whole frame's CPU work. (The end of `cpu` cannot serve as the lower bound: the frame is
 * handed over inside `queue.submit`, which goes on working after it. In each of ten runs
 * measured, one to four frames, all of them frames that uploaded chunks, had their GPU work
 * begin about a millisecond before `cpu` ended.)
 *
 * @param {Frame[]} frames
 * @returns {{ low: number, high: number } | null} Null when no frame has GPU clock times.
 */
export function gpuClockOffset(frames) {
  let low = -Infinity
  let high = Infinity

  for (const frame of frames) {
    if (frame.gpuBegan !== null && frame.gpuEnded !== null) {
      low = Math.max(low, frame.began - frame.gpuBegan)
      high = Math.min(high, frame.began + frame.whole - frame.gpuEnded)
    }
  }

  return Number.isFinite(low) && Number.isFinite(high) ? { low, high } : null
}

/**
 * Where a frame's wait for the GPU went: before the GPU began it, while the GPU worked on
 * it, and after the GPU ended it until the program's wait returned.
 *
 * @param {Frame} frame
 * @param {{ low: number, high: number } | null} offset From `gpuClockOffset` over the run.
 * @returns {{ before: number, during: number, after: number } | null} In milliseconds, with
 *   the offset at its `high`: `after` is then how much longer this frame's end took to be
 *   reported than the quickest report of the run, and is never below 0; `before` is from the
 *   end of `cpu` until the GPU began, too long by what that quickest report took (at most
 *   `high - low`). Null for a frame without GPU clock times.
 */
export function splitWait(frame, offset) {
  if (offset === null || frame.gpuBegan === null || frame.gpuEnded === null) {
    return null
  }

  return {
    before: frame.gpuBegan + offset.high - (frame.began + frame.cpu),
    during: frame.gpuEnded - frame.gpuBegan,
    after: frame.began + frame.whole - (frame.gpuEnded + offset.high),
  }
}
