//! Where a pose puts the figure's joints, and what the figure looks like posed.

use glam::{Mat4, Vec3};
use render::{FigureMesh, joint_transforms};
use rules::character::{Figure, FigurePose, Gait, JOINTS, Joint, Stance, animate};

/// How far a point may be from where the arithmetic puts it, in meters, after matrices in
/// single precision: a few millionths of a meter.
const NARROW_TOLERANCE: f32 = 1e-4;

/// A figure standing still with nothing moving: every joint straight.
const AT_ATTENTION: FigurePose = FigurePose {
  body_lean: 0.0,
  body_sway: 0.0,
  body_lift: 0.0,
  legs: [[0.0; 2]; 2],
  arms: [[0.0; 3]; 2],
  cloak: 0.0,
};

/// The lowest and highest a figure's vertices reach, and the furthest forward and back,
/// in its own frame, when posed.
fn posed_extent(pose: &FigurePose) -> ([f32; 3], [f32; 3]) {
  let mesh = FigureMesh::build(&Figure::traveller()).unwrap();
  let joints = joint_transforms(pose);
  let mut low = Vec3::splat(f32::INFINITY);
  let mut high = Vec3::splat(f32::NEG_INFINITY);

  for vertex in &mesh.vertices {
    let placed = joints[vertex.joint as usize].transform_point3(Vec3::from(vertex.position));

    low = low.min(placed);
    high = high.max(placed);
  }

  (low.to_array(), high.to_array())
}

/// Where a joint's own origin ends up in the figure's frame.
fn origin_of(joints: &[Mat4], joint: Joint) -> [f32; 3] {
  joints[joint.index()]
    .transform_point3(Vec3::ZERO)
    .to_array()
}

#[test]
fn standing_straight_the_figure_is_a_person_s_height_with_its_soles_on_the_ground() {
  let (low, high) = posed_extent(&AT_ATTENTION);

  // The soles are at the figure's own zero, as the browser version's are: the hips are as
  // high as a thigh, a shin and what the boot adds under the ankle. The hair tops out at
  // 1.842 m.
  assert!(
    low[1].abs() < NARROW_TOLERANCE,
    "the lowest point is {}",
    low[1]
  );
  assert!(
    (high[1] - 1.842).abs() < NARROW_TOLERANCE,
    "the highest point is {}",
    high[1]
  );
  // Shoulder to shoulder with the satchel and lantern at the hips: about 60 cm wide.
  assert!(high[0] - low[0] > 0.55 && high[0] - low[0] < 0.7);
  // The toes are in front and the cloak behind.
  assert!(high[2] > 0.15 && low[2] < -0.15);
}

#[test]
fn the_joints_hang_from_one_another_where_the_figure_is_hinged() {
  let joints = joint_transforms(&AT_ATTENTION);
  let near = |found: [f32; 3], expected: [f32; 3]| {
    found
      .iter()
      .zip(expected)
      .all(|(a, b)| (a - b).abs() < NARROW_TOLERANCE)
  };

  assert_eq!(joints.len(), JOINTS.len());
  assert!(near(origin_of(&joints, Joint::Body), [0.0, 0.0, 0.0]));
  assert!(near(origin_of(&joints, Joint::Hip0), [-0.1, 0.96, 0.0]));
  assert!(near(origin_of(&joints, Joint::Knee1), [0.1, 0.52, 0.0]));
  assert!(near(origin_of(&joints, Joint::Elbow0), [-0.25, 1.18, 0.0]));
  assert!(near(origin_of(&joints, Joint::Cloak), [0.0, 1.08, -0.15]));
}

#[test]
fn a_swung_leg_carries_its_knee_and_boot_with_it() {
  let mut pose = AT_ATTENTION;

  // The -x leg swung forward by a quarter turn: its knee is level with the hip, in front.
  pose.legs[0][0] = -std::f64::consts::FRAC_PI_2;

  let joints = joint_transforms(&pose);
  let knee = origin_of(&joints, Joint::Knee0);
  let other = origin_of(&joints, Joint::Knee1);

  assert!((knee[1] - 0.96).abs() < NARROW_TOLERANCE && (knee[2] - 0.44).abs() < NARROW_TOLERANCE);
  assert!((other[1] - 0.52).abs() < NARROW_TOLERANCE && other[2].abs() < NARROW_TOLERANCE);
}

#[test]
fn in_mid_stride_one_foot_is_ahead_the_other_behind_and_the_arms_swing_against_them() {
  let mut gait = Gait::starting(0.0);
  let mut pose = AT_ATTENTION;
  let (mut ahead, mut behind) = (0, 0);

  // Two seconds of a run: several whole strides.
  for _ in 0..240 {
    (gait, pose) = animate(&gait, 1.0 / 120.0, 30.0, Stance::Ground, 0.0);

    let joints = joint_transforms(&pose);
    // How far forward of its hip or shoulder each knee or elbow is, as the body sees it:
    // the body leans into a run, which tips all of them back together.
    let upright = joints[Joint::Body.index()].inverse();
    let seen = |joint: Joint| upright.transform_point3(Vec3::from(origin_of(&joints, joint)));
    let forward = |hinge: Joint, bend: Joint| seen(bend).z - seen(hinge).z;
    let (knee0, knee1) = (
      forward(Joint::Hip0, Joint::Knee0),
      forward(Joint::Hip1, Joint::Knee1),
    );
    let (elbow0, elbow1) = (
      forward(Joint::Shoulder0, Joint::Elbow0),
      forward(Joint::Shoulder1, Joint::Elbow1),
    );

    // The knees are never on the same side of the hips, and each arm is on the side its
    // own leg is not.
    assert!(knee0 * knee1 <= 1e-6, "{knee0} {knee1}");
    assert!((knee0 - knee1) * (elbow0 - elbow1) <= 1e-6);

    if knee0 > 0.15 {
      ahead += 1;
    }

    if knee0 < -0.15 {
      behind += 1;
    }
  }

  assert!(ahead > 40 && behind > 40, "ahead {ahead}, behind {behind}");

  let (low, _) = posed_extent(&pose);

  assert!(
    low[1] > -0.1,
    "a running figure's feet stay at the ground: {}",
    low[1]
  );
}

#[test]
fn a_swimmer_lies_forward_and_a_flier_leans() {
  let pose_after = |stance| {
    let mut gait = Gait::starting(0.0);
    let mut pose = AT_ATTENTION;

    for _ in 0..360 {
      (gait, pose) = animate(&gait, 1.0 / 120.0, 3.0, stance, 0.0);
    }

    pose
  };
  let (_, standing) = posed_extent(&pose_after(Stance::Ground));
  let (_, flying) = posed_extent(&pose_after(Stance::Flying));
  let (_, swimming) = posed_extent(&pose_after(Stance::Swimming));

  // Leaning forward brings the head down and forward: a little in flight, most of the way
  // to level in the water.
  assert!(standing[1] > 1.8);
  assert!(flying[1] < standing[1] - 0.15 && flying[1] > 1.4);
  assert!(
    swimming[1] < 1.1,
    "a swimmer's highest point is {}",
    swimming[1]
  );
  assert!(
    swimming[2] > 1.5,
    "a swimmer reaches {} forward",
    swimming[2]
  );
}

#[test]
fn a_bent_knee_lifts_its_own_boot_behind_and_leaves_the_other_leg_alone() {
  let mut pose = AT_ATTENTION;

  // The -x knee bent back by a quarter turn: its shin is level, pointing behind.
  pose.legs[0][1] = std::f64::consts::FRAC_PI_2;

  let joints = joint_transforms(&pose);
  let ankle = |knee: Joint| {
    joints[knee.index()]
      .transform_point3(Vec3::new(0.0, -0.44, 0.0))
      .to_array()
  };
  let (bent, straight) = (ankle(Joint::Knee0), ankle(Joint::Knee1));

  assert!((bent[1] - 0.52).abs() < NARROW_TOLERANCE && (bent[2] + 0.44).abs() < NARROW_TOLERANCE);
  assert!((straight[1] - 0.08).abs() < NARROW_TOLERANCE && straight[2].abs() < NARROW_TOLERANCE);
}

/// How far below its own zero a figure is put to sit with its thighs on the ground, in
/// meters: `seatedAt(0)` of character.js, a thigh's thickness (0.075) less what is left of
/// the hips' height (0.96) after they have come down by `SITTING_DROP` (0.43).
const SEATED_ON_THE_GROUND: f32 = 0.075 - (0.96 - 0.43);

/// How far the lowest point of a seated figure's leg may be from the ground, in meters: the
/// slight lean of someone sitting brings the hips down under a millimeter.
const SEATED_TOLERANCE: f32 = 0.001;

#[test]
fn sitting_on_the_ground_the_knees_are_up_and_the_heels_of_the_boots_are_on_it() {
  // Sat down long enough for the body to have taken up its lean.
  let mut gait = Gait::starting(0.0);
  let mut pose = AT_ATTENTION;

  for _ in 0..600 {
    (gait, pose) = animate(&gait, 1.0 / 60.0, 0.0, Stance::SittingOnGround, 0.0);
  }

  let mesh = FigureMesh::build(&Figure::traveller()).unwrap();
  let joints = joint_transforms(&pose);
  let lowest_of = |limb: Joint| {
    mesh
      .vertices
      .iter()
      .filter(|vertex| vertex.joint as usize == limb.index())
      .map(|vertex| {
        joints[limb.index()]
          .transform_point3(Vec3::from(vertex.position))
          .y
          + SEATED_ON_THE_GROUND
      })
      .fold(f32::INFINITY, f32::min)
  };

  for (hip, knee) in [(Joint::Hip0, Joint::Knee0), (Joint::Hip1, Joint::Knee1)] {
    // The hip is a thigh's thickness above the ground, so the thigh rests on it there.
    assert!(
      (origin_of(&joints, hip)[1] + SEATED_ON_THE_GROUND - 0.075).abs() < SEATED_TOLERANCE,
      "the hip is {} above the ground",
      origin_of(&joints, hip)[1] + SEATED_ON_THE_GROUND
    );
    // Nothing of the shin or the boot is under the ground or left in the air: the heel
    // is on it.
    assert!(
      lowest_of(knee).abs() < SEATED_TOLERANCE,
      "the boot's lowest point is {} off the ground",
      lowest_of(knee)
    );
    // The knee is drawn up well clear of the ground.
    assert!(origin_of(&joints, knee)[1] + SEATED_ON_THE_GROUND > 0.2);
  }

  // On a seat, by contrast, the shins hang: that pose is not for the ground.
  let (_, chair) = animate(&Gait::starting(0.0), 0.0, 0.0, Stance::Sitting, 0.0);
  let hanging = joint_transforms(&chair);

  assert!(origin_of(&hanging, Joint::Knee0)[1] + SEATED_ON_THE_GROUND < 0.2);
}
