# Handover: frame rate, freezes and look faults (native game)

Written 2026-11-27 by the Opus agent that did this round. Nothing here is committed; the
coordinator commits. Read `docs/rust-guidelines.md` before touching any Rust: every figure is
a documented `const`, no `unwrap`/`expect` outside tests, one primary type per file, files at
most 400 lines (`native/world/tests/house_rules.rs` checks it), plain short comments.

Working rules that still hold for whoever picks this up:

- Every cargo command and every test or example binary runs at `nice -n 15` with `-j 4`, one
  cargo command at a time. Benches and window runs are the exception: normal priority, and a
  bench only when the 1-minute load average (`uptime`) is under 8.
- Do not run the game in a window while the owner may be at the machine. Check first:
  `ioreg -c IOHIDSystem | awk '/HIDIdleTime/ {print $NF/1000000000; exit}'` prints the seconds
  since the last key or mouse event; under a few minutes means someone is there.
- Another agent (phase 7, people and animals) edits the same checkout: `render/src/life/`,
  `game/src/life/`, `models/src/life/`, the life rules, and small lines in shared files
  (`render/src/lib.rs`, `render/src/scene/scene.rs`, `game/src/bench/offscreen_bench.rs`,
  `game/src/screenshot.rs`, `game/src/window/app/frame.rs`). Re-read a shared file just
  before editing it. While that agent is mid-edit, `cargo build -p game` can fail on its
  files (for example "missing field `life`"); wait and retry, do not "fix" its files.
- Pictures go in `build/screenshots/look-fixes/` with new names. Never delete or overwrite.

---

## (a) DONE

Each item below builds, and was checked as stated.

### A1. Per-part GPU cost, measured honestly (`--pass-costs`)

- `render/src/pass_timer/timed_pass.rs`: two more timed parts, `Cull` (the GPU culling compute
  pass) and `Depths` (the Hi-Z build). Order: shadow0-3, cull, picture, occlusion, depths,
  bloom, output. `COUNT = SHADOWS + 6`.
- `render/src/pass_timer/frame_timing.rs`: `compute_writes` / `compute_writes_of` for compute
  passes. Used in `things/occlusion/occlusion_cull.rs` (`dispatch`) and
  `things/occlusion/hi_z.rs` (`build`).
- `render/src/target/submit_frame.rs` (whole file, 64 lines): `Handing::{Whole, PartByPart}`.
  Part by part, every part is submitted alone and waited for (`gpu.wait()`), so a part's
  time is its own. On Apple GPUs ordinary frames overlap parts, so the per-part figures of an
  ordinary bench are NOT costs (the first baseline showed "occlusion 8 ms, bloom 9 ms", which
  is overlap, not cost).
- `render/src/scene/draw.rs`: `Scene::draw` takes `between: &mut dyn FnMut(&mut
  CommandEncoder)`, called between parts. Also split into `draw_picture` (all parts but the
  last) and `draw_output` (the last pass, into the screen).
- `render/src/target/offscreen_target.rs`: `draw_part_by_part`.
- `game/src/options/mode.rs` (`Mode::Bench { part_by_part }`), `options/options.rs`
  (`--pass-costs`, refused with `--in-window`), `options/usage.rs`, `run.rs`,
  `bench/offscreen_bench.rs` (calls `draw_part_by_part`), `tests/plain/options.rs`.
- Checked: builds, options test updated. NOT yet run as a bench (the machine stayed above
  load 8 from the owner's own work). See (c) P1.

### A2. Per-step frame log for long frames (freeze hunting)

- `game/src/frame_steps.rs` (new, 100 lines): `FrameSteps` records the time of each named step
  of a frame on the program's thread; a frame of 100 ms or more (`LOGGED_FROM_MILLISECONDS`)
  is printed to stderr with each step, chunks uploaded, models uploaded with megabytes and ms.
- Window: `game/src/window/app/frame.rs` (steps: view, weather and lights, text and sound,
  movers and gates, prepare, draw/wait for the display/present, after; plus the time spent
  in the event loop before the frame). `App` gained `frame_ended` and `last_waited`
  (`window/app/app.rs`).
- Offscreen bench: `game/src/bench/offscreen_bench.rs` (steps: route, weather, lights,
  movers, gates, prepare, submit, gpu wait).
- `render/src/scene/scene_report.rs`: `models_uploaded`, `model_bytes_uploaded`,
  `model_upload_microseconds`. The bench prints "models uploaded on the way: N, X MB; most in
  a frame: Y MB, longest Z ms" (`game/src/bench/bench_record.rs`).

### A3. Freeze cause 1 FIXED and VERIFIED offscreen: the frame's thread laid out towns and built models

Cause (found with A2 on `bench/routes/low-along-the-coast.json`): frame 122 took 1584 ms, of
which 1507 ms in "weather and lights". `RoomLights::step` -> `listed_lights` ->
`Land::markers_near` / `sites_near` -> `Land::site` (a whole settlement laid out inside
`OnceLock::get_or_init`) and `Subject::chain` (a building's whole `LodChain` built). The same
for chimney smoke, movers (doors, sails), the player's near buildings and the gate ovals.
`get_or_init` also BLOCKS while a builder thread is laying out the same town.

Fix:
- `game/src/land/making.rs` (new): `Making::{Build, OnlyBuilt}`.
- `game/src/land/found.rs` (new): `Found<T> { items, whole }`.
- `game/src/land/model_book.rs`: `extra_built(name)`; `prop(prop, making)`.
- `game/src/land/subject.rs`: `chain_by(book, making)`; `chain` = `chain_by(.., Build)`.
- `game/src/land/land.rs`: `site_built` (line 129, never builds, never blocks: `OnceLock::get`),
  `sites_near_by` (139), `movers_near_by` (230), `markers_near_by` (284). The old
  `sites_near` / `movers_near` / `markers_near` keep building (for screenshots, tests and the
  builder threads).
- `game/src/land/placed_marker.rs`, `mover.rs`: `of_site(.., making) -> Found<Vec<..>>`.
- Callers switched to `Making::OnlyBuilt`, listing again on a later frame while the answer is
  not whole: `lights/listed_lights.rs` (`listed_lights`, line 140, returns a third value
  `whole`), `lights/room_lights.rs` (`self.listed = whole.then_some(..)`),
  `weather/chimney_smoke.rs`, `land/mover_turns.rs`, `player/near_buildings.rs`,
  `gates/gate_sight.rs` (`site_built`, keeps the rule's height until laid out).
- Checked: the same coast bench afterwards (`--size 1728x1117`, under load 10): CPU worst
  frame 28.9 ms (was 1511 ms), whole worst 60.7 ms (was 1585 ms), no frame logged over
  100 ms. NOT yet checked in a window (owner was at the machine all session).

### A4. Freeze cause 2 FIXED, NOT verified in a window: collision solids built on the frame's thread under a lock

- `game/src/land/land_solids.rs`: `chunk()` (line 237) no longer holds the mutex while it
  builds; the work is `ChunkWork::run` / `work` (lines 132-175). A `LandSolids` made with
  `.built_aside()` (line 202) builds a missing chunk on a thread of its own and answers
  `None` meanwhile; `first_hit` then answers `NOT_KNOWN_YET` (line 54: solid, no way out), so
  the walker waits at the edge for a frame or two instead of walking through a wall;
  `floor_under` answers no floor. A failure is kept in the slot (`Slot::Failed`) and returned
  to the next asker. Screenshots, benches and tests still build where asked (unchanged
  answers, deterministic).
- `game/src/window/run_window.rs`: the window's solids are `LandSolids::of_land(..)
  .built_aside()`.
- Tests updated for the new `Option`: `game/tests/plain/{land_solids,obstacles,player,
  solid_props}.rs` (`.unwrap().unwrap()` where solids are built where asked).
- Checked: builds; test run result in (b).

### A5. Model uploads paced, and models kept 30 s after their last chunk goes

- `render/src/things/things_renderer/keeping.rs` (new, 181 lines): `keep` queues a chunk's
  things; `upload_models(gpu, everything)` uploads at most `MODEL_BYTES_PER_FRAME` (8 MiB, or
  one larger model) a frame and keeps a chunk's things once all its models are up;
  `let_go` drops queued chunks the terrain let go and calls `store.settle`.
- `render/src/things/model_store.rs`: `add` writes straight into buffers mapped at creation
  through `wgpu::WriteOnly` (one copy instead of two), returns bytes. `release` no longer
  frees: a model rests `MODEL_REST` = 30 s (line 173) and `settle` (line 265) frees it.
  TRAP fixed here: `corner_slots.by_ref().zip(&mesh.vertices)` loses one slot per mesh
  (zip pulls from its first side before finding the second empty) and every model turns to
  garbage; the mesh's iterator must come first (`fill`, line 100).
- `render/src/scene/scene.rs` (`prepare`): keep, let_go, then `upload_models`.
- Checked: coast bench: 32 models, 140 MB over the run; most in a frame 16.9 MB, longest
  13.7 ms (one large model alone; see (c) F1). Pictures look right (models whole).

### A6. Builder threads behind the frame's own

- `render/src/worker_priority.rs` (new): `yield_to_the_frame()` sets the calling thread's
  quality of service to utility on macOS (`libc::pthread_set_qos_class_self_np`, one
  `#[expect(unsafe_code)]` with a SAFETY comment); elsewhere does nothing.
- Called at the start of `render/src/terrain/chunk_builder.rs` `work` and
  `render/src/grass/cell_builder.rs` `work`. `libc` added to `native/Cargo.toml` workspace
  dependencies (macOS only, in `render/Cargo.toml`).
- Checked: builds. Not measured on its own.

### A7. Window: the frame's work goes to the GPU before the display is asked for a frame

- `render/src/target/window_surface.rs` `draw_and_present` (line 248): submits every pass but
  the last, then `acquire` (the wait for a drawable), then the output pass into it, then
  present. Returns how long the display took. The GPU works while the CPU waits for the
  drawable. The old `acquire` at the top of the frame is gone from `App::frame`.
- `game/src/window/app/frame.rs`: uses it; the frame's own CPU time excludes the wait; the
  missed-refresh line reports the previous frame's wait (`last_waited`).
- Checked: builds. NOT run in a window (owner at the machine). See (c) W1.

### A8. Render scale with a Catmull-Rom upscale; the window draws at most a 4K panel's pixels

- `render/src/scene/target_shape.rs`: `scaled(scale)`.
- `render/src/scene/scene.rs`: `shape` is now the picture's size, `screen` the target's,
  `render_scale` the share. `resize(screen)` rebuilds the picture-sized targets.
- `render/src/scene/between_frames.rs` (new, moved out of scene.rs losslessly, checked by a
  line multiset compare): `show_text` (lays text out in screen pixels), `kept_after_culling`,
  `add_model`, `set_detail`, and new `set_render_scale` with `LEAST_RENDER_SCALE` = 0.33.
- `render/src/scene/frame_uniform.rs` / `frame.wgsl`: `lens.w` = screen pixels per picture
  pixel; `overlay/overlay.wgsl` divides by `viewport.xy * lens.w`.
- `render/src/post/output.wgsl` `picture_at`: Catmull-Rom through 4x4 texels in 5 lookups;
  at scale 1 it reads every texel exactly (weights collapse to the texel itself).
- `game/src/options/land_options.rs`: `--render-scale S` (0.33-1). `land/new_scene.rs` applies
  it (default 1 for screenshots and benches). `game/src/window/fitted_render_scale.rs`:
  the window's default is `min(1, sqrt(3840*2160 / screen pixels))` = 0.6 on the owner's
  LG 4K driven at 6400x3600 (system_profiler: "Resolution 6400 x 3600, UI Looks like 3200 x
  1800"), 1.0 on the built-in 3456x2234. Re-fitted on resize (`window/window_session.rs`).
- Checked: builds; screenshots at scale 1 unchanged. NOT yet looked at below 1 nor benched.

### A9. Look fault 1 (gate notice) FIXED

- Cause: the notice speaks within `GATE_NOTICED_WITHIN` of the stone; it was 14 m and the
  picture's avatar stood 14 m off (595.5,266.1 against the stone at 595.5,267.5).
- Now 30 m (three tiles), in both `renderer/waystone-gates.js` and
  `native/rules/src/waystone_gates/gate_notice.rs`; `tests/waystone-gates.test.mjs` uses
  the constant; fixtures regenerated (`npm run fixtures`).
- Picture: `build/screenshots/look-fixes/gate-notice-30m-3456.png` (notice shown).

### A10. Look fault 3 (night street, glowing panels) FIXED

- Lamp falloff physical: `FLAME_DECAY`, `DAY_IN_DECAY`, `STREET_LAMP_DECAY` =
  `PHYSICAL_DECAY` = 2 in `native/rules/src/interiors/room_light.rs` and the three
  `THREE.PointLight` in `renderer/interiors/build-plan.js`.
- Lamps have a source size: `render/src/scene/lamp.rs` `radius`; glossy.wgsl `lamps_on`
  falls off as `1 / (d^2 + r^2)` (Karis 2013). Radii in `game/src/lights/listed_lights.rs`:
  flame 0.03 m, street lantern 0.08 m, a doorway's day half its narrower side.
- Panels glowing at night: room boxes reached into the walls and a panel set back between a
  timber frame's posts was inside a room's box and took the room's light. Now
  `room_of_surface(position, outward)` (glossy.wgsl line 122) counts a point within a wall's
  thickness of a side as the room's only if its surface does not face out through that side
  (`ROOM_FACES_OUT` = 0.5 in `scene/gloss.rs`). `LitRoom.wall` carries the thickness
  (`scene/lit_room.rs`, `light_list.rs` `GpuRoom.wall`). Rain wetting uses it too
  (things.wgsl).
- The orange wash over the whole street was indoor lamps whose markers sat in a wall, so they
  were taken for STREET lamps of power 22. `PlacedBuilding::room_holding` now reaches the
  wall's thickness into the walls (`INTO_THE_WALLS` = 1.0, line 48).
- Pictures: `street-night-before.png`, `street-night-after.png` (dark moonlit street, warm
  windows, no glowing panels). There are NO pools of lamp light on that street because it has
  no outdoor lamp; see (c) L1.

### A11. Look fault 7 (bluish space beyond the keep hall) FIXED

- It is the great hall's screens passage (`RoomUse::Corridor`, great_hall.rs), seen through
  the two arches. It has no lamp, but every room was lit all round as fully as the browser's
  fixed room light, so it showed as a pale cold space beside the candle-lit hall.
- Now each room is lit all round by its own lamps and daylight: `LitRoom.all_round`
  (0.04-1), computed each frame in `game/src/lights/room_lights.rs` from the room's lamp
  power over its floor (`FULL_LIGHT_PER_SQUARE_METER` = 0.25, `LEAST_ROOM_LIGHT` = 0.04);
  glossy.wgsl multiplies the room light by `rooms[room].wall.y` (line 243).
- Pictures: `keep-hall-passage-before.png`, `keep-hall-passage-night-after.png` (dark
  passage), `keep-hall-passage-noon-after.png` (daylit from its outer doors).

### A12. Look fault 4 (flames), render side DONE; model side DONE in the helper's worktree, NOT merged

- `render/src/flame/` (new): `flame_renderer.rs` draws one upright card per lamp, reading the
  frame's own lamp list by instance number (no instance buffer); `flame.wgsl` works the flame
  out per pixel: teardrop tongues (several for a wide fire), rising turbulence, sway, white
  heart, yellow, orange, red tips, a soft glow. `flame_constants.rs`: one brightness for every
  flame (`BRIGHTNESS` 4.5: a flame's luminance is the same for candle and fire), clock period.
  Drawn after the sky, before the water (`scene/draw.rs`). The lamp storage binding is now
  visible to vertex shaders (`frame_uniform.rs` `storage_entry`).
- Flame size: `Lamp.flame` [width, height] (m), carried in `GpuLamp.room.zw`; the flame grows
  with the square root of its lamp's share of full strength (flicker, banking) in
  `room_lights.rs`. Today the size comes from `flame_of(power)` in `listed_lights.rs`
  (line 35: fire 0.5 x 0.45 if power >= 8, else candle 0.012 x 0.035). When the helper's
  models land, use the marker's own `flame` field instead (see (b)).
- Cottage hot spot: it is the wall sconce's light, sitting a hand from the wall
  (`cottage-hot-spot-is-the-sconce.png`). The day light of the doorway also moved from 2.2 m
  (a hand under a cottage ceiling) to the opening's middle (`day_at_openings`, line 301).
- Pictures: `inn-hearth-before-flames.png`, `inn-hearth-flames-marker-not-yet-moved.png` (the
  flames float in front of the jamb because the old hearth marker is there; the helper moved
  it).

### A13. Look fault 2 (wet paving) DONE

- `render/src/things/things.wgsl` (lines 66-100 and the rain block): standing water in the
  hollows (`standing_water`, a slow pattern over the map) and the joints (from the grain's
  gray), only on level surfaces (`WET_LEVEL_FROM`), from wetness 0.25 to full at 0.6;
  darker stone, roughness 0.05, normal levelled, and the sky mirrored (`sky_mirrored`, by
  three.js's Schlick share). The shared rule's own darkening (`WET_DARKER`, `WET_SMOOTHER`)
  is unchanged. Figures in `render/src/weather/wet_constants.rs`.
- Note: steady rain soaks to only about 0.7 (`rules::wet_ground`).
- Pictures: `wet-paving-after-rain-eye-before.png`, `wet-paving-after-rain-eye.png` (eye
  level: dark wet flags, puddles mirroring the sky). Command:
  `--view fly --at 540.2,266.5 --height 1.8 --yaw 270 --pitch -14 --hour 11 --weather rain
  --weather-then clear --weather-seconds 8`.

### A14. Checks run at the end

- `cargo fmt --all -- --check`: clean.
- `npm test` 286 pass, 0 fail; `npm run lint` clean (the long import line in
  `tests/waystone-gates.test.mjs` was mine and is fixed); `npm run fixtures:check` clean.
- `cargo test -p world -p rules -p render`: all pass (world 5+177, rules 535, render 58+21+..).
- `cargo clippy --workspace --all-targets -D warnings`: my code is clean; it FAILS on three
  findings in the phase 7 agent's files (`game/src/life/look.rs` lines 84 and 123,
  `manual_is_multiple_of`; `game/src/life/working_life.rs` line 216, `bool::then` in
  `filter_map`). Not mine; left for that agent.
- `cargo test -p game -p models -p sound`: all pass (game 4 + 153 + 2 + 3, models 125, sound
  34). Two game tests were adjusted to the new contracts, not loosened: solids made to wait
  return `Some` (`.unwrap().unwrap()`), and `tests/plain/gates.rs` lays the site out before
  asking for the gate's oval, as the builder threads do in the game.
- `world/tests/house_rules.rs`: `FEWEST_SOURCES` + 11 for my new files.

---

## (b) IN PROGRESS

### B1. The helper's model work sits in a worktree, NOT merged

Path: `/Volumes/Code/GameDev/ultima_3d/.claude/worktrees/agent-ab45ba891aa5b1e71`, branch
`worktree-agent-ab45ba891aa5b1e71`, uncommitted. See its changes with
`git -C <path> status` and `git -C <path> diff`; new files with `git -C <path> status
--short | grep '^??'`. Its pictures are in `<path>/build/screenshots/look-fixes/`.

What it holds (its own report):
- C flames (models): `MarkerKind::Light { color, power, flame: [w, h] }`; every solid flame
  cone removed; `furniture/flame.rs` moved to `furniture/home/fire_bed.rs`: split logs,
  charred ends, glowing undersides, about 70 embers on ash; every light marker at the foot of
  its flame (hearth on the embers inside the firebox, tested); chandelier 8 lights, altar 2
  new candle lights; one sconce in two is hung unlit by design (`arrange.rs`).
- D doors: doorway sides painted to match the wall (barn, stable showed a pale stone sliver);
  open leaves no longer cut into thick-wall doorways (`DOOR_HINGE_BEHIND`, `door_swing` in
  `door_mesh.rs`), with a new test.
- E inside size: no mismatch (table in (d)); new test `models/tests/library/inside_size.rs`.
- A hedges: `HedgeGrowth`, field hedgerows of 12 stretches with billows, gaps, hawthorns, a
  tree; `game/src/land/chunk_fixtures.rs` builds them with `YardItem::field_hedge(..)`.
  HALF DONE: two tests fail, `level_colour::yard_things` (horizon stand-in 10-15 % too
  bright) and `level_outline::yard_things` (horizon covers 10-15 % more than its far level;
  gap and hawthorn far levels 11 % more than middle). Figures to tune: `THICK`, `FOOT`,
  `SHOULDER` in `models/src/yard/hedgerow_ridge.rs`, `SUMMED_FULL` in
  `models/src/yard/hedgerow_layout.rs`.
- B trees: per-individual leaf tint (+-12 % brightness, +-10 % warmth,
  `prop/tree/leaf_tint.rs`, `broadleaf/variety.rs`); conifers vary in fullness, skirt, width
  and a lean up to 1 degree (`stance.rs`). Broadleaf lean/width dropped (broke level tests).
- `world/tests/house_rules.rs` there: `+ 10`.

Next steps, in order:
1. In the worktree: tune the hedgerow figures until `nice -n 15 cargo test -p models -j 4`
   passes (never loosen the tests). Then clippy and the workspace tests there.
2. Bring the diff over: `git -C <worktree> diff > /tmp/models.patch`, copy the new files, and
   `git apply --3way` in the main checkout. Conflicts to expect: `world/tests/house_rules.rs`
   (both added a `+ N` term: keep both), `game/src/lights/listed_lights.rs` (both changed it:
   keep the main checkout's version and make the two `MarkerKind::Light { color, power }`
   patterns `{ color, power, flame }`), `models/src/lib.rs` (the life agent edits it too).
3. In `game/src/lights/listed_lights.rs`, replace `flame_of(power)` (line 35, and its use in
   `listed_lights`) by the marker's own `flame`, and set the lamp's `radius` from it
   (`max(w, h) / 2`, at least `FLAME_SOURCE_RADIUS`). Remove `FIRE_FROM_POWER`, `FIRE_FLAME`,
   `SMALL_FLAME`. Street lamps (marker flame 0) keep `LANTERN_FLAME`.
4. Look: `--view first --inside inn --at 540,266 --hour 21 --yaw 325 --pitch -12` (hearth),
   `--yaw 270` (wall lamp), `--inside cottage --at 540,266 --hour 12 --view first --yaw 30
   --pitch 5` (the sconce's patch). Tune `flame.wgsl` if the fire looks like separate
   teardrops: wider tongues at the base (`BELLY`, `TONGUES_PER_SLENDERNESS`), more orange.

---

## (c) NOT STARTED (or started and not finished), split into one-worker pieces

### P1. Pass-cost table (Part 1, first step) — measure only

- Goal: what each part of a frame costs, per route, before any speed change.
- Build: `cd native && nice -n 15 cargo build --release -p game -j 4`, then copy
  `target/release/game` aside so later builds do not change the binary under test.
- Run (normal priority, load under 8), for each route
  `through-a-forest.json`, `over-a-meadow-and-farmland.json`, `through-a-town-on-foot.json`
  (and again with `--hour 22`), `low-along-the-coast.json`:
  `./game --bench bench/routes/ROUTE --size 3456x2234 --pass-costs`
- Read the "gpu PART mean" lines. With `--pass-costs` each is the part's own cost; the parts
  add up to more than an ordinary frame (no overlap, plus a wait between parts).
- Also run each route with `--no-grass` and with `--bare` (ordinary mode) for the grass and
  things shares.
- A helper script with a lock and a load wait is
  `/private/tmp/claude-501/-Volumes-Code-GameDev-ultima-3d/1b4119b1-37ef-42d6-825c-922c09ce553a/scratchpad/bench.sh`
  (`bench.sh BIN LABEL ROUTE SIZE [args]`); it writes `scratchpad/bench/LABEL.txt`. If a run
  was killed, the lock directory `scratchpad/bench.lock` may be left; `rmdir` it.

### P2. Bench table before/after at both sizes

- Base binary of commit 277ab90 for comparison: `scratchpad/game-base`. If it is gone, build
  277ab90 in a separate worktree.
- Interleave base and new runs of the same route back to back; this machine's load swings,
  and back-to-back pairs are the only fair comparison (the coast at 3456 read 7.4 ms in the
  last round and 12.9 ms in this round's baseline under load).
- Routes as in P1, sizes 3456x2234 and 5120x2880; also 5120x2880 with `--render-scale 0.75`.
- Report: gpu frame mean and p99, whole frame mean, "60 fps ... N of M whole frames over".

### W1. Window frame pacing (the owner's report: 33 ms frames, 29 ms waiting for the display)

- Already changed: A7 (late acquire) and A8 (the window draws at 0.6 of 6400x3600).
- Check, when the owner is away and the screen awake: from `native/`,
  `./target/release/game --bench bench/routes/through-a-town-on-foot.json --in-window` and
  `.../through-a-forest.json --in-window`, at normal priority. Read the per-second lines
  ("missed a refresh") and the stderr lines "frame N took ... ms" (frames of 100 ms or more).
  "the display gave nothing to draw into" or 0 frames means the screen is asleep: say so.
- If misses remain: try `MAXIMUM_FRAME_LATENCY` 1 vs 2 (`render/src/target/window_surface.rs`
  line 16; wgpu makes `maximumDrawableCount = latency + 1`); look at `gpu frame` against the
  refresh; lower `--render-scale` to see whether the GPU is the limit.

### W2. Freeze verification in a window (coordinator's done-when)

- Routes: `through-a-town-on-foot.json`, `over-the-seam-on-foot.json`, and a new route that
  walks into a town, turns 180 degrees and walks back (write it like
  `bench/routes/through-a-town-on-foot.json`; waypoints in tiles; the town walk starts at
  541.98,266.53).
- Count frames over 50, 100 and 250 ms (stderr lines and the per-second worst). Done when no
  frame is over 100 ms on those routes and a 10-minute run has none over 250 ms.

### F1. One large model upload still costs ~14 ms on the frame's thread

- `render/src/things/model_store.rs` `add` converts every vertex (`ThingVertex::of`) on the
  frame's thread: 16.9 MB took 13.7 ms.
- Approach: convert on the builder threads. In `game/src/land/model_book.rs`, keep beside
  each `Arc<LodChain>` an `Arc<render::PackedModel>` (new render type: the corner bytes, index
  bytes, `LevelMesh` ranges, radius, middle height, bounds, made by moving `lay_out` and
  `fill` into it), built once when the chain is built; carry it in `ChunkThings.models`; the
  store then only copies bytes (`copy_from_slice` into the mapped range). Or split one
  model's upload over two frames (vertices, then indices).
- Check: coast bench "longest" upload under 4 ms.

### F2. Audio device reopened on the frame's thread

- `game/src/sound/game_sound.rs` lines ~127-142 (`tend`) call `open` (CoreAudio) on the
  frame's thread every 2 s while the device is lost; can block a second.
- Approach: open on a thread and hand the `Speaker` back over a channel; keep the frame silent
  meanwhile.

### F3. Gate arrival asks up to 96 collision questions a frame

- `native/rules/src/gate_crossing/arrival_spot.rs` lines 57-79 run every frame near an open
  gate. With A4 a missing chunk answers "solid", so a gate whose far side is not built takes
  nobody until it is: correct but may look like a dead gate for a moment. Cache the spot per
  (stone, heading) in `GateTravel` if it shows in the frame log.

### F4. Resize rebuilds about 0.4 GB of targets

- `render/src/scene/scene.rs` `resize`; on a drag-resize macOS sends many events. Coalesce in
  `game/src/window/app/events.rs` (act on the last size before the next redraw).

### S1. Shadow maps: draw the far two every other frame

- Only if P1 shows shadows are a large share. `render/src/scene/draw.rs` loops the four maps;
  `render/src/shadow/shadow_maps.rs` `write` sends `to_map` per map. Matrices are relative
  to the camera's place, so a map not redrawn this frame must be read with its old matrix
  times a translation by (place now - place then) (keep, per map, the place it was drawn at).
  Even frames draw 0,1,2; odd frames 0,1,3.
- Check: P1 shadow parts drop; no swimming shadows in a flight screenshot pair.

### S2. Things' triangles (forest: 14.6 M in the picture after culling, 10.7 M in the shadows)

- Measured at 0.6 ms per million at 3456 with 4x MSAA. Lever: `ThingLevels` distances
  (`render/src/things/thing_levels.rs`), far stand-ins for trees (impostors), fewer
  triangles at level 2-3 of the tree models (`models/src/prop/tree/`).
- With render scale (A8) the levels are chosen by the picture's own height, so they coarsen
  with it.

### S3. Temporal anti-aliasing (phase 9)

- With render scale below 1, TAA would replace 4x MSAA and give back quality. Needs motion
  vectors (camera reprojection from depth for still things; wind-moved leaves and the figure
  need their own), jitter, a history buffer, neighbourhood clamping. Large: several pieces.

### L1. Pools of light on night streets (look fault 3, second half)

- That street has no outdoor lamp, so at night it is moonlight only. Add the light that
  leaves a lit window: in `game/src/lights/listed_lights.rs`, for each window opening of an
  outside wall (`plan.openings`, `plan.opening_frame`), an outdoor lamp half a meter out,
  level with the window's middle, radius half its narrower side, new `LampKind::Window {
  room }` (remap `room` with `place_of` like the others). In `room_lights.rs` give it power
  `WINDOW_LIGHT_PER_SQUARE_METER (about 3) * area * all_round[room] * night`, after the rooms'
  `all_round` is worked out. Mind `MOST_LAMPS` = 64 (nearest first).
- Check: `--view third --at 540.5,266.5 --yaw 270 --hour 22 --zoom 2.5`: warm patches under
  windows, street otherwise dark.

### L2. Exposure at night

- After L1, judge the moonlit plaza: if too bright, it is `rules::lighting` (shared with the
  JS, with fixtures) or the tone exposure (`rules::post`), so change both sides and the
  fixtures.

### L3. Smoke over fires

- Not done: a little smoke above hearth and brazier flames. `render/src/flame/` could add a
  second, laid-over card per fire (like `weather/smoke.wgsl`, `LAID_OVER` blend).

### R1. Render scale below 1: look and tune

- `--render-scale 0.75` and `0.6` screenshots against 1.0 at the same place; check text (HUD)
  stays sharp (it is drawn at the screen's size) and edges hold (Catmull-Rom). If too soft,
  add a light sharpening in `output.wgsl` after `picture_at`.

---

## (d) Measurements so far

### Baseline benches, commit 277ab90 binary, this session (load 4.6-8, owner's work running)

Command: `./game --bench bench/routes/ROUTE --size WxH [--hour 22]`

| route | size | gpu frame mean / p99 ms | whole mean ms | frames over 16.7 ms |
|---|---|---|---|---|
| forest | 3456x2234 | 22.4 / 37.2 | 26.4 | 1475 of 1543 |
| forest | 5120x2880 | 37.6 / 87.0 | 43.3 | 1543 of 1543 |
| meadow (and farmland) | 3456x2234 | 20.8 / 33.6 | 24.3 | 678 of 702 |
| meadow (and farmland) | 5120x2880 | 47.7 / 99.6 | 59.4 | 702 of 702 |
| meadow from above | 3456x2234 | 25.6 / 45.1 | 29.3 | 690 of 702 |
| town by day | 3456x2234 | 16.6 / 28.9 | 21.1 | 3862 of 4509 |
| town by day | 5120x2880 | 25.0 / 52.4 | 29.3 | 4506 of 4509 |
| town at 22:00 | 3456x2234 | 23.5 / 42.1 | 28.4 | 4244 of 4509 |
| town at 22:00 | 5120x2880 | 37.6 / 79.5 | 42.6 | 4509 of 4509 |
| coast | 3456x2234 | 12.9 / 27.9 | 17.1 | 738 of 1717 |
| coast | 5120x2880 | 11.5 / 29.7 | 15.4 | 236 of 1717 |

The noise is large (coast at 5120 faster than at 3456). Forest at 3456: 25.9 M triangles
chosen before culling, 14.6 M after; 10.7 M in the shadow maps; 1938 draw calls; 394 models
held, 1.75 GB.

### Pass costs

Not measured: see P1. Ordinary-bench part figures overlap and are not costs.

### Freeze log

| run | before (277ab90) | after |
|---|---|---|
| coast, offscreen, worst CPU frame | 1511 ms (frame 122: weather and lights 1507 ms) | 28.9 ms (1728x1117, under load 10) |
| coast, models uploaded | all of a chunk's in one frame | 32 models, 140 MB; most 16.9 MB in a frame, 13.7 ms |
| town walk, offscreen | CPU worst 18-29 ms | no frame logged over 100 ms |
| window runs | not possible this session (owner at the machine) | |

### Inside sizes (the helper's measurement, seed 1)

| Building | Outline, wall | Storeys (m) | Eaves / ridge (m) | Inside |
|---|---|---|---|---|
| Inn | 14 x 9, 0.45 | 3.0, 2.7, garret 1.5 | 7.35 / 11.66 | 13.10 x 8.10; tap room 8.72 x 8.10, 2.80 high |
| Cottage | 9.25 x 5.60, 0.45 | 2.5, garret 0.9 | 3.55 / 7.55 | 8.35 x 4.70; 2.30 high |
| Keep tower | 12 x 12, 1.8 | 4.0, 3.6, 3.6 | 11.35, flat | 8.40 x 8.40; 3.80, 3.40, 3.60 high |
| Great hall | 26 x 14, 0.9 | 7.5 | 7.65 / 14.21 | 24.20 x 12.20, open to the roof |
| Chapel | 12 x 12, 0.7 | 6.0 | 6.15 / 11.81 | 10.60 x 10.60, open to the roof |

---

## (e) Gotchas and dead ends

- On Apple GPUs a pass's timestamps include waiting for the pass before it; only
  `--pass-costs` gives costs.
- `wgpu::BufferViewMut` (wgpu 30) has no `DerefMut`; write through `.slice(..)` (a
  `WriteOnly`) with `into_chunks::<N>()` and `write`.
- `iter_a.by_ref().zip(iter_b)` drops one item of `iter_a` when `iter_b` ends first.
- `OnceLock::get_or_init` blocks every other asker while one thread builds; use `get()` on
  the frame's thread.
- The lamp storage buffer (binding 8 of the frame group) must be visible to VERTEX for the
  flames; it is now.
- Room boxes now reach the whole wall thickness; correctness of "inside or outside" now
  rests on `room_of_surface`'s facing test. Code that asks about a point in the air (the eye
  inside a room for window panes) still uses `room_holding`.
- The town's paving is a thing (`models/src/yard/paving.rs`, `Surface::Stone`), not ground;
  its wet look is in things.wgsl. The ground's wet look is in the terrain shader and was not
  changed.
- `--no-weather` also leaves the ground dry; for a wet picture use the rain then clear flags
  above.
- Screenshots in a town take 40-60 s while the machine is loaded (first view builds about
  30 chunks of models).
- The old `WindowSurface::present` and `WindowSurface::warm_up` are now unused by the game
  (kept public; remove if nothing needs them).
- The phase 7 agent added `Lamp`s for campfires (`game/src/life/road_life.rs`); I filled the
  new `radius: 0.0, flame: [0.0; 2]` there so it compiles (its own flames are drawn by life).
