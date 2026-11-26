//! `rules::camera_rig` against `renderer/camera.js`: scripted sessions over the made-up
//! walking world, replayed frame by frame.

use std::cell::RefCell;

use super::support::{sampler_of, walk_world};
use fixture_support::{Fixture, JsValue};
use rules::{CameraRig, Look, ZOOM_FAR_TILES, ZOOM_MIDDLE_TILES, ZOOM_NEAR_TILES};
use world::js_number::max;

/// The sessions of `camera-rig.json` and the frames in each, as `npm run fixtures`
/// reports them.
const SESSIONS: [(&str, usize); 6] = [
  (
    "behind a swimmer at the nearest zoom, dragged low, then a window made tall",
    450,
  ),
  (
    "following a walk at the middle zoom, then orbiting and zooming",
    310,
  ),
  ("frames of lengths no clock should give, and of an hour", 70),
  (
    "out to sea, a dive with the camera following under, and back up",
    540,
  ),
  (
    "through the avatar's eyes, looking all the way up and down",
    270,
  ),
  (
    "up among the mountains at the far zoom, the view kept clear of the ground",
    360,
  ),
];

/// Frames in all the sessions together.
const FRAMES: usize = 2000;

/// Three numbers as the list JavaScript writes them in.
fn triple(values: [f64; 3]) -> JsValue {
  values.into_iter().map(JsValue::from).collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("camera-rig").group_names(),
    SESSIONS.map(|(name, _)| name)
  );
}

#[test]
fn the_zoom_presets_are_the_javascript_ones() {
  let presets = Fixture::tracked("camera-rig").extra("presets");

  for (name, tiles) in [
    ("near", ZOOM_NEAR_TILES),
    ("middle", ZOOM_MIDDLE_TILES),
    ("far", ZOOM_FAR_TILES),
  ] {
    assert_eq!(presets.field(name).number().to_bits(), tiles.to_bits());
  }
}

#[test]
fn the_camera_follows_orbits_zooms_dives_and_looks_through_the_eyes_as_in_javascript() {
  let fixture = Fixture::tracked("camera-rig");
  let world = walk_world();
  let sampler = sampler_of(&world);
  let mut frames = 0;

  for (session, expected) in SESSIONS {
    let aspect = fixture.extra("aspects").field(session).number();
    let rig = RefCell::new(CameraRig::new(&world.manifest, aspect));

    // Compared within the one tolerance: the arm from what the camera looks at to the
    // camera goes through sine and cosine, and the zoom through `Math.exp`. The camera's
    // place is compared as what it looks at and the arm from there, and each part of the
    // arm as a share of the larger of 1 and how far along that axis the camera looks:
    // the place the arm is taken from was rounded at its own size, which may be far
    // larger than the arm or far smaller, and a last-place difference in either is then
    // judged against the size of the number it arose in.
    fixture.check_close(session, expected, |args| {
      let mut rig = rig.borrow_mut();

      match args[7].text() {
        "resize" => rig.resize(args[8].number()),
        "setViewWidth" => rig.set_view_width(args[8].number()),
        "toggleFirstPerson" => rig.toggle_first_person(),
        "" => {}
        other => panic!("the session does {other:?}"),
      }

      let view = rig.update(
        &sampler,
        args[0].number(),
        &Look {
          dx: args[1].number(),
          dy: args[2].number(),
          wheel: args[3].number(),
        },
        [args[4].number(), args[5].number(), args[6].number()],
      );

      JsValue::object([
        ("lookAt", triple(view.look_at)),
        (
          "armShare",
          triple([0, 1, 2].map(|axis| {
            (view.position[axis] - view.look_at[axis]) / max(1.0, view.look_at[axis].abs())
          })),
        ),
        ("yaw", rig.yaw().into()),
        ("distance", rig.distance().into()),
        ("viewWidthTiles", rig.view_width_tiles().into()),
        ("firstPerson", rig.first_person().into()),
      ])
    });
    frames += expected;
  }

  assert_eq!(frames, FRAMES);
}

/// The picture's shapes the zoom is asked for in: a tall window, a square and a wide one.
const ASPECTS: [f64; 3] = [0.6, 1.0, 16.0 / 9.0];
/// Frames the camera is given to close on its zoom, their length in seconds, and how
/// near the asked width the view must then be, in tiles.
const SETTLING_FRAMES: usize = 600;
/// See [`SETTLING_FRAMES`].
const SETTLING_FRAME: f64 = 1.0 / 60.0;
/// See [`SETTLING_FRAMES`].
const SETTLED_WITHIN: f64 = 1e-6;
/// Where a swimmer's eyes are above the sea, in meters: 1.5 m above feet 0.55 m under.
const SWIMMER_EYES: f64 = 0.95;
/// The lowest the camera may sit above the sea, in meters. Same value as in camera.js.
const SEA_CLEARANCE: f64 = 1.2;
/// The rig's starting height above level, in radians, and how near it the camera must
/// stay behind a swimmer.
const START_PITCH: f64 = 0.55;
/// See [`START_PITCH`].
const PITCH_WITHIN: f64 = 0.02;
/// The nearest the camera comes, in meters.
const NEAREST: f64 = 2.5;
/// Open sea in the made-up walking world, in tiles: where the dive session swims.
const OPEN_SEA: [f64; 2] = [4.5, 6.7];

#[test]
fn a_zoom_is_the_width_it_asks_for_whatever_the_pictures_shape() {
  let world = walk_world();
  let sampler = sampler_of(&world);

  for aspect in ASPECTS {
    let mut rig = CameraRig::new(&world.manifest, aspect);

    rig.set_view_width(ZOOM_MIDDLE_TILES);

    for _ in 0..SETTLING_FRAMES {
      rig.update(
        &sampler,
        SETTLING_FRAME,
        &Look::default(),
        [120.0, 30.0, 125.0],
      );
    }

    assert!(
      (rig.view_width_tiles() - ZOOM_MIDDLE_TILES).abs() < SETTLED_WITHIN,
      "at {aspect} the view is {} tiles wide",
      rig.view_width_tiles()
    );
  }
}

#[test]
fn a_swimmer_is_seen_from_behind_at_the_closest_zoom_with_the_camera_above_the_water() {
  let world = walk_world();
  let sampler = sampler_of(&world);
  let tile = world.manifest.tile_size_meters;
  let sea = world.manifest.sea_level * tile;
  let eyes = [OPEN_SEA[0] * tile, sea + SWIMMER_EYES, OPEN_SEA[1] * tile];
  let mut rig = CameraRig::new(&world.manifest, ASPECTS[2]);
  let mut view = rig.update(&sampler, 0.0, &Look::default(), eyes);

  rig.set_view_width(0.0);

  for _ in 0..SETTLING_FRAMES {
    view = rig.update(&sampler, SETTLING_FRAME, &Look::default(), eyes);
  }

  let [x, y, z] = view.position;
  let back = (x - eyes[0]).hypot(z - eyes[2]);
  let above = (y - eyes[1]).atan2(back);

  assert!((rig.distance() - NEAREST).abs() < SETTLED_WITHIN);
  assert!(y >= sea + SEA_CLEARANCE, "the camera is at {y}, in the sea");
  assert!(
    (above - START_PITCH).abs() < PITCH_WITHIN,
    "the camera stands {above} radians above the swimmer, not behind it"
  );
}
