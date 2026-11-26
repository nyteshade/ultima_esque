// @ts-check

// Sets the long frames of bench runs beside what each process did on the GPU at that moment.
//
//   node tools/gpu-watch/join-frames.mjs --watch WATCH.tsv [--over MS] FRAMES.tsv...
//
// WATCH.tsv is what gpu-watch printed while the benches ran; each FRAMES.tsv is what one
// `game --bench ROUTE --frame-log FRAMES.tsv` wrote. Prints, per run, the whole-frame
// figures and each notable process's usual share of the GPU; then one line per frame that
// took longer than MS, saying where its time went and what the notable processes' shares
// were in the watcher intervals that cover it, beside their usual share over stretches of
// the same length in that run.

import { basename } from 'node:path'

import { gpuClockOffset, readFrameLog, splitWait } from './frame-log.mjs'
import { nearestRank } from './nearest-rank.mjs'
import { intervalsCovering, readWatchLog, shareOver } from './watch-log.mjs'

/**
 * A frame longer than this is listed, in milliseconds, unless `--over` says otherwise: a
 * frame at 120 a second. Same value as FRAME_BUDGET_MILLISECONDS in
 * native/game/src/bench/bench_record.rs.
 */
const FRAME_BUDGET_MILLISECONDS = 1000 / 120

/** The process that draws the desktop: always listed, since it is the one suspected. */
const COMPOSITOR = 'WindowServer'

/**
 * A process is worth a column when its share of the GPU over a whole run reaches this
 * (0 to 1): one part in a hundred, a tenth of a millisecond of GPU time per 10 ms. Below
 * that, it could not hold a frame up by the milliseconds a long frame is long by, unless it
 * did so in one burst, which the next figure catches.
 */
const NOTABLE_SHARE_OF_A_RUN = 0.01

/**
 * A process is also worth a column when, in the intervals covering some long frame, its
 * share reaches this (0 to 1): a tenth, about a millisecond in the 10 ms such intervals
 * usually span, which is the least that could account for a frame being late.
 */
const NOTABLE_SHARE_AT_A_LONG_FRAME = 0.1

/**
 * Edges of the groups every frame is sorted into by the compositor's share of the GPU in the
 * intervals covering it (0 to 1). A share, not a time, so that a long frame is not put in a
 * higher group merely for covering more intervals. A frame of this bench takes about 4 ms of
 * every 4, and is late past 8.33; the groups go in steps of a twentieth from nothing to a
 * fifth, then to three tenths and beyond, which is where the compositor's share in single
 * intervals was seen to reach (its 95th percentile was 14% to 19%, its worst 21% to 58%).
 */
const COMPOSITOR_SHARE_EDGES = [0, 0.05, 0.1, 0.15, 0.2, 0.3, Infinity]

/** The share (0 to 1) taken as the top of a process's usual range: the 95th percentile. */
const USUAL_TOP = 0.95

/**
 * @typedef {import('./frame-log.mjs').Frame} Frame
 * @typedef {import('./watch-log.mjs').Interval} Interval
 *
 * @typedef {object} Run
 * @property {string} name
 * @property {Frame[]} frames
 * @property {{ low: number, high: number } | null} offset The GPU clock's, from the run.
 * @property {Interval[]} intervals The watcher's intervals during the run.
 * @property {Frame[]} long The frames over the limit.
 */

/**
 * @param {number} value
 * @param {number} digits
 * @returns {string} A dash for a missing figure.
 */
function number(value, digits = 2) {
  return Number.isFinite(value) ? value.toFixed(digits) : '-'
}

/**
 * @param {number} share 0 to 1.
 * @returns {string}
 */
function percent(share) {
  return Number.isFinite(share) ? `${(share * 100).toFixed(1)}%` : '-'
}

/**
 * A process's share of the GPU over every stretch of `count` intervals in a row.
 *
 * @param {Interval[]} intervals
 * @param {string} process
 * @param {number} count
 * @returns {number[]}
 */
function sharesOverStretches(intervals, process, count) {
  const shares = []

  for (let first = 0; first + count <= intervals.length; first++) {
    shares.push(shareOver(intervals.slice(first, first + count), process).share)
  }

  return shares
}

/**
 * @param {string[]} argv
 * @returns {{ watch: string, over: number, logs: string[] }}
 */
function parseArguments(argv) {
  let watch = ''
  let over = FRAME_BUDGET_MILLISECONDS
  const logs = []

  for (let index = 0; index < argv.length; index++) {
    if (argv[index] === '--watch') {
      watch = argv[++index] ?? ''
    }
    else if (argv[index] === '--over') {
      over = Number(argv[++index])
    }
    else {
      logs.push(argv[index])
    }
  }

  if (watch === '' || logs.length === 0 || !(over > 0)) {
    throw new Error(
      'usage: node tools/gpu-watch/join-frames.mjs --watch WATCH.tsv [--over MS] FRAMES.tsv...',
    )
  }

  return { watch, over, logs }
}

/**
 * Prints rows as columns, each as wide as its widest cell.
 *
 * @param {string[][]} rows The first is the header.
 */
function printTable(rows) {
  const widths = rows[0].map((_, column) => Math.max(...rows.map((row) => row[column].length)))

  for (const row of rows) {
    console.log(row.map((cell, column) => cell.padStart(widths[column])).join('  '))
  }
}

const { watch, over, logs } = parseArguments(process.argv.slice(2))
const watched = readWatchLog(watch)

/** @type {Run[]} */
const runs = logs.map((log, index) => {
  const frames = readFrameLog(log)
  const from = frames[0]?.beganUnix ?? 0
  const last = frames.at(-1)
  const to = last === undefined ? 0 : last.beganUnix + last.whole

  return {
    name: `${index + 1} (${basename(log)})`,
    frames,
    offset: gpuClockOffset(frames),
    intervals: intervalsCovering(watched, from, to),
    long: frames.filter((frame) => frame.whole > over),
  }
})

// Which processes get a column: the compositor, and any that was notable in some run.
const notable = new Set([COMPOSITOR])

for (const run of runs) {
  const names = new Set(run.intervals.flatMap((interval) => [...interval.gpu.keys()]))

  for (const name of names) {
    const atLongFrames = run.long.some((frame) => {
      const covering = intervalsCovering(
        run.intervals, frame.beganUnix, frame.beganUnix + frame.whole,
      )

      return shareOver(covering, name).share >= NOTABLE_SHARE_AT_A_LONG_FRAME
    })

    if (shareOver(run.intervals, name).share >= NOTABLE_SHARE_OF_A_RUN || atLongFrames) {
      notable.add(name)
    }
  }
}

console.log(`frames over ${number(over)} ms; watcher log ${watch}: ${watched.length} intervals`)
console.log('')

for (const run of runs) {
  const whole = run.frames.map((frame) => frame.whole)
  const mean = whole.reduce((sum, value) => sum + value, 0) / whole.length
  const lengths = run.intervals.map((interval) => interval.length)

  console.log(
    `run ${run.name}: ${whole.length} frames; whole frame mean ${number(mean, 3)} ms, ` +
    `p99 ${number(nearestRank(whole, 0.99), 3)} ms, worst ${number(Math.max(...whole), 3)} ms; ` +
    `${run.long.length} over`,
  )
  console.log(
    run.offset === null
      ? '  no GPU clock times in this log, so a wait cannot be split'
      : `  GPU clock placed to within ${number(run.offset.high - run.offset.low, 3)} ms`,
  )
  console.log(
    `  ${run.intervals.length} watcher intervals, median ` +
    `${number(nearestRank(lengths, 0.5), 1)} ms, longest ${number(Math.max(...lengths), 1)} ms; ` +
    'share of the GPU per interval:',
  )

  for (const name of notable) {
    const shares = sharesOverStretches(run.intervals, name, 1)

    console.log(
      `    ${name}: median ${percent(nearestRank(shares, 0.5))}, ` +
      `p95 ${percent(nearestRank(shares, USUAL_TOP))}, ` +
      `worst ${percent(Math.max(...shares))}, ` +
      `over the run ${percent(shareOver(run.intervals, name).share)}`,
    )
  }
}

console.log('')
console.log(
  'long frames. whole = cpu + before + gpu span + after: cpu is the work until the frame was ' +
  'handed to the GPU, before is from then until the GPU began it, after is from the GPU ' +
  'ending it until the wait returned. gpu sum is its passes added up (they overlap). Per ' +
  'process: its share of the GPU in the watcher intervals covering the frame (its GPU ms in ' +
  'them), then its median and p95 share over every stretch of as many intervals in that ' +
  'run; ">p95" marks a share above the usual range. longest is the longest of the covering ' +
  'intervals: the watcher asks for equal ones, so one much longer than the rest means the ' +
  'watcher itself was not given the CPU on time.',
)

const header = [
  'run', 'frame', 'whole', 'cpu', 'before', 'gpu span', 'after', 'gpu sum', 'intervals',
  'longest',
  ...[...notable].flatMap((name) => [name, 'median', 'p95', '']),
]
const rows = [header]
/** @type {Map<string, number>} */
const above = new Map()
let listed = 0

for (const [index, run] of runs.entries()) {
  for (const frame of run.long) {
    const covering = intervalsCovering(
      run.intervals, frame.beganUnix, frame.beganUnix + frame.whole,
    )
    const length = covering.reduce((sum, interval) => sum + interval.length, 0)
    const split = splitWait(frame, run.offset)
    const row = [
      String(index + 1),
      String(frame.index),
      number(frame.whole),
      number(frame.cpu),
      number(split?.before ?? Number.NaN),
      number(split?.during ?? Number.NaN),
      number(split?.after ?? Number.NaN),
      number(frame.gpuSum ?? Number.NaN),
      `${covering.length} (${number(length, 1)} ms)`,
      number(Math.max(...covering.map((interval) => interval.length)), 1),
    ]

    listed += 1

    for (const name of notable) {
      const { gpu, share } = shareOver(covering, name)
      const usual = sharesOverStretches(run.intervals, name, Math.max(1, covering.length))
      const top = nearestRank(usual, USUAL_TOP)
      const isAbove = share > top

      if (isAbove) {
        above.set(name, (above.get(name) ?? 0) + 1)
      }

      row.push(
        `${percent(share)} (${number(gpu)} ms)`,
        percent(nearestRank(usual, 0.5)),
        percent(top),
        isAbove ? '>p95' : '',
      )
    }

    rows.push(row)
  }
}

printTable(rows)
console.log('')

for (const name of notable) {
  console.log(
    `${name}: above its p95 at ${above.get(name) ?? 0} of ${listed} long frames ` +
    `(a stretch picked at random is above it 1 time in ${Math.round(1 / (1 - USUAL_TOP))})`,
  )
}

// Every frame, long or not, by the compositor's share of the GPU while it was drawn: if the
// compositor is what makes frames late, frames get longer from group to group.
console.log('')
console.log(
  `every frame of every run, by ${COMPOSITOR}'s share of the GPU in the watcher intervals ` +
  'covering the frame:',
)

/** @type {number[][]} */
const groups = COMPOSITOR_SHARE_EDGES.slice(1).map(() => [])

for (const run of runs) {
  for (const frame of run.frames) {
    const covering = intervalsCovering(
      run.intervals, frame.beganUnix, frame.beganUnix + frame.whole,
    )
    const { share } = shareOver(covering, COMPOSITOR)
    const group = COMPOSITOR_SHARE_EDGES.findLastIndex((edge) => share >= edge)

    // A frame no interval covers (the watcher was not running) has no share and no group.
    if (group >= 0) {
      groups[Math.min(group, groups.length - 1)].push(frame.whole)
    }
  }
}

printTable([
  [`${COMPOSITOR} share`, 'frames', 'mean', 'median', 'p95', 'p99', 'worst', 'over', 'over %'],
  ...groups.map((whole, group) => {
    const late = whole.filter((value) => value > over).length
    const from = percent(COMPOSITOR_SHARE_EDGES[group])
    const to = COMPOSITOR_SHARE_EDGES[group + 1]

    return [
      Number.isFinite(to) ? `${from} to ${percent(to)}` : `${from} up`,
      String(whole.length),
      number(whole.reduce((sum, value) => sum + value, 0) / whole.length),
      number(nearestRank(whole, 0.5)),
      number(nearestRank(whole, 0.95)),
      number(nearestRank(whole, 0.99)),
      number(whole.length > 0 ? Math.max(...whole) : Number.NaN),
      String(late),
      percent(late / whole.length),
    ]
  }),
])
