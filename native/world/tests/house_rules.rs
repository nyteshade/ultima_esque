//! Checks the house rules in `docs/rust-guidelines.md` that no compiler lint covers.
//! The twin of the last test in `tests/imports.test.mjs`.

use std::fs;
use std::path::{Path, PathBuf};

/// Where a file has plainly stopped being one thing, in lines. Same value as the limit
/// in `tests/imports.test.mjs`.
const MAX_LINES: usize = 400;

/// The fewest `.rs` and `.wgsl` files the walk must find: the count once phase 5 had put
/// things on the land (1221: world 56, rules 495, models 277, render 240, game 146 and the
/// tests' fixture_support 7), less the 21 odd ones, so that a merge of a few small files
/// does not fail the guard while a walk of the wrong folder, or of nothing, still does;
/// and the 44 of the sound crate (phase 8) on top, and the 45 the weather (phase 6) added:
/// render's `weather/` (33), game's `weather/` (7), `standpoint.rs`, `weather_options.rs`
/// and rules' `wet_ground.rs`, and their tests (3), less the old `options/weather.rs`;
/// and the 315 the model library's second pass added to `models` (277 to 592 files); and
/// the 11 of the frame-rate and look work (render's `flame/` (4), `keeping.rs`,
/// `between_frames.rs`, `worker_priority.rs`; game's `frame_steps.rs`, `found.rs`,
/// `making.rs`, `fitted_render_scale.rs`); the 2 of the hearth smoke (game's
/// `weather/hearth_smoke.rs` and its test); the 4 of the life step's own timing and
/// caching (game's `life/life_times.rs`, `life/life_models.rs`, `land/marker_cache.rs` and
/// `land/chunk_work.rs`) and the one the bench's GPU times moved to
/// (`bench/gpu_milliseconds.rs`); the one `ThingSource` of the land moved to
/// (`land/land_things.rs`); the 10 of the look fixes (the field hedgerow (6), the trees'
/// variety (3) and the inside-size test) and the one the furniture's flame test was split
/// into; less the one `models/src/life/small/flame.rs` removed with the unused
/// `LifeKind::Flame`; and the 3 of two-bone skinning (models' `life/rest_offsets.rs`,
/// render's `life/rest_matrices.rs` and its test); and the 4 of the hands
/// (`person/hand.rs`, `hand_shape.rs`, `palm.rs` and their test); and the 5 of the rebuilt
/// head (`person/head_measure.rs`, `person/head_shape.rs`, `person/hair.rs`,
/// `person/complexion.rs` and the head's test); and the one the door-placement test was
/// split into (`building_door_placement.rs`); and the 3 of the water marks (game's
/// `life/water_marks.rs` and its test, and `life/life_report.rs`, which the report moved
/// out of `life_run.rs` to keep it under 400 lines); and the one of the looks test
/// (`game/tests/plain/looks.rs`, which holds every person to one hair style); and the 5 of
/// the rebuilt body (models' `person/body.rs`, `person/loft.rs` and their test, and render's
/// `person_clothes.rs` and `person_garments.rs`); and the 2 of the weather and lights
/// step's own timing (game's `weather/weather_times.rs` and its test); and the one of the
/// person's hair models (`models/tests/library/hair_models.rs`, which holds each model to
/// the hair of its own style); and the 3 the hair was rebuilt with (models'
/// `person/hair_shell.rs`, `person/hair_fall.rs` and `person/head_landmarks.rs`); and the one
/// of the dungeon levels kept once laid out (game's `land/dungeon_levels.rs`, which a second
/// visit reads instead of laying the level out again); and the 5 of the face up close
/// (models' `person/face_grid.rs`, `person/face_paint.rs`, `person/eye_shape.rs`,
/// `person/brow.rs` and their test `library/face.rs`); and the one of the eye seen from
/// in front (`models/tests/library/eye_opening.rs`, which rasterizes the head and counts
/// the pixels of the opening); and the one of the hedge's colour (models' test
/// `library/hedge_colour.rs`); and the 3 of the clothes as cloth (models'
/// `person/outline.rs`, `person/worn.rs`, which `person/wear.rs` was split into, and
/// render's test `person_cloth.rs`); and the 3 of the sleeves on the arms and the cloak
/// over them (render's tests `cloth_picture.rs`, `person_sleeves.rs` and
/// `person_cloak_arms.rs`); and the 2 of the hedge's lighting (models' test
/// `library/hedge_light.rs` and the far stand-in's painting moved out of
/// `yard/hedgerow.rs` into `yard/hedgerow_standin.rs`); and the one that times the ship's
/// and the camp's models (`models/examples/life_model_cost.rs`, which says whether they
/// are worth building off the frame's thread); and the one of the window's own picture
/// size (`game/tests/plain/fitted_scale.rs`); and the 6 of the lit windows' light (models'
/// `building/window_light.rs`, game's `lights/window_lamps.rs`, rules' `lamp_light.rs`,
/// and their three tests); and the one of the three faults left on the clothes
/// (`render/tests/plain/person_cloak_fit.rs`, which measures the tunic through the cloak,
/// the collar on the neck and the sleeve outside the cloak mid-walk), and the one the
/// collar is built from (`models/src/life/person/skin_outline.rs`, which `body.rs` was
/// split into to keep it under 400 lines); and the one of the player's own figure
/// (`render/tests/plain/person_player_fit.rs`, which poses it through the figure's own
/// joint transforms and holds its two-joint blend to its rest place); and the 6 of the
/// inn's guests (rules' `interiors/tap_room.rs` and its test, game's
/// `life/tap_room_life.rs`, and its tests `tap_room.rs`, `tap_room_seats.rs` and
/// `tap_room_setup.rs`, which the first was split into to keep it under 400 lines); and the
/// 2 that hold a building's inside to its floors (game's tests `inside_spot.rs`, which
/// keeps the avatar's spot clear of furniture and walls, and `inn_storeys.rs`, which keeps
/// everyone in an inn on the floor of their own storey).
const FEWEST_SOURCES: usize = 1200 + 44 + 45 + 315 + 11 + 2 + 5 + 1 + 10 + 1 - 1
  + 3
  + 4
  + 5
  + 1
  + 3
  + 3
  + 1
  + 5
  + 2
  + 1
  + 3
  + 1
  + 5
  + 1
  + 1
  + 3
  + 3
  + 2
  + 1
  + 1
  + 6
  + 1
  + 1
  + 1
  + 6
  + 2;

/// The crates of the workspace: world, rules, models, render, game, sound and the tests'
/// fixture_support.
const CRATES: usize = 7;

/// Files that are allowed past [`MAX_LINES`], each with the reason it stays whole. Empty:
/// no file needs it yet.
const KEPT_WHOLE: [(&str, &str); 0] = [];

/// Lists every file under a folder that has one of the extensions, skipping `build_output`:
/// Cargo's own folder at the workspace root. A source folder that happens to be called
/// `target` (the render crate has one) is walked like any other.
fn files_in(folder: &Path, build_output: &Path, extensions: &[&str], found: &mut Vec<PathBuf>) {
  let Ok(entries) = fs::read_dir(folder) else {
    return;
  };

  for path in entries.flatten().map(|entry| entry.path()) {
    if path.is_dir() && path != build_output {
      files_in(&path, build_output, extensions, found);
    } else if path
      .extension()
      .is_some_and(|extension| extensions.iter().any(|wanted| extension == *wanted))
    {
      found.push(path);
    }
  }
}

#[test]
fn every_file_is_small_enough_to_read_in_one_go_and_every_crate_is_linted() {
  let root = Path::new(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .expect("the workspace folder");
  let text = |path: &PathBuf| fs::read_to_string(path).expect("a readable file");
  let (mut sources, mut manifests) = (Vec::new(), Vec::new());

  let build_output = root.join("target");

  files_in(root, &build_output, &["rs", "wgsl"], &mut sources);
  files_in(root, &build_output, &["toml"], &mut manifests);
  manifests.retain(|path| path.ends_with("Cargo.toml") && text(path).contains("[package]"));

  let long: Vec<_> = sources
    .iter()
    .filter(|path| text(path).lines().count() > MAX_LINES)
    .filter(|path| {
      !KEPT_WHOLE
        .iter()
        .any(|(kept, _reason)| path.ends_with(kept))
    })
    .collect();
  let unlinted: Vec<_> = manifests
    .iter()
    .filter(|path| !text(path).contains("[lints]\nworkspace = true"))
    .collect();

  assert!(
    sources.len() >= FEWEST_SOURCES,
    "only {} source files were checked",
    sources.len()
  );
  assert_eq!(manifests.len(), CRATES, "crate manifests checked");
  assert!(long.is_empty(), "files over {MAX_LINES} lines: {long:?}");
  assert!(
    unlinted.is_empty(),
    "crates that skip the workspace lints: {unlinted:?}"
  );
}
