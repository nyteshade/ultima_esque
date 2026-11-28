# Handover: Phase 7, "Life", in the native game

Written 2026-11-27 when Opus work stopped. Nothing here is committed. Read
`docs/native-renderer-plan.md` ("### 7. Life") and `docs/rust-guidelines.md` first: every
rule there applies (files under 400 lines, one type per file, every number a documented
`const`, no `unwrap`/`expect`/`panic` outside tests, `#[expect(lint, reason)]` not
`#[allow]`).

Run cargo and test binaries at `nice -n 15`, `-j 4`, one cargo command at a time.
Run benches (not niced) only when `uptime` shows a 1-minute load under 8.

## 0. How it fits together (read this first)

Three layers, one per crate:

1. **Rules** (`native/rules`): what each creature does. Almost all were already ported
   from the browser with JS fixtures before Phase 7 (see the map below). They are
   plain state machines: `step`/`update` with the frame's length.
2. **Meshes** (`native/models/src/life/`): what each creature looks like. GPU-free.
   Each `LifeKind` (person, 8 four-footed `Species`, rabbit, bird, gull, bat, fish, hen,
   rat, butterfly, firefly, flame) is a `LifeModel`: a list of `Bone`s and 7 rungs of
   detail (`LifeRung`, from 0, 15, 30, 60, 120, 240, 480 m, the same steps as a
   `LodLadder`). Plus two rigid models drawn as ordinary things: `Cog` (a ship) and
   `Camp` (logs, stones, tent, bedroll).
3. **Drawing** (`native/render/src/life/`): `LifeRenderer` draws every `Living` of a
   frame by instance, one draw per (kind, rung), with each one's bone matrices, dyes and
   pieces in two storage buffers.
4. **Wiring** (`native/game/src/life/`): `LifeRun` owns every rule's state, is stepped
   once a frame from a `LifeMoment`, and hands the scene `living()`, `loose()` (ships,
   camps) and `lamps()` (campfires merged with room lights).

The avatar itself is still drawn by `render/src/figure/FigureRenderer` (its own uniform
of 10 joints), but its mesh is now the new person mesh (`FigureMesh::traveller()` in
`render/src/figure/figure_mesh.rs`), dyed in the traveller's colours. `FigureRenderer`
also owns the `LifeRenderer` (field `life`) so that `scene/scene.rs` and `scene/draw.rs`
(owned by the other agent) needed only a one-line change: `figure.prepare(gpu, frame,
self.shape, span)` and `figure.draw_count()`.

### The figure drawing, in detail

- **Vertex** (`render/src/life/life_gpu_vertex.rs`, 48 bytes): position and normal in the
  model's own space at rest (a corner's place is given from its bone's pivot and moved
  there by adding the bone's `rest_offsets`), linear colour, roughness, a `tags` u32
  packing four bytes (bone, dye, piece, glow) and a `blend` u32 packing two (the second
  bone and its share of the corner's place, 0-255; `TAG_BITS` = 8, `WEIGHT_ONE` = 255; the
  WGSL reads the same constants via `shader_module`). A corner with a share of 0 follows
  one bone, as every corner built today does; the shaders mix the two bones' places by the
  share, so a corner near a joint bends smoothly. The matrices sent are
  `rest_matrices` = the posed bone matrix times the bone's rest offset taken back out.
- **Dye**: 0 = the vertex's own colour; 1..6 = multiply by the drawn thing's dye slot
  (`models::Dye::SLOTS`: skin/coat, hair/belly, tunic, hose, cloak, accent). Dyed parts
  are painted near-white (0.94) with underside shade, so one mesh serves every colour.
- **Piece** (`models::LifePiece`): 0 = always; n = shown only when bit n-1 of the
  instance's `pieces` mask is set (`LifePiece::mask`). Hidden vertices are moved to one
  point in the vertex shader (`NOWHERE`), so their triangles cover nothing. One person
  mesh holds skirt, hood, straw hat, cap, cloak, kit (satchel + belt lantern), hoe,
  long hair, apron, hand lantern, beard, rod, helm, spear; a beast mesh holds the pack.
- **Glow**: vertices with `Surface::Glow` add `colour × dye × accent.a` as emission
  (lantern glass, fireflies). The accent dye's alpha is the glow strength.
- **Bones**: `models::Bone { parent, pivot }`, each after its parent. A person's bones
  ARE `rules::character::JOINTS` (same order and pivots), so the ported `animate` pose
  drives it: `LivingPose::Figure(FigurePose)` goes through `figure::joint_transforms`.
  Everything else uses `LivingPose::Bones(Vec<BoneTurn>)`: per bone angles (applied as
  three.js `XYZ`: Rz first, then Ry, then Rx), a shift of the pivot and a stretch
  (`render/src/life/bone_matrices.rs`). Missing bones rest.
- **Root**: `Living { at, turn: [heading, pitch, roll], size }`, applied as three.js
  `YXZ`. `size` stretches the whole thing (a person's girth × height, an animal's
  size against its species). Places need not be wrapped: the renderer wraps to the copy
  nearest the camera.
- **Mesh authoring**: builders write every part in the thing's own space as it stands at
  rest (`LifeMesh::add(shape, paint, shading, Hung::on(bone).dyed(..).of(piece))`);
  `LifeModel::build` then subtracts each bone's rest pivot (`LifeMesh::hung_from`).
- **Detail**: `LifeRenderer::prepare` (`render/src/life/life_renderer.rs`) picks the
  farthest rung whose `from_metres ≤ distance × (modelled pixels / these pixels) /
  detail` (the modelled picture is `models::SCREEN_PIXELS_TALL` and
  `FIELD_OF_VIEW_DEGREES`), drops things under 2 px tall (`SMALLEST_PIXELS`), things the
  haze has hidden (`LEAST_CLARITY`) and things outside the frustum, and only things
  within 140 m (`SHADOW_REACH`) cast shadows. The detail setting follows
  `Scene::set_detail`.
- **Triangles per rung** (printed by `cargo test -p models --test library life --
  --nocapture`): person 13638 / 11022 / 4130 / 3286 / 1888 / 1536 / 1348; cattle 6784 /
  6270 / 2170 / 1858 / 968 / 866 / 768 (other beasts within 10%); rabbit 2456 → 196;
  bird 1068 → 130; gull 1496 → 142; bat 384 → 80; fish 552 → 176; hen 2132 → 234; rat
  924 → 80; butterfly 148 → 136; firefly 160 → 40; flame 400 → 100. Cog 1214 / 602 /
  476 / 436 and camp 3120 / 832 / 252 / 248 (four levels).

### Gotchas met

- **Lathe profiles go "up the outer side"** (`models/src/shape/lathe.rs`): a profile
  listed top-down is inside out. Shells (hair, hood) are listed from the crown down the
  inner face, then up the outer face. Check every new profile.
- **A bend that swaps axes mirrors the shape** and leaves it facing in: wrap it in
  `sculpt::outward` (checks the signed volume). `sculpt::wing` already does.
- `models` already had a `Piece` (furniture), hence `LifePiece`.
- Rule structs that borrow the world (`HerdRange<'w>`, `RoadWalkers<'w, _>`,
  `ShipCourses<'w>`) make `LifeRun<'w>` borrow a `&World` and a `&WorldSampler` made
  outside it. In the window this is why `App` now has a lifetime (`App<'world>`, made
  in `window/run_window.rs` from a held `Arc<World>` named `lived`).
- The other agent changed `render::Lamp` (added `radius` and `flame`) and `LitRoom`
  (added `all_round`) while this was built; campfires use the lamp's own flame drawing
  (`render/src/flame/`) instead of `LifeKind::Flame` (which is still built, unused).
- The day is 24 minutes: 18.5 is dusk with camps lit, 19.6 is full night.
- Fly camera: `--yaw 180` looks toward +y (south on the map), `--yaw 0` toward -y.
- `rustfmt` on a `lib.rs` formats the whole crate. Use `cargo fmt --all`.

## (a) Feature map: browser life → native

| Browser feature (JS) | Rule (Rust) | Mesh | Drawn and wired | Tested |
|---|---|---|---|---|
| Herds (`wildlife/herds.js`, `herd-range.js`, `herd-animal.js`, `grazer.js`, `grazer-gait.js`) | `rules/src/wildlife/herds/`, `grazer.rs` (before P7) | `models/src/life/quadruped/` (7 species) | `game/src/life/wild_life.rs` `WildLife::step` | rules fixtures; mesh tests; screenshot `try-cattle.png` |
| Rabbits (`wildlife/rabbits.js`, `rabbit-warren.js`) | `rules/src/wildlife/rabbits/` | `small/rabbit.rs` | `wild_life.rs` | fixtures; seen in reports, no close picture |
| Bats at dusk (`wildlife/bats.js`, `bat-colony.js`) | `rules/src/wildlife/bats.rs` | `small/bat.rs` | `wild_life.rs` `sky()` | fixtures; 6 bats reported at 19.6, not seen close |
| Birds and gull flock (`wildlife/birds.js`, `bird-flock.js`, called from `atmosphere.js` 192-198) | `rules/src/wildlife/birds.rs` | `small/bird.rs` (dyed inland→gull) | `wild_life.rs` `sky()` | fixtures; reported, not seen close |
| Fish under the sea (`wildlife/fish.js`, `fish-school.js`) | `rules/src/wildlife/fish.rs` | `small/fish.rs` | `wild_life.rs` `small()` | fixtures; not seen |
| Insects (`wildlife/insects.js`, `insect-swarm.js`) | `rules/src/wildlife/insects.rs` | `small/insect.rs` (butterfly, firefly) | `wild_life.rs` `small()` | fixtures; fireflies seen as dots at night |
| Travellers, mules, camps (`people/travellers.js`, `road-walkers.js`, `pack-mule.js`, `campfire.js`, `campfire-burn.js`) | `rules/src/people/travellers/`, `campfire.rs` | person; `Species::Mule` + `LifePiece::Pack`; `Camp` | `game/src/life/road_life.rs`; camp as `LooseThing` in `life_run.rs`; fire light + flame as `Lamp` | fixtures; 3 campfires reported at 18.5; NO picture yet |
| Ships (`people/ships.js`, `ship-courses.js`) | `rules/src/people/ships/` | `models/src/life/cog.rs` | `game/src/life/sea_life.rs` (as `LooseThing`) | fixtures; mesh test; NO picture yet; wakes not drawn |
| Farmhands (`chunk-farmhands.js`, `farmhand-work.js`) | `rules/src/farmhand_work.rs`, `bystanders/farmhands_of.rs` | person + `Hoe` | `game/src/life/working_life.rs` | fixtures; picture `try-field.png` |
| Miller, lighthouse keeper, angler, gulls on posts (`chunk-fixtures.js` 125, `chunk-harbour.js` 40-150) | `bystanders/*_of.rs`, `harbour_fittings/` | person; `small/gull.rs` | `working_life.rs` | fixtures; miller seen in `try-farm.png`; harbour NOT seen |
| Talk by trade, E (`keys.js` 60-98, `places.js` 57, `place-rule.js` 77-92, `interiors/small-talk.js`) | `rules/src/keys/`, `place_rule/person_at.rs`, `interiors/small_talk.rs` | — | `game/src/life/talk.rs`; E in `window/app/events.rs` (sets `App::speak`); words to HUD in `window/app/frame.rs` | rules fixtures; NOT tried in the window |
| Townsfolk (`interiors/townsfolk.js`, `townsfolk-walks.js`) | `rules/src/interiors/townsfolk_walks/` | person | `game/src/life/town_life.rs` (per settlement, in its own frame) | fixtures; pictures `try-market.png`, `try-trader.png` |
| Residents by the hour, sleep (`interiors/residents.js`, `resident-days.js`, `hours.js`) | `rules/src/interiors/resident_days/` + new `ResidentDays::of_people` | person | `game/src/life/households.rs` (from each building's `Bed` and `Post` markers) | fixture test added (`people_made_from_their_plans_alone_keep_the_same_day`); traders seen at stalls; NO inn picture yet |
| Yard animals: hens, sheep (`interiors/yard-animals.js`, `yard-flock.js`) | `rules/src/interiors/yard_flock/` | `small/hen.rs`, `Species::Sheep` | `town_life.rs` `yard_animals` (villages) | fixtures; sheep seen in `try-farm.png` |
| Smoke from chimneys (`interiors/smoke.js`) | `smoke_puffs.rs` | — | done before P7 (`game/src/weather/chimney_smoke.rs`) | — |
| Smoke inside rooms from hearths | — | — | NOT done (see d4) | — |
| Vermin in dungeons (`interiors/dungeon/vermin.js`, `vermin-run.js`) | `rules/src/interiors/dungeon/vermin_run.rs` | `small/rat.rs`, `small/bat.rs` | `game/src/life/dungeon_life.rs`; only in a screenshot with `--landmark CAVE --below` (`dungeon_view.rs`) | builds; NO picture yet |
| Entering dungeons from a cave mouth in the game | `place_rule/`, `place_key/` ported | `models/src/dungeon/` (now roofed) | NOT done (see d1) | — |
| Fish rises, rain rings, ship wakes (`outdoor-life-rule.js` 196-286) | `rules/src/outdoor_life/` | rings exist (`render/src/water/`) | NOT wired (see d5) | fixtures |
| Footprints, dust, falling leaves, breath (`outdoor-life.js` 108-128) | ported (`footprints.rs`, `dust_puffs.rs`, `falling_leaves.rs`, `breath.rs`) | — | NOT drawn (see d6) | fixtures |

## (b) DONE

1. **Life meshes**, `native/models/src/life/` (all files; index in `mod.rs`, exported from
   `models/src/lib.rs` 64-67). Checked by `native/models/tests/library/life.rs` (5
   tests: seven rungs each no finer than the last, triangle limits, bones well formed,
   ship and camp closed surfaces) — passing.
2. **Dungeon roof**: `models/src/dungeon/level_mesh.rs` 66-82, a rock slab over every
   level (the browser had only a dark backdrop). Models tests pass.
3. **`models::SCREEN_PIXELS_TALL` and `FIELD_OF_VIEW_DEGREES` made public**
   (`models/src/detail/detail.rs` 13-19, `detail/mod.rs`, `lib.rs`); `HALF_STEP` made
   `pub(crate)`.
4. **`rules::character::seated_at`** (`rules/src/character/seated_at.rs`), port of
   `seatedAt` (character.js 248). Fixture group `seated at` added to
   `tools/fixtures/cases/character.cases.mjs` (`SEATS`); test
   `a_sitter_is_put_where_the_javascript_puts_one` in
   `rules/tests/js_parity/character.rs`. `Joint::index` is now `const fn`; `HIP_HEIGHT`
   `pub(super)`.
5. **`ResidentDays::of_people`** (`rules/src/interiors/resident_days/resident_days.rs`,
   the block before `residents()`), the direct port of `createResidentDays(plans)`.
   Test `people_made_from_their_plans_alone_keep_the_same_day` in
   `rules/tests/js_parity/interiors/residents.rs` plays the fixture's runs through it.
6. **Widened for the game** (no behaviour change): `GROUND_PER_PERSON`
   (`interiors/plan_layout.rs`), `TUNICS`, `HAIR`, `SKIN` (`townsfolk_walks.rs`).
7. **Renderer**, `native/render/src/life/` (all files) and `Camera::place`
   (`render/src/camera/camera.rs`). Wired through `figure/figure_renderer.rs`
   (`prepare`, `draw`, `draw_caster`, `draw_count`, `set_detail`), `SceneFrame::life`
   (`scene/scene_frame.rs`), and two lines of `scene/scene.rs` (the `figure.prepare`
   call, `report.draw_calls += self.figure.draw_count()`, `set_detail`).
8. **Avatar mesh**: `FigureMesh::traveller` and `FigureMesh::of_living`
   (`render/src/figure/figure_mesh.rs`).
9. **Game wiring**, `native/game/src/life/` (all files, exported from
   `game/src/lib.rs`). Hooks:
   - window: `window/app/frame.rs` 183-201 (moment, step, E, words, models) and 248-268
     (loose, lamps, `life:` in the `SceneFrame`); `window/app/app.rs` (`App<'world>`,
     fields `life`, `moment`, `speak`); `window/app/events.rs` (E sets `speak` via
     `rules::keys::action_for`); `window/run_window.rs` (makes the `LifeRun`);
     `window/pilot.rs` (`Pilot::flying`).
   - screenshot: `game/src/screenshot.rs` 145-260 (life run 20 s ahead, `--below`,
     report line `life: ...`).
   - bench: `game/src/bench/offscreen_bench.rs` 95-97, 114, 183-184, 265-275
     (`LifeRun::frame`).
   - `LandmarkSite::grounds` / `SiteGrounds` (`game/src/land/landmark_site.rs`), the
     settlement's inner extent and turn; `land::{about, after}` widened.
   - `--below` flag (`game/src/options/land_options.rs`, `usage.rs`).
10. **Checks run at handover**: `cargo fmt --all -- --check` clean; clippy clean on
    `models`, `rules`, `world`, and on the libraries of `render` and `game`; tests pass
    for `rules` (535 parity + others), `models` (125), `world` house rules (after
    trimming the bench to 400 lines); `npm test` 286/286, `npm run lint`, `npm run
    fixtures:check` clean. NOT clean, and not from this work: clippy on
    `render/src/things/model_store.rs:142` (a `u64 as usize`) and the `game` test crate
    (`game/tests/plain/*.rs` call `outlines` on an `Option`): both are the other agent's
    work in progress.

## (c) IN PROGRESS (stopped cleanly; the tree builds)

1. **Pictures.** Taken so far (in `build/screenshots/life/`, all `try-*`): market by day
   (`try-market.png`, `try-trader.png`, `try-face-0.png`, `try-face-90.png`), a village
   with fields, miller and sheep (`try-farm.png`), a farmhand at work (`try-field.png`),
   cattle (`try-cattle.png`). Still to take, with the command to start from (a fly
   camera; read the `life:` line the screenshot prints to aim it):
   - road with travellers and a camp at dusk: `--hour 18.5`, campfire reported at
     -11.5,288.6; e.g. `--at -11.5,291.0 --height 2.5 --yaw 0 --pitch -10`
     (`--yaw 0` looks toward -y; the earlier try faced the wrong way).
   - bats at dusk: same place, `--hour 18.5 --pitch 15` looking up.
   - gulls and a ship at Glenby (pier and lighthouse): `--landmark Glenby --hour 10`,
     then move to the pier (the report gives the gulls' place).
   - inn with residents: `--view third --at 537.5,266.5 --inside inn --hour 20`
     (`--inside` stands the avatar in the largest room of the nearest inn).
   - dungeon with vermin: `--landmark "Harden Cave" --below --hour 12`.
   Name the final pictures without `try-` and read every one.
2. **Look fixes made after the first pictures but not yet re-checked**: slimmer sleeves
   and shoulder caps, smaller nose, higher hairline (`person/limbs.rs`, `trunk.rs`,
   `head.rs`); flatter beast backs and a thicker, shorter cattle neck
   (`quadruped/body.rs` masses, `build.rs` `CATTLE`). Next step: re-take
   `try-face-0.png` and `try-cattle.png`.
3. **Bench after**: not run. Baseline ("before", HEAD 277ab90, machine loaded):
   through-a-town-on-foot GPU frame mean 26.7 ms, median 29.8, p95 40.0, 4319/4509
   whole frames over 16.7 ms; over-farmland-on-foot GPU frame mean 34.5 ms, p95 61.0,
   1319/1319 over 16.7 ms. Output in
   `/private/tmp/claude-501/-Volumes-Code-GameDev-ultima-3d/1b4119b1-37ef-42d6-825c-922c09ce553a/scratchpad/p7bench/before.txt`;
   the script that waits for the load is `.../scratchpad/p7bench/run.sh BIN LABEL OUTDIR`.
   Next step: `nice -n 15 cargo build --release -p game -j 4`, then (load under 8)
   `./target/release/game --bench bench/routes/through-a-town-on-foot.json` and
   `over-farmland-on-foot.json` from `native/`, compare GPU frame and frames over 16.7 ms.

## (d) NOT STARTED — pieces for one worker each

**d1. Walk down into a dungeon from a cave mouth (the game, not just a screenshot).**
Goal: E at a cave or ruins mouth takes the avatar into its first level; E at the way in
brings it back. Browser: `renderer/places.js` 50-120 (`enter`, `leave`, `use`),
`renderer/place-rule.js` 94-130 (`useOf`), `renderer/interiors/dungeon/dungeon.js`.
Rules already ported: `rules::place_rule::{doorway_of, place_use, Trail}`,
`rules::interiors::entry_for`. Native pieces ready: `game/src/life/dungeon_view.rs`
(`below_landmark` builds a `DungeonView`: level, model, torches as `Lamp`s with
`room: Some(0)`, a `LitRoom`, camera at the way in) and `dungeon_life.rs` (vermin).
Approach: (1) add a `Below` state to `game/src/player/player.rs` holding a
`DungeonView`; (2) while below, collide against `DungeonLevel::blocked` (not
`LandSolids`) and keep the avatar's height at the level's floor; (3) the camera must be
held inside the level (copy `rules::interiors::PlanLayout::confine`'s idea); (4) in
`window/app/frame.rs` pass the view's lamps and `vec![room]` instead of the room
lights, its `thing()` in `loose`, and step `DungeonLife` into the living list, exactly
as `screenshot.rs` 145-260 does. Trap: the level sits 60 m under the ground
(`UNDERGROUND`); sun shadows reach it through the terrain, which is wanted. Check: a
window run, E at "Harden Cave" goes down; a screenshot `--below` shows torches and rats.

**d2. Talk check in the window.** Goal: confirm E speaks. Code: `life/talk.rs`
`hail_near`, `LifeRun::speak`/`words`. Steps: run `cargo run --release -p game --
--windowed`, walk to a townsperson in Ambergate (537.5,266.5), press E, the readout
shows a quoted line for 5 s. Trap: nobody is hailed while flying or on the free camera.

**d3. Residents seated.** Native buildings mark only `Bed` and `Post`; the browser seats
drinkers on benches (`renderer/interiors/rooms/inn.js`). Add a `Seat` marker kind in
`models/src/model/marker.rs` (owned by the other agent: ask first) or derive seats from
bench pieces, then give those people `seat: Some(height)` in `households.rs`
`home_of` and draw them with `Stance::Sitting` at `seated_at(seat, height)`.

**d4. Smoke from hearths inside rooms.** Browser: `renderer/interiors/smoke.js` and
`smoke-puffs.js` (`puff_at`, `smoke_opacity` already ported in
`rules/src/interiors/smoke_puffs.rs`). Native chimney smoke is in
`game/src/weather/chimney_smoke.rs`; add puffs above `MarkerKind::Light` markers of
power ≥ 8 (hearths) within 30 m, the same way, through `SceneSmoke`.

**d5. Rings on the water: fish rises, rain rings, ship wakes.** Rules:
`rules::outdoor_life::{FishRises, fish_can_rise, RainRings}` and the wakes returned by
`ShipCourses::step` (now dropped in `life/sea_life.rs` `step`, `_wakes`). Browser:
`renderer/outdoor-life.js` 140-160. Native rings: `game/src/player/swimmer_marks.rs`
feeds `RippleRings`; give it more `emit` calls from a new `life/water_marks.rs` stepped
in `LifeRun::step`. Check with the fixtures (already exist) and a picture of a lake at
dawn.

**d6. Footprints, dust, falling leaves, breath.** Rules ported (`footprints.rs`,
`dust_puffs.rs`, `falling_leaves.rs`, `breath.rs`). Browser: `renderer/footprints.js`,
`dust-puffs.js`, `falling-leaves.js`, `breath.js`. Each needs an instanced draw; the
weather's puff renderer (`render/src/weather/`, other agent) can draw dust and breath.
One worker per effect.

**d7. Look, round two** (one worker per item, each checked by a picture):
- person: hands are mitts; add fingers at `Lod::Near` (`person/limbs.rs` `add_arm`);
  the cloak is a flat flared panel, give it folds (`wear.rs` `add_cloak`, bend with a
  `sin` across); hair styles beyond one shell and a plait.
- beasts: legs are thin tubes; shape the hind leg with a hock angle (`legs.rs`,
  `THIGH`/`HOCK_BACK`); add a dewlap to cattle, a mane to the elk.
- a lying beast's legs fold by `LOWER_FOLD` in `life/wild_life.rs` `beast_bones`; check
  a herd at night.

**d8. Code tidy.** `models/src/life/cog.rs` and `camp.rs` still have bare numbers in
`model()` (rail spacing, mast offsets): make each a documented `const`. `LifeKind::Flame`
is built but unused; keep or remove.

## (e) Notes only I had

- The life `quality` is the fixed `QUALITY = 1.0` in `life_renderer.rs`; the land's
  `--quality` does not reach it.
- `LifeRun::step` allocates a `Vec<BoneTurn>` per animal per frame; fine at a few
  hundred, the first thing to pool if the CPU frame grows.
- Townsfolk collide through `LandSolids::first_hit` with `Walker::AVATAR`; a settlement
  is peopled the first time the camera comes within 250 m (`TOWN_REACH`), which costs a
  few ms once (up to 60 `first_hit` calls a person).
- Households come and go within 60 m of the camera (`HOME_REACH`); a worker without a
  bed keeps 7–21, a sleeper without a post is home 19–7.5.
- A screenshot runs life 200 steps of 0.1 s first (`LIFE_AHEAD_STEPS`) with a fixed seed
  (`LifeRun` `SEED`), so the same command gives the same picture.
- Species are chosen from the ground by `models::Species::of_ground`: grass → cattle,
  scrub and hills → sheep, savanna → antelope, tundra → musk ox (its look has horns,
  not antlers), forest → red deer, taiga → elk, desert → camel.
