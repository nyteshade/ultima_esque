# gpu-watch

Prints how much of the GPU each process used, interval by interval, so that a bench's long
frames can be set beside what else was on the GPU at that moment. Apple silicon only: it reads
the per-connection `accumulatedGPUTime` the GPU driver keeps in the I/O registry (no sudo).

Build and run, from the repository root:

```sh
mkdir -p build/gpu-watch
swiftc -O tools/gpu-watch/gpu-watch.swift -o build/gpu-watch/gpu-watch
build/gpu-watch/gpu-watch --interval-ms 5 > build/gpu-watch/watch.tsv &     # Ctrl-C or kill to stop
(cd native && ./target/release/game --bench bench/routes/across-the-map.json --frame-log ../build/gpu-watch/frames-1.tsv)
kill %1
node tools/gpu-watch/join-frames.mjs --watch build/gpu-watch/watch.tsv build/gpu-watch/frames-*.tsv
```

`gpu-watch` writes tab-separated lines with a header: `start_unix_ms`, `end_unix_ms`,
`interval_ms`, `pid`, `process`, `gpu_ms`, `share`. Each interval has one row for all
processes together (pid 0, `(all)`) and one per process that used the GPU in it.
`--interval-ms N` sets the interval (default 10), `--seconds S` stops it by itself.

`join-frames.mjs` takes one watcher log and any number of frame logs (one per bench run) and
prints each run's whole-frame figures, each notable process's usual share, one line per frame
over 8.33 ms (`--over MS` changes that) saying where its time went and who was on the GPU, and
every frame grouped by WindowServer's share while it was drawn.
