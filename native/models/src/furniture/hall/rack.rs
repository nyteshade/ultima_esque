//! A rack of spears and shields.

use crate::math::{Frame, Vec3};
use crate::mesh::Shading;
use crate::shape::lathe;

use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, plain, wood_of};
use super::super::piece_extent::{RACK_DEPTH, RACK_HEIGHT, RACK_WIDTH};

/// Colour of a spear's ash shaft. Same value as the spears in
/// `renderer/interiors/furniture/rack.js`.
const ASH: [u8; 3] = [0x7a, 0x5c, 0x3c];

/// Colour of a spear's steel head. Same value as in rack.js.
const STEEL: [u8; 3] = [0xb9, 0xbc, 0xc2];

/// Colours of the two shields. Same values as in rack.js.
const SHIELDS: [[u8; 3]; 2] = [[0x6a, 0x2f, 0x3f], [0x2f, 0x4f, 0x6a]];

/// Side of the rack's two posts, in metres.
const POST: f64 = 0.07;

/// Height of the posts and of the rail the spears lean on, in metres. Same value as the
/// upper rail in rack.js.
const RAIL_HEIGHT: f64 = 1.5;

/// The rail's height and depth, in metres. Same values as in rack.js.
const RAIL: (f64, f64) = (0.1, 0.12);

/// The foot board's height and depth, in metres. Same values as in rack.js.
const FOOT_BOARD: (f64, f64) = (0.1, 0.3);

/// Where the five spears stand, in metres east of the middle. Same values as in rack.js.
const SPEARS: [f64; 5] = [-0.6, -0.3, 0.0, 0.3, 0.6];

/// Radius of a spear's shaft, in metres: an inch and a quarter of ash.
const SHAFT_RADIUS: f64 = 0.016;

/// Sides of a shaft up close.
const SHAFT_SIDES: usize = 6;

/// Length of a spear's head, in metres. Same value as in rack.js.
const HEAD: f64 = 0.26;

/// Half the width of a spear's head at its shoulders, in metres.
const HEAD_HALF_WIDTH: f64 = 0.035;

/// How thin a spear's head is beside its width: a flat leaf blade.
const HEAD_FLATNESS: f64 = 0.25;

/// Radius of a round shield, in metres. Same size as the 0.7 m shields in rack.js.
const SHIELD_RADIUS: f64 = 0.35;

/// Thickness of a shield's boards, in metres.
const SHIELD_THICKNESS: f64 = 0.03;

/// How far the shields lean back from upright, in radians. Same value as in rack.js.
const SHIELD_LEAN: f64 = 0.35;

/// Where the two shields stand, in metres east of the middle. Same values as in rack.js.
const SHIELDS_AT: [f64; 2] = [-0.45, 0.45];

/// Radius of a shield's iron boss, in metres.
const BOSS: f64 = 0.08;

/// Sides of a shield up close.
const SHIELD_SIDES: usize = 20;

/// A weapon rack with its back to the north: two posts, a rail and a foot board, five
/// spears leaning on the rail and two round shields leaning against its foot.
pub(in crate::furniture) fn rack(kit: &mut Kit) {
  if kit.is_stand_in() {
    kit.block(
      &dark_wood(),
      [RACK_WIDTH, RAIL_HEIGHT, RACK_DEPTH],
      Vec3::ZERO,
    );

    return;
  }

  let back = -RACK_DEPTH / 2.0;
  let post_z = back + POST / 2.0;
  let rail_z = back + POST + RAIL.1 / 2.0;

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [POST, RAIL_HEIGHT + RAIL.0, POST],
      Vec3::new(side * (RACK_WIDTH - POST) / 2.0, 0.0, post_z),
    );
  }

  kit.worn(
    &dark_wood(),
    [RACK_WIDTH, RAIL.0, RAIL.1],
    Vec3::new(0.0, RAIL_HEIGHT - RAIL.0 / 2.0, rail_z),
  );
  kit.worn(
    &dark_wood(),
    [RACK_WIDTH, FOOT_BOARD.0, FOOT_BOARD.1],
    Vec3::new(0.0, 0.0, back + FOOT_BOARD.1 / 2.0),
  );

  // Each spear stands on the foot board and leans back onto the rail.
  let butt_z = back + FOOT_BOARD.1 - SHAFT_RADIUS * 2.0;
  let rest_z = rail_z + RAIL.1 / 2.0 + SHAFT_RADIUS;
  let slope = (rest_z - butt_z) / (RAIL_HEIGHT - FOOT_BOARD.0);
  let tip_height = RACK_HEIGHT - FOOT_BOARD.0;
  let neck = tip_height - HEAD;

  for x in SPEARS {
    let at = |rise: f64| Vec3::new(x, FOOT_BOARD.0 + rise, butt_z + slope * rise);

    kit.rod(
      &wood_of(ASH),
      at(0.0),
      at(neck),
      (SHAFT_RADIUS, SHAFT_RADIUS * SHAFT_TAPER),
      SHAFT_SIDES,
    );

    if kit.shows(HEAD_HALF_WIDTH) {
      let blade = lathe(
        &[
          (SHAFT_RADIUS, 0.0),
          (HEAD_HALF_WIDTH, HEAD * HEAD_SHOULDER),
          (0.0, HEAD),
        ],
        BLADE_SIDES,
      )
      .bent(|point| Vec3::new(point.x, point.y, point.z * HEAD_FLATNESS))
      .placed(&Frame::along(
        (at(tip_height) - at(neck)).unit_or(Vec3::Y),
        at(neck),
      ));

      kit.solid(
        blade,
        &plain(STEEL).on(crate::mesh::Surface::Metal),
        Shading::Flat,
      );
    }
  }

  if !kit.shows(SHIELD_THICKNESS) {
    return;
  }

  for (at, x) in SHIELDS_AT.into_iter().enumerate() {
    // A shield's face is built looking up, then stood on its rim leaning back.
    let stand = Frame::IDENTITY
      .moved(Vec3::Z * -SHIELD_RADIUS)
      .turned_about(Vec3::X, std::f64::consts::FRAC_PI_2 - SHIELD_LEAN)
      .moved(Vec3::new(
        x,
        SHIELD_THICKNESS,
        RACK_DEPTH / 2.0 - SHIELD_THICKNESS * 2.0,
      ));
    let face = [
      (SHIELD_RADIUS, 0.0),
      (SHIELD_RADIUS, SHIELD_THICKNESS * SHIELD_DISH.1),
      (SHIELD_RADIUS * SHIELD_DISH.0, SHIELD_THICKNESS),
      (BOSS, SHIELD_THICKNESS),
    ];
    let boss = [
      (BOSS, SHIELD_THICKNESS),
      (BOSS * BOSS_DOME.0, SHIELD_THICKNESS + BOSS * BOSS_DOME.1),
      (0.0, SHIELD_THICKNESS + BOSS * BOSS_DOME.2),
    ];

    kit.within(&stand, |kit| {
      kit.turned(
        &plain(SHIELDS[at % SHIELDS.len()]),
        &face,
        SHIELD_SIDES,
        Vec3::ZERO,
      );
      kit.turned(&iron(), &boss, SHIELD_SIDES, Vec3::ZERO);
    });
  }
}

/// Sides of a spear head: four make a diamond section.
const BLADE_SIDES: usize = 4;

/// How much thinner a spear's shaft is under its head than at its butt.
const SHAFT_TAPER: f64 = 0.85;

/// How far up a spear's head its shoulders are, as a share of its length.
const HEAD_SHOULDER: f64 = 0.3;

/// How a shield's face is dished: the share of its radius where the face becomes flat,
/// and the share of its thickness its rim has.
const SHIELD_DISH: (f64, f64) = (0.5, 0.6);

/// The dome of a shield's boss: the share of its radius at its shoulder, the height of
/// the shoulder and the height of its crown, in radii.
const BOSS_DOME: (f64, f64, f64) = (0.7, 0.5, 0.7);
