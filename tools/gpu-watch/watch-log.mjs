// @ts-check

import { readTsv } from './read-tsv.mjs'

/**
 * One interval of a gpu-watch log.
 *
 * @typedef {object} Interval
 * @property {number} start When it began, in Unix milliseconds.
 * @property {number} end When it ended, in Unix milliseconds.
 * @property {number} length How long it really was by the steady clock, in milliseconds.
 * @property {Map<string, number>} gpu GPU milliseconds by process name, for the processes
 *   that used the GPU in it. A name several processes share holds their sum.
 */

/**
 * Reads what `gpu-watch` printed.
 *
 * @param {string} path
 * @returns {Interval[]} In the order of the log, which is the order of time.
 */
export function readWatchLog(path) {
  const rows = readTsv(path, [
    'start_unix_ms', 'end_unix_ms', 'interval_ms', 'pid', 'process', 'gpu_ms',
  ])
  /** @type {Interval[]} */
  const intervals = []

  for (const row of rows) {
    const start = Number(row.start_unix_ms)
    let interval = intervals.at(-1)

    if (interval === undefined || interval.start !== start) {
      interval = {
        start,
        end: Number(row.end_unix_ms),
        length: Number(row.interval_ms),
        gpu: new Map(),
      }
      intervals.push(interval)
    }

    // pid 0 is the row for all processes together, which the others add up to.
    if (row.pid !== '0') {
      interval.gpu.set(row.process, (interval.gpu.get(row.process) ?? 0) + Number(row.gpu_ms))
    }
  }

  return intervals
}

/**
 * The intervals that overlap a stretch of time.
 *
 * @param {Interval[]} intervals
 * @param {number} from Unix milliseconds.
 * @param {number} to Unix milliseconds.
 * @returns {Interval[]}
 */
export function intervalsCovering(intervals, from, to) {
  return intervals.filter((interval) => interval.start < to && interval.end > from)
}

/**
 * A process's share of the GPU over some intervals taken together: its GPU time in them
 * over their length.
 *
 * @param {Interval[]} intervals
 * @param {string} process
 * @returns {{ gpu: number, share: number }} `gpu` in milliseconds; `share` 0 to 1, or NaN for
 *   no intervals.
 */
export function shareOver(intervals, process) {
  const gpu = intervals.reduce((sum, interval) => sum + (interval.gpu.get(process) ?? 0), 0)
  const length = intervals.reduce((sum, interval) => sum + interval.length, 0)

  return { gpu, share: length > 0 ? gpu / length : Number.NaN }
}
