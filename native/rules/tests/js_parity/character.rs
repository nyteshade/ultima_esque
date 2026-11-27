//! `rules::character` against `renderer/character/character.js` and the traveller's kit
//! in `renderer/avatar.js`: the figure's joints and parts, read out of the JavaScript
//! scene, and its pose frame by frame.

use std::cell::RefCell;

use fixture_support::{Fixture, JsValue};
use rules::character::{Figure, Gait, JOINTS, Joint, Shape, Stance, animate, seated_at};

/// Joints and parts of the traveller, as `npm run fixtures` reports the `joints` and
/// `parts` groups of `character.json`.
const JOINT_CASES: usize = 10;
/// See [`JOINT_CASES`].
const PART_CASES: usize = 27;

/// The pose sequences of the fixture and the frames in each.
const SEQUENCES: [(&str, usize); 7] = [
  ("pose: standing, then a walk, a run and a stop", 350),
  ("pose: into the water and swimming", 170),
  ("pose: taking off, a boosted flight and landing", 180),
  ("pose: sitting down and getting up", 110),
  ("pose: sitting down on the ground and getting up", 110),
  ("pose: frames that ran long, and one of no length", 17),
  ("pose: frames of lengths no clock should give", 22),
];

/// Numbers as the list JavaScript writes them in.
fn list<const N: usize>(values: [f64; N]) -> JsValue {
  values.into_iter().map(JsValue::from).collect()
}

/// A count as the double JavaScript holds it as.
fn count(value: u32) -> f64 {
  f64::from(value)
}

/// One of the figure's entries, by the position a case names.
fn at<T: Copy>(entries: &[T], args: &[JsValue]) -> T {
  entries[usize::try_from(args[0].count()).unwrap()]
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  let mut expected = vec!["joints", "parts", "seated at"];

  expected.extend(SEQUENCES.map(|(name, _)| name));
  expected.sort_unstable();

  assert_eq!(Fixture::tracked("character").group_names(), expected);
}

#[test]
fn the_figure_is_hinged_where_the_javascript_one_is() {
  Fixture::tracked("character").check("joints", JOINT_CASES, |args| {
    let joint = at(&JOINTS, args);

    JsValue::object([
      ("name", joint.name().into()),
      (
        "parent",
        joint.parent().map_or("", |parent| parent.name()).into(),
      ),
      ("pivot", list(joint.pivot())),
    ])
  });
}

#[test]
fn the_figure_is_built_of_the_same_pieces_in_the_same_places() {
  let figure = Figure::traveller();

  Fixture::tracked("character").check("parts", PART_CASES, |args| {
    let part = at(&figure.parts, args);
    let (shape, size) = match part.shape {
      Shape::Capsule {
        radius,
        middle,
        cap_segments,
        radial_segments,
      } => (
        "Capsule",
        vec![radius, middle, count(cap_segments), count(radial_segments)],
      ),
      Shape::Cylinder {
        top_radius,
        bottom_radius,
        height,
        radial_segments,
      } => (
        "Cylinder",
        vec![top_radius, bottom_radius, height, count(radial_segments)],
      ),
      Shape::Sphere {
        radius,
        width_segments,
        height_segments,
        polar_reach,
      } => (
        "Sphere",
        vec![
          radius,
          count(width_segments),
          count(height_segments),
          polar_reach,
        ],
      ),
      Shape::Cuboid {
        width,
        height,
        depth,
      } => ("Box", vec![width, height, depth]),
      Shape::Cone {
        radius,
        height,
        radial_segments,
      } => ("Cone", vec![radius, height, count(radial_segments)]),
    };
    let [red, green, blue] = part.material.color();

    JsValue::object([
      ("joint", part.joint.name().into()),
      ("shape", shape.into()),
      ("size", size.into_iter().map(JsValue::from).collect()),
      ("position", list(part.position)),
      ("turnY", part.turn_y.into()),
      (
        "color",
        format!("{red:02x}{green:02x}{blue:02x}").as_str().into(),
      ),
      ("roughness", part.material.roughness().into()),
    ])
  });
}

#[test]
fn the_figure_stands_walks_runs_swims_flies_and_sits_as_the_javascript_one_does() {
  let fixture = Fixture::tracked("character");
  let idle_start = fixture.extra("constants").field("IDLE_START").number();
  let mut frames = 0;

  for (sequence, expected) in SEQUENCES {
    let gait = RefCell::new(Gait::starting(idle_start));

    // Compared within the one tolerance: every angle goes through sine or cosine.
    fixture.check_close(sequence, expected, |args| {
      let (next, pose) = animate(
        &gait.borrow(),
        args[0].number(),
        args[1].number(),
        Stance::named(args[2].text()).unwrap(),
        args[3].number(),
      );

      *gait.borrow_mut() = next;

      JsValue::object([
        ("bodyLean", pose.body_lean.into()),
        ("bodySway", pose.body_sway.into()),
        ("bodyLift", pose.body_lift.into()),
        ("legs", pose.legs.into_iter().map(list).collect()),
        ("arms", pose.arms.into_iter().map(list).collect()),
        ("cloak", pose.cloak.into()),
      ])
    });
    frames += expected;
  }

  assert_eq!(frames, 959);
}

/// Frames a swimmer is posed for in the tests below, and their length in seconds.
const SWUM_FRAMES: usize = 30;
/// See [`SWUM_FRAMES`].
const SWUM_FRAME: f64 = 1.0 / 60.0;
/// A swimmer's speed in those tests, in meters a second.
const SWUM_SPEED: f64 = 3.0;

#[test]
fn each_half_of_a_limb_overlaps_its_joints_by_half_its_own_thickness() {
  let figure = Figure::traveller();
  // The parts come limb by limb: the upper half, the lower half, then the hand or boot.
  let limbs: [(usize, f64, f64); 4] = [
    (0, 0.44, 0.075),
    (3, 0.44, 0.075),
    (6, 0.3, 0.055),
    (9, 0.3, 0.055),
  ];

  for (first, length, thickness) in limbs {
    let halves = [(first, thickness), (first + 1, thickness * 0.88)];

    for (part, expected) in halves {
      let Shape::Capsule { radius, middle, .. } = figure.parts[part].shape else {
        panic!("part {part} is not a capsule");
      };

      assert_eq!(radius.to_bits(), expected.to_bits(), "part {part}");
      assert_eq!(
        middle.to_bits(),
        (length - expected).to_bits(),
        "part {part}"
      );
    }
  }
}

/// How far a sole may be from the figure's zero, in meters: the sum of four lengths in
/// doubles is out by a few parts in 10^17 at most.
const SOLE_TOLERANCE: f64 = 1e-12;

#[test]
fn the_soles_of_the_boots_are_at_the_figures_own_zero_and_nothing_is_lower() {
  let figure = Figure::traveller();
  // How high a part's middle is when the figure stands straight: its own height on its
  // joint, and every joint's above the one it hangs from.
  let middle = |part: &rules::character::Part| {
    let mut height = part.position[1];
    let mut joint = Some(part.joint);

    while let Some(hinge) = joint {
      height += hinge.pivot()[1];
      joint = hinge.parent();
    }

    height
  };
  let soles: Vec<f64> = figure
    .parts
    .iter()
    .filter_map(|part| match part.shape {
      Shape::Cuboid { height, .. } if matches!(part.joint, Joint::Knee0 | Joint::Knee1) => {
        Some(middle(part) - height / 2.0)
      }
      _ => None,
    })
    .collect();

  assert_eq!(soles.len(), 2);

  for sole in soles {
    assert!(sole.abs() < SOLE_TOLERANCE, "a sole is at {sole}");
  }

  // Nothing else reaches the ground: every other part's middle is well above it.
  assert!(figure.parts.iter().all(|part| middle(part) >= 0.0));
}

#[test]
fn a_swimmer_kicks_by_the_frames_time_and_a_frame_of_no_length_moves_nothing() {
  let mut gait = Gait::starting(0.0);
  let mut poses = Vec::new();

  for _ in 0..SWUM_FRAMES {
    let (next, pose) = animate(&gait, SWUM_FRAME, SWUM_SPEED, Stance::Swimming, 0.0);

    gait = next;
    poses.push(pose);
  }

  let (after, still) = animate(&gait, 0.0, SWUM_SPEED, Stance::Swimming, 0.0);

  assert_eq!(after, gait);
  assert_eq!(still.legs, poses[SWUM_FRAMES - 1].legs);
  assert!(
    poses.windows(2).all(|pair| pair[0].legs != pair[1].legs),
    "the legs stood still while time passed"
  );
}

/// Seats the fixture sits figures on, as `SEATS` in character.cases.mjs.
const SEAT_CASES: usize = 9;

#[test]
fn a_sitter_is_put_where_the_javascript_puts_one() {
  Fixture::tracked("character").check("seated at", SEAT_CASES, |args| {
    // A figure made with no height is the usual height.
    let height = if matches!(args[1], JsValue::Null) {
      1.0
    } else {
      args[1].number()
    };

    seated_at(args[0].number(), height).into()
  });
}
