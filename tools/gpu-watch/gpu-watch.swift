// gpu-watch: how much of the GPU each process used, interval by interval.
//
// Apple's GPU driver keeps, for every connection a process has open to the GPU, the GPU time
// that connection's work has taken since it was opened. The figures are in the I/O registry,
// readable without privileges: under each IOAccelerator (the GPU), one user-client entry per
// connection, carrying
//   "IOUserClientCreator" = "pid 191, WindowServer"
//   "AppUsage" = ({"API"="Metal", "accumulatedGPUTime"=<nanoseconds>, ...}, ...)
// (`ioreg -r -c IOAccelerator -l` shows them). This program reads them at a fixed interval
// and prints, for every process whose total moved, by how much: its GPU time in the interval
// and that time as a share of the interval. The driver adds a piece of work's GPU time to
// the total when the work is finished, so work that spans two readings is counted whole in
// the later one.
//
// Output is tab-separated with a header. Each interval gives one row for all processes
// together (pid 0, process "(all)"), then one row per process that used the GPU in it. An
// interval in which nothing used the GPU still gives its "(all)" row, so the intervals can
// be counted. Times are Unix milliseconds by the system's clock, to set beside the
// `began_unix_ms` column of `game --bench ... --frame-log`.
//
// Build and run: see README.md beside this file.

import Foundation
import IOKit

/// Interval between two readings when `--interval-ms` is not given, in milliseconds: fine
/// enough to tell which of two display refreshes (16.7 ms apart at 60 Hz) a burst of work
/// fell in, while one reading costs a small part of it (the program prints the measured cost
/// of a reading when it ends).
let defaultIntervalMilliseconds = 10.0

/// How often every connection is looked at again for ones that have begun GPU work, in
/// seconds. A process that starts using the GPU is therefore missing from the output for up
/// to this long, and its work before it was found is never counted. One second keeps the
/// cost of the walks (several milliseconds each) under one percent of a core.
let walkEverySeconds = 1.0

/// The shortest interval accepted, in milliseconds: below this the readings themselves take
/// most of the interval.
let shortestIntervalMilliseconds = 1.0

let nanosecondsPerMillisecond = 1_000_000.0
let millisecondsPerSecond = 1000.0

/// One reading: the accumulated GPU time of every connection, by registry entry and by the
/// entry's place in its "AppUsage" list.
struct Reading {
  /// When the reading began, by the steady clock, in nanoseconds.
  var steadyNanoseconds: UInt64
  /// When the reading began, by the system's clock, in Unix milliseconds.
  var unixMilliseconds: Double
  /// Accumulated GPU nanoseconds per connection. The key is the registry entry's ID and the
  /// index within its "AppUsage" list.
  var accumulated: [ConnectionKey: UInt64] = [:]
  /// Which process each connection belongs to.
  var owner: [ConnectionKey: ProcessKey] = [:]
}

struct ConnectionKey: Hashable {
  var entry: UInt64
  var index: Int
}

struct ProcessKey: Hashable {
  var pid: Int
  var name: String
}

/// "pid 191, WindowServer" as a pid and a name. The driver cuts the name at 16 characters.
func parseCreator(_ creator: String) -> ProcessKey? {
  guard creator.hasPrefix("pid ") else {
    return nil
  }

  let rest = creator.dropFirst(4)
  guard let comma = rest.firstIndex(of: ","), let pid = Int(rest[..<comma]) else {
    return nil
  }

  let name = rest[rest.index(after: comma)...].trimmingCharacters(in: .whitespaces)

  return ProcessKey(pid: pid, name: name)
}

func steadyNow() -> UInt64 {
  clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
}

func unixNow() -> Double {
  Date().timeIntervalSince1970 * millisecondsPerSecond
}

/// A connection that has done GPU work, kept open between readings.
struct Connection {
  /// The registry entry, retained until the connection is dropped.
  var object: io_registry_entry_t
  /// The registry's own number for the entry, which no other entry ever has.
  var entry: UInt64
  var process: ProcessKey
}

/// The "AppUsage" list of one connection, or nil when the entry has gone or has none.
func appUsage(of client: io_registry_entry_t) -> [[String: Any]]? {
  IORegistryEntryCreateCFProperty(client, "AppUsage" as CFString, kCFAllocatorDefault, 0)?
    .takeRetainedValue() as? [[String: Any]]
}

/// Walks every connection to every GPU and returns those that have done GPU work. Most
/// connections never have, and asking each of them every time is what makes a walk cost
/// several milliseconds; so the walk is done once in a while and the readings between ask
/// only the connections it found.
func findConnections() -> [Connection] {
  var found: [Connection] = []
  var accelerators: io_iterator_t = 0

  guard
    IOServiceGetMatchingServices(
      kIOMainPortDefault, IOServiceMatching("IOAccelerator"), &accelerators) == KERN_SUCCESS
  else {
    return found
  }

  defer { IOObjectRelease(accelerators) }

  while case let accelerator = IOIteratorNext(accelerators), accelerator != 0 {
    defer { IOObjectRelease(accelerator) }

    var clients: io_iterator_t = 0

    guard IORegistryEntryGetChildIterator(accelerator, kIOServicePlane, &clients) == KERN_SUCCESS
    else {
      continue
    }

    defer { IOObjectRelease(clients) }

    while case let client = IOIteratorNext(clients), client != 0 {
      var entry: UInt64 = 0

      guard
        let usage = appUsage(of: client), !usage.isEmpty,
        let creator = IORegistryEntryCreateCFProperty(
          client, "IOUserClientCreator" as CFString, kCFAllocatorDefault, 0)?
          .takeRetainedValue() as? String,
        let process = parseCreator(creator),
        IORegistryEntryGetRegistryEntryID(client, &entry) == KERN_SUCCESS
      else {
        IOObjectRelease(client)

        continue
      }

      found.append(Connection(object: client, entry: entry, process: process))
    }
  }

  return found
}

/// Reads the accumulated GPU time of each of `connections`.
func takeReading(of connections: [Connection]) -> Reading {
  var reading = Reading(steadyNanoseconds: steadyNow(), unixMilliseconds: unixNow())

  for connection in connections {
    guard let usage = appUsage(of: connection.object) else {
      continue
    }

    for (index, item) in usage.enumerated() {
      guard let nanoseconds = (item["accumulatedGPUTime"] as? NSNumber)?.uint64Value else {
        continue
      }

      let key = ConnectionKey(entry: connection.entry, index: index)

      reading.accumulated[key] = nanoseconds
      reading.owner[key] = connection.process
    }
  }

  return reading
}

/// GPU nanoseconds each process used between two readings. A connection that is in only one
/// of them counts nothing: one first seen now may have been at work long before the walk
/// that found it, and what one that went away used at the last can no longer be read.
func used(from earlier: Reading, to later: Reading) -> [ProcessKey: UInt64] {
  var perProcess: [ProcessKey: UInt64] = [:]

  for (key, now) in later.accumulated {
    guard let before = earlier.accumulated[key], now > before, let process = later.owner[key]
    else {
      continue
    }

    perProcess[process, default: 0] += now - before
  }

  return perProcess
}

func fail(_ message: String) -> Never {
  FileHandle.standardError.write(Data((message + "\n").utf8))
  exit(2)
}

let usage = """
  gpu-watch [--interval-ms N] [--seconds S]

  Prints each process's GPU time per interval as tab-separated lines, until interrupted
  (Ctrl-C or SIGTERM) or for S seconds.
    --interval-ms N   milliseconds between readings (default \(defaultIntervalMilliseconds))
    --seconds S       stop after S seconds
  """

var intervalMilliseconds = defaultIntervalMilliseconds
var stopAfterSeconds: Double? = nil
var arguments = CommandLine.arguments.dropFirst()

while let argument = arguments.popFirst() {
  switch argument {
  case "--interval-ms":
    guard let value = arguments.popFirst().flatMap(Double.init),
      value >= shortestIntervalMilliseconds
    else {
      fail("--interval-ms takes a number of milliseconds, \(shortestIntervalMilliseconds) or more")
    }

    intervalMilliseconds = value
  case "--seconds":
    guard let value = arguments.popFirst().flatMap(Double.init), value > 0 else {
      fail("--seconds takes a number of seconds above 0")
    }

    stopAfterSeconds = value
  case "--help", "-h":
    print(usage)
    exit(0)
  default:
    fail("unknown option \(argument)\n\(usage)")
  }
}

// A signal only sets this; the loop ends at its next turn, so the last line is whole.
nonisolated(unsafe) var interrupted: sig_atomic_t = 0

signal(SIGINT) { _ in interrupted = 1 }
signal(SIGTERM) { _ in interrupted = 1 }

// Lines are written whole and at once, so a reader following the file never sees half a line.
setvbuf(stdout, nil, _IOLBF, 0)
print("start_unix_ms\tend_unix_ms\tinterval_ms\tpid\tprocess\tgpu_ms\tshare")

let intervalNanoseconds = UInt64(intervalMilliseconds * nanosecondsPerMillisecond)
var connections = findConnections()
var walked = steadyNow()
var previous = takeReading(of: connections)
let began = previous.steadyNanoseconds
var due = began + intervalNanoseconds
var readings = 0
var readingNanoseconds: UInt64 = 0

while interrupted == 0 {
  if let stopAfterSeconds,
    Double(steadyNow() - began) >= stopAfterSeconds * millisecondsPerSecond
      * nanosecondsPerMillisecond
  {
    break
  }

  let now = steadyNow()

  if due > now {
    // Sleeps until the reading is due; a signal ends the sleep early and the loop sees it.
    var wait = timespec(
      tv_sec: Int((due - now) / 1_000_000_000), tv_nsec: Int((due - now) % 1_000_000_000))

    nanosleep(&wait, nil)

    if interrupted != 0 {
      break
    }
  }

  if Double(steadyNow() - walked) >= walkEverySeconds * millisecondsPerSecond
    * nanosecondsPerMillisecond
  {
    for connection in connections {
      IOObjectRelease(connection.object)
    }

    connections = findConnections()
    walked = steadyNow()
  }

  let current = takeReading(of: connections)

  readings += 1
  readingNanoseconds += steadyNow() - current.steadyNanoseconds

  // The share is of the time that really passed between the two readings, which is the
  // interval asked for only when this process was woken on time.
  let elapsedNanoseconds = Double(current.steadyNanoseconds - previous.steadyNanoseconds)
  let elapsedMilliseconds = elapsedNanoseconds / nanosecondsPerMillisecond
  let perProcess = used(from: previous, to: current)
  let total = perProcess.values.reduce(0, +)
  let stamp = String(
    format: "%.3f\t%.3f\t%.3f", previous.unixMilliseconds, current.unixMilliseconds,
    elapsedMilliseconds)
  let row = { (pid: Int, name: String, nanoseconds: UInt64) in
    print(
      String(
        format: "%@\t%d\t%@\t%.3f\t%.4f", stamp, pid, name,
        Double(nanoseconds) / nanosecondsPerMillisecond,
        Double(nanoseconds) / elapsedNanoseconds))
  }

  row(0, "(all)", total)

  for (process, nanoseconds) in perProcess.sorted(by: { $0.value > $1.value }) {
    row(process.pid, process.name, nanoseconds)
  }

  previous = current
  due += intervalNanoseconds

  // After a late wake-up, the next reading is due one interval from now, not in the past.
  let after = steadyNow()

  if due < after {
    due = after + intervalNanoseconds
  }
}

if readings > 0 {
  FileHandle.standardError.write(
    Data(
      String(
        format: "gpu-watch: %d readings, %.3f ms of CPU time each on average\n", readings,
        Double(readingNanoseconds) / Double(readings) / nanosecondsPerMillisecond
      ).utf8))
}
