# Native renderer plan (Rust + wgpu)

Decided 2026-11-25. The browser renderer in `renderer/` stays as the working reference
until the native one matches it; nothing there is deleted. The long-term destination is
Unreal Engine with Blender-made assets, so every choice below keeps the world data and
the rules independent of any one renderer.

## Goals

1. A native fullscreen program that draws Meridian through Metal on macOS, Vulkan on
   Linux and DirectX 12 on Windows, from one codebase.
2. 120 fps at the display's native resolution (3456×2234 on the M3 Max this is built
   on), with frame time shown and logged.
3. Raw mouse input and exclusive or borderless fullscreen, with no browser in between.
4. Then go past what the browser version does: longer views, terrain detail levels,
   more of everything.

## What carries over unchanged

- `tools/worldgen`, `tools/precompute` and `build/worlds/meridian/*` (manifest, heights,
  materials, walk, props). The native program reads the same world file.
- `metadata/` schemas, tile table and catalog.
- The design in README "What the world does on its own", and the lessons in the Fina
  notes (draw order, entrance zones, check by looking).

## What gets ported, with proof

The plain rule modules: `shared/wrap.mjs`, `shared/noise`, `shared/rng.mjs`,
`shared/world-sampler.mjs`, and from `renderer/`: `hedge-rule`, `harbour-site`,
`mill-site`, `sea-ice`, `tide-height`, `whereabouts`, `bystanders`, `interiors/hours`,
`interiors/small-talk`, `interiors/climate`.

Proof of a faithful port: a Node script (`tools/fixtures/`) runs each JS rule over a
fixed set of inputs and writes the answers as JSON; the Rust tests read the same JSON
and must give the same answers. The JS tests stay as they are.

## What gets rewritten

Everything that draws or animates: terrain, water, sky, weather, grass, props, models,
characters, interiors, camera, collision, HUD, sound.

## Layout

A Cargo workspace in `native/`, one primary type per file, small files:

| Crate | Holds | GPU? |
|---|---|---|
| `native/world` | Manifest and binary loaders, wrap math, sampler, noise, rng | no |
| `native/rules` | Ports of the rule modules, tested against JS fixtures | no |
| `native/render` | wgpu device, passes, materials (WGSL), meshes, instancing | yes |
| `native/game` | The program: window, input, frame loop, simulation, HUD | yes |

Tooling: `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`. Add `npm run native`
and `npm run native:test` so one place lists every command.

## How each step is checked

The overnight work held up because every round was linted, tested and looked at. The
native program needs the same three from the first day:

- **Look:** `game --screenshot out.png --at x,y --hour h --weather w` renders one frame
  offscreen and writes a PNG, which I read. No step counts as done unseen.
- **Measure:** `game --bench route.json` flies a fixed route and prints CPU and GPU
  frame times (GPU timestamp queries), worst frame and percentiles.
- **Compare:** the same place, hour and weather in the browser version, side by side.

## Phases

Each phase ends with fmt, clippy and tests clean, a screenshot looked at, a bench run,
a Fina milestone, and a line in the README.

### 0. Foundations
- Update Rust (`rustup update`; 1.86 is installed and may be older than current wgpu
  needs). Look up the current wgpu and winit versions and their docs before writing any
  code against them, instead of relying on memory.
- Workspace, the four crates, CI-style scripts.
- `world`: load manifest, heights, materials, walk, props; checksums verified; wrap
  math and sampler ported with fixture tests.
- Fixture generator in `tools/fixtures/`.
- Done when: `cargo test` proves the Rust sampler agrees with the JS one over the
  whole map.

### 1. Window and ground
- winit window, borderless fullscreen, wgpu surface, resize, vsync on and off.
- Chunked terrain mesh streamed round the camera with wrapping, ground colour from the
  materials grid, simple sun light.
- Free-fly camera with raw mouse; frame time on screen.
- `--screenshot` and `--bench`.
- Done when: boost flight across the whole map holds 120 fps at native resolution, and
  a screenshot matches the browser's terrain shape at three places.

### 2. Avatar and movement
- Jointed figure (port `renderer/character/`), walk, run, fly, swim, dive.
- Collision and slopes from the walk grid and heights; third and first person; orbit
  and zoom.
- Done when: the same walk in both versions ends at the same tile.

### 3. Light and sky
- HDR target, tone mapping, sun and moon through a 24-minute day, stars, fog.
- Cascaded shadow maps; ambient occlusion; bloom.
- Done when: noon, dusk and midnight screenshots read correctly side by side.

### 4. Water and cold
- Sea and river surface, shore foam, tide, depth colour, underwater view.
- Sea ice and snow by latitude and altitude (ported rules).

### 5. Things on the land
- Instanced props from `props.bin`: trees, shrubs, boulders, with far stand-ins.
- Grass, flowers and crops as GPU instances with wind.
- Landmarks: towns, villages, keeps, mills, lighthouses, piers, hedges, fields.

### 6. Weather
- Cloud layer and shadows, rain, snow, lightning, wind direction shared by all of it,
  wet ground, rainbow, aurora, shooting stars.

### 7. Life
- Townsfolk, residents with hours and sleep, travellers and camps, farmhands, talk by
  trade (E), herds, rabbits, birds, bats, gulls, fish, ships.
- Interiors and dungeons.

### 8. Sound
- Generated soundscape through `cpal`: wind, rain, surf, thunder, steps, birds and
  dawn chorus, crickets, frogs, fire. Levels checked by meter and then by ear.

### 9. Past the browser version
- Terrain detail levels by distance, so the view can reach several times further.
- GPU-driven culling and indirect draws for props and grass.
- Chunk building on worker threads; no frame over budget while streaming.
- Temporal anti-aliasing and render-scale with upscaling.
- Rivers that climb above sea level (needs a per-place water level in the world file;
  the plan is below).
- glTF loading, so Blender-made models can replace the generated ones.

#### Rivers that climb above sea level

Today every river is a channel cut to the sea's level: its water is the sea's surface
carried inland, and the hills are let down to it, so a river in the hills runs in a slot
at sea level with the valley sides rising from its banks. To let a river climb, every
river and lake tile needs a water height of its own.

**What the world file carries.** A water grid beside `heights.f32`: one `f32` per tile,
not per vertex, since water lies level across a tile and steps between tiles. It is
listed in the manifest's files with its size and hash like the others (`water.f32`,
4 MiB at 1024 tiles a side) and holds the height of the water's surface, in tiles, on
every river and lake tile, and a marker for "no inland water" everywhere else; the sea
keeps `seaLevel`. A per-place water level in the tile table would not do: the level
belongs to the course of a river, which only the survey knows.

**How rivers step down.** The survey already knows each river's course: every tile
drains to the next (`tools/worldgen/drainage.mjs`). A tile's water is the ground there
less the channel's depth (`channels.mjs`), and it never rises downstream: walked up from
the mouth, each tile's water is at least the one below it. Where the ground falls faster
than the river can follow, the level drops at one tile edge, a fall; a drop of a few
meters spread over several tiles is rapids. A lake takes one level, its outlet's lip.

**What reads it.** The water surface draws a river at its own height instead of at
`seaLevel`; the swimmer floats and dives against it; foam and spray gather at falls and
rapids by the size of the drop; the soundscape adds a fall's roar and a rapid's rush by
the same measure; collision lets the avatar swim up to the water's height; the channel
cut digs the bed below the river's own water, not below the sea; and the wet banks of
the ground colour follow it. Each of these has a JS and Rust twin, so the fixtures gain
cases for the water sampler at a fall's edge and a lake's lip, and the scripted walks
gain one up a river bank.

**What the survey does differently.** The relief is no longer let down to the rivers to
sea level. A river in the hills runs in a valley whose floor rises with it, the hills'
relief measured from the valley floor, so today's gorges become valleys and springs can
rise high in the hills, not only at their feet. The test that a river never climbs
(`tests/worldgen-land.test.mjs`) becomes a test on the water grid: downstream, the water
never rises.

### 10. Toward Unreal
- An exporter from the world file to what Unreal imports: a 16-bit heightmap, a layer
  weight map per ground material, and prop and landmark placements as CSV or JSON.
- Keep the rule fixtures: they are the specification for a third implementation.

## Order of value

Phases 0 to 3 give a native program worth looking at. Phase 9's detail levels and
threaded streaming can be pulled forward right after phase 5 if the view distance is
what impresses most. Phases 7 and 8 are the bulk of the porting work.

## Open questions for the owner

- Make a first commit of the browser version before native work begins? Recommended,
  so there is a baseline to compare against. Nothing is committed yet.
- Keep the wrapping world in the native version? Assumed yes.
- The browser frame rate in Dia read exactly 41.7 ms in two very different scenes
  while Chrome ran the same scene at 8.3 ms. Likely a cap in that browser or a power
  setting; unconfirmed, and not a reason for or against this plan.
