//! Replays the scripted walks of a fixture with the Rust movement step.

use std::cell::RefCell;

use fixture_support::{Fixture, JsValue};
use rules::Collision;
use rules::avatar::{AvatarInput, AvatarState, AvatarWorld, step};
use rules::frame_step::frame_length;
use rules::water_surface::Sea;
use world::wrap::wrap_coord;
use world::{World, WorldSampler};

/// What a whole fixture of walks came to.
pub(crate) struct Replayed {
  /// How many walks were replayed.
  pub(crate) walks: usize,
  /// How many of them were compared bit for bit.
  pub(crate) exact: usize,
  /// How many frames they held in all.
  pub(crate) frames: usize,
}

/// The avatar's state as `tools/fixtures/walk-script.mjs` records it: everything but the
/// heading and the height of its feet.
fn recorded(state: &AvatarState) -> JsValue {
  JsValue::object([
    ("x", state.x.into()),
    ("y", state.y.into()),
    ("speed", state.speed.into()),
    ("flying", state.flying.into()),
    ("swimming", state.swimming.into()),
    ("submerged", state.submerged.into()),
    ("notice", state.notice.text().into()),
  ])
}

/// Replays every walk the fixture lists over `world`, frame by frame from the recorded
/// keys, and requires the JavaScript avatar's state after each frame.
///
/// A walk the fixture marks exact (the camera never turns) must match bit for bit; the
/// others, every heading and every height (which follows the sea's surface through a
/// sine), within the one tolerance. Either way each walk must end on the tile the
/// JavaScript avatar ended on.
///
/// Each walk has its own sea, as walk-script.mjs gives it one: the walk's tide, and a clock
/// that starts at 0 and runs on by each frame's length before the frame.
pub(crate) fn replay_walks(fixture: &Fixture, world: &World) -> Replayed {
  let sampler = WorldSampler::new(world).unwrap();
  let collision = Collision::new(world, &sampler).unwrap();
  let world_at = |sea: Sea| AvatarWorld {
    manifest: &world.manifest,
    sampler: &sampler,
    collision: &collision,
    sea,
  };
  let (width, height) = (
    f64::from(world.manifest.width_tiles),
    f64::from(world.manifest.height_tiles),
  );
  let mut replayed = Replayed {
    walks: 0,
    exact: 0,
    frames: 0,
  };

  for walk in fixture.extra("walks").list() {
    let name = walk.field("name").text();
    let frames = usize::try_from(walk.field("frames").count()).unwrap();
    let start = walk.field("start").list();
    let sea = RefCell::new(Sea::of(&world.manifest, 0.0, walk.field("tide").number()));
    let state = RefCell::new(AvatarState::standing_at(
      &world_at(*sea.borrow()),
      start[0].number(),
      start[1].number(),
    ));
    let headings = RefCell::new(Vec::new());
    let altitudes = RefCell::new(Vec::new());
    let frame = |args: &[JsValue]| {
      let mut state = state.borrow_mut();
      let mut sea = sea.borrow_mut();
      let avatar_world = world_at(*sea);

      match args[6].text() {
        "takeOff" => state.take_off(),
        "land" => state.land(&avatar_world),
        "" => {}
        other => panic!("the walk presses {other:?}"),
      }

      let input = AvatarInput {
        intent_x: args[1].number(),
        intent_y: args[2].number(),
        running: args[3].boolean(),
        camera_yaw: args[4].number(),
        depth: args[5].number(),
      };

      sea.seconds += frame_length(args[0].number());
      *state = step(&world_at(*sea), &state, &input, args[0].number()).unwrap();
      headings.borrow_mut().push(state.heading);
      altitudes.borrow_mut().push(state.altitude);

      recorded(&state)
    };

    if walk.field("exact").boolean() {
      fixture.check(name, frames, frame);
      replayed.exact += 1;
    } else {
      fixture.check_close(name, frames, frame);
    }

    fixture.check_close(&format!("{name}: heading"), frames, |args| {
      headings.borrow()[usize::try_from(args[0].count()).unwrap()].into()
    });
    fixture.check_close(&format!("{name}: altitude"), frames, |args| {
      altitudes.borrow()[usize::try_from(args[0].count()).unwrap()].into()
    });

    let end = state.borrow();
    let tile: Vec<f64> = walk
      .field("finalTile")
      .list()
      .iter()
      .map(JsValue::number)
      .collect();

    assert_eq!(
      [
        wrap_coord(end.x, width).floor(),
        wrap_coord(end.y, height).floor()
      ],
      [tile[0], tile[1]],
      "the walk \"{name}\" ends on another tile"
    );
    replayed.walks += 1;
    replayed.frames += frames;
  }

  replayed
}
