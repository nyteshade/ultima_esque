//! The traveller: head, torso, arms and legs, each limb hinged at the shoulder or hip and
//! again at the elbow or knee, with a cloak, a satchel and a lantern. Mirrors
//! `createCharacter` in `renderer/character/character.js` with the traveller's own
//! palette, and the kit `createAvatar` hangs from the belt in `renderer/avatar.js`.
//!
//! The palette's other choices (a skirt, a hat, another build) dress the townsfolk and
//! are not here: they come with the people, in phase 7.

use std::f64::consts::PI;

use super::joint::{
  ARM_HALF, BOOT_FORWARD, BOOT_HEIGHT, BOOT_LENGTH, END_DROP, HALVES, Joint, LEG_HALF, LEG_RADIUS,
};
use super::material::Material;
use super::part::Part;
use super::shape::Shape;

/// Thickness of an upper arm, as a radius in meters. Same value as the `0.055`.
const ARM_RADIUS: f64 = 0.055;
/// The lower half of a limb is this share as thick as the upper. Same value as
/// `LOWER_TAPER` in character.js.
const LOWER_TAPER: f64 = 0.88;
/// Rings in each cap of a limb's capsules and faces round them. Same values as the
/// `3, 8` in `limb`.
const LIMB_CAP_SEGMENTS: u32 = 3;
/// See [`LIMB_CAP_SEGMENTS`].
const LIMB_RADIAL_SEGMENTS: u32 = 8;
/// The share of a sphere the hair covers, from the crown down. Same value as
/// `Math.PI * 0.55`.
const HAIR_REACH: f64 = 0.55;
/// A quarter turn is pi over this: the lantern's four-sided cap is turned so its faces
/// line up with the lantern's. Same value as `Math.PI / 4`.
const CAP_TURN_DIVISOR: f64 = 4.0;

/// A whole sphere of this radius, with this many faces round it and from pole to pole.
const fn ball(radius: f64, width_segments: u32, height_segments: u32) -> Shape {
  Shape::Sphere {
    radius,
    width_segments,
    height_segments,
    polar_reach: PI,
  }
}

/// A box of these sizes, in meters.
const fn cuboid(width: f64, height: f64, depth: f64) -> Shape {
  Shape::Cuboid {
    width,
    height,
    depth,
  }
}

/// A cylinder or cut-off cone of these sizes, in meters.
const fn cylinder(top_radius: f64, bottom_radius: f64, height: f64, radial_segments: u32) -> Shape {
  Shape::Cylinder {
    top_radius,
    bottom_radius,
    height,
    radial_segments,
  }
}

/// A part that is not turned.
const fn piece(joint: Joint, shape: Shape, position: [f64; 3], material: Material) -> Part {
  Part {
    joint,
    shape,
    position,
    turn_y: 0.0,
    material,
  }
}

/// A boot before it is moved to the end of its shin: its size, in meters. Same values as
/// `BoxGeometry(0.13, BOOT_HEIGHT, BOOT_LENGTH)` in `boot`.
const BOOT: Shape = cuboid(0.13, BOOT_HEIGHT, BOOT_LENGTH);

/// A hand before it is moved to the end of its forearm. Same values as
/// `SphereGeometry(0.055, 8, 6)` in `hand`.
const HAND: Shape = ball(0.055, 8, 6);

/// The pieces of the trunk and head, the cloak, the face, and the traveller's kit, each
/// with its form, where its middle is in meters from its joint, and what it is made of.
/// Same values, in the same order, as the pieces of `body.add(…)` in character.js and the
/// satchel, flap, lantern and cap of avatar.js.
const TRUNK: [Part; 15] = [
  // Torso, hips, belt, neck, head, hair and nose.
  piece(
    Joint::Body,
    Shape::Capsule {
      radius: 0.19,
      middle: 0.36,
      cap_segments: 4,
      radial_segments: 10,
    },
    [0.0, 1.22, 0.0],
    Material::Tunic,
  ),
  piece(
    Joint::Body,
    cylinder(0.2, 0.22, 0.24, 10),
    [0.0, 0.94, 0.0],
    Material::Tunic,
  ),
  piece(
    Joint::Body,
    cylinder(0.205, 0.205, 0.06, 10),
    [0.0, 1.03, 0.0],
    Material::Leather,
  ),
  piece(
    Joint::Body,
    cylinder(0.06, 0.07, 0.1, 8),
    [0.0, 1.56, 0.0],
    Material::Skin,
  ),
  piece(
    Joint::Body,
    ball(0.125, 12, 10),
    [0.0, 1.7, 0.0],
    Material::Skin,
  ),
  piece(
    Joint::Body,
    Shape::Sphere {
      radius: 0.132,
      width_segments: 12,
      height_segments: 8,
      polar_reach: PI * HAIR_REACH,
    },
    [0.0, 1.71, -0.012],
    Material::Hair,
  ),
  piece(
    Joint::Body,
    ball(0.03, 6, 5),
    [0.0, 1.69, 0.125],
    Material::Skin,
  ),
  // The cloak hangs at its own joint, which is where its middle is.
  piece(
    Joint::Cloak,
    cuboid(0.46, 0.85, 0.05),
    [0.0, 0.0, 0.0],
    Material::Cloak,
  ),
  // Eyes and mouth.
  piece(
    Joint::Body,
    ball(0.016, 6, 5),
    [-0.045, 1.72, 0.113],
    Material::Leather,
  ),
  piece(
    Joint::Body,
    ball(0.016, 6, 5),
    [0.045, 1.72, 0.113],
    Material::Leather,
  ),
  piece(
    Joint::Body,
    cuboid(0.05, 0.008, 0.01),
    [0.0, 1.655, 0.118],
    Material::Leather,
  ),
  // A traveller's kit, hung from the belt so it moves with the body: a satchel with its
  // flap on one hip and, on the other, the lantern with its cap.
  piece(
    Joint::Body,
    cuboid(0.1, 0.22, 0.26),
    [-0.25, 0.9, 0.02],
    Material::KitLeather,
  ),
  piece(
    Joint::Body,
    cuboid(0.11, 0.1, 0.28),
    [-0.25, 0.98, 0.02],
    Material::KitLeather,
  ),
  piece(
    Joint::Body,
    cuboid(0.09, 0.14, 0.09),
    [0.25, 0.86, 0.06],
    Material::LampGlass,
  ),
  Part {
    turn_y: PI / CAP_TURN_DIVISOR,
    ..piece(
      Joint::Body,
      Shape::Cone {
        radius: 0.075,
        height: 0.05,
        radial_segments: 4,
      },
      [0.25, 0.955, 0.06],
      Material::KitLeather,
    )
  },
];

/// The three parts of a two-part limb: `limb` in character.js. `length` is the length of
/// each half, from joint to joint, and `radius` the thickness of the upper one, both in
/// meters. The lower half is [`LOWER_TAPER`] as thick.
fn limb(
  joints: [Joint; 2],
  length: f64,
  radius: f64,
  materials: [Material; 2],
  end: Part,
) -> [Part; 3] {
  let [root, bend] = joints;
  let [upper, lower] = materials;
  // Each half is a capsule that runs half its own radius past the joint at either end,
  // so the two close over the joint between them: its middle is the half's length less
  // its own thickness.
  let half = |thickness: f64| Shape::Capsule {
    radius: thickness,
    middle: length - thickness,
    cap_segments: LIMB_CAP_SEGMENTS,
    radial_segments: LIMB_RADIAL_SEGMENTS,
  };
  let [x, y, z] = end.position;

  [
    piece(root, half(radius), [0.0, -length / HALVES, 0.0], upper),
    piece(
      bend,
      half(radius * LOWER_TAPER),
      [0.0, -length / HALVES, 0.0],
      lower,
    ),
    // `end.position.y += -length`: the hand or boot goes to the end of the lower half.
    Part {
      position: [x, y + -length, z],
      ..end
    },
  ]
}

/// The figure: its parts, each hung from one of [`super::joint::JOINTS`]. It stands on
/// y = 0 and faces +z; lengths are in meters.
#[derive(Debug, Clone, PartialEq)]
pub struct Figure {
  /// Every solid piece, in the order the browser version adds them.
  pub parts: Vec<Part>,
}

impl Figure {
  /// The traveller the player walks the world as.
  #[must_use]
  pub fn traveller() -> Self {
    let boot = |knee| {
      piece(
        knee,
        BOOT,
        [0.0, -END_DROP, BOOT_FORWARD],
        Material::Leather,
      )
    };
    let hand = |elbow| piece(elbow, HAND, [0.0, -END_DROP, 0.0], Material::Skin);
    let leg = |joints: [Joint; 2]| {
      limb(
        joints,
        LEG_HALF,
        LEG_RADIUS,
        [Material::Hose, Material::Hose],
        boot(joints[1]),
      )
    };
    let arm = |joints: [Joint; 2]| {
      limb(
        joints,
        ARM_HALF,
        ARM_RADIUS,
        [Material::Tunic, Material::Skin],
        hand(joints[1]),
      )
    };
    let mut parts = Vec::new();

    parts.extend(leg([Joint::Hip0, Joint::Knee0]));
    parts.extend(leg([Joint::Hip1, Joint::Knee1]));
    parts.extend(arm([Joint::Shoulder0, Joint::Elbow0]));
    parts.extend(arm([Joint::Shoulder1, Joint::Elbow1]));
    parts.extend(TRUNK);

    Self { parts }
  }
}
