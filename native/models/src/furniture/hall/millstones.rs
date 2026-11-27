//! A pair of millstones in their casing, with the hopper over them.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::{Lattice, lathe, prism};

use super::super::kit::Kit;
use super::super::palette::{dark_wood, linen, stone, wood};
use super::super::piece_extent::{MILLSTONES_HEIGHT, MILLSTONES_RADIUS};

/// Height of the timber frame the stones are bedded on, in metres: the hurst.
const HURST: f64 = 0.35;

/// Side of the hurst's timbers, in metres: heavy eight-inch oak, to carry a ton of
/// stone.
const BEAM: f64 = 0.2;

/// Radius of the wooden casing round the stones, in metres: the tun.
const TUN_RADIUS: f64 = MILLSTONES_RADIUS - 0.03;

/// Height of the tun, in metres: bedstone and runner are each about a foot thick, less
/// what shows above.
const TUN_HEIGHT: f64 = 0.45;

/// Thickness of the tun's staves, in metres.
const TUN_WALL: f64 = 0.04;

/// Sides of the tun and the stones up close.
const SIDES: usize = 24;

/// Radius of the stones, in metres: a 1.3 m pair.
const STONE_RADIUS: f64 = 0.65;

/// How far below the tun's rim the runner stone's top lies, in metres.
const STONE_BELOW_RIM: f64 = 0.05;

/// Radius of the eye in the runner stone that the grain falls into, in metres.
const EYE: f64 = 0.1;

/// Side of the posts of the frame that carries the hopper (the horse), in metres.
const HORSE_POST: f64 = 0.06;

/// How far from the middle the horse's posts stand, in metres: on the tun's rim, clear
/// of the turning stone.
const HORSE_REACH: f64 = 0.49;

/// Height of the hopper's mouth below the top of the whole, in metres.
const HOPPER_DEPTH: f64 = 0.45;

/// Half the hopper's width at its top, in metres.
const HOPPER_TOP: f64 = 0.4;

/// Half the hopper's width at its spout, in metres.
const HOPPER_SPOUT: f64 = 0.08;

/// Thickness of the hopper's boards, in metres.
const HOPPER_WALL: f64 = 0.02;

/// The meal bin that stands at the front corner: width, height and depth, in metres.
const BIN: [f64; 3] = [0.36, 0.3, 0.3];

/// Thickness of the bin's boards, in metres.
const BIN_WALL: f64 = 0.02;

/// The meal spout from the tun down to the bin: its side, in metres.
const SPOUT: f64 = 0.1;

/// A pair of millstones: a timber hurst, a round wooden tun with the runner stone showing
/// in it, a hopper on its horse above, and a spout down to a bin of meal.
pub(in crate::furniture) fn millstones(kit: &mut Kit) {
  if kit.is_stand_in() {
    kit.block(
      &wood(),
      [
        MILLSTONES_RADIUS * 2.0,
        HURST + TUN_HEIGHT,
        MILLSTONES_RADIUS * 2.0,
      ],
      Vec3::ZERO,
    );

    return;
  }

  let half = MILLSTONES_RADIUS;
  let rim = HURST + TUN_HEIGHT;

  // The hurst: four posts and a ring of beams on them.
  for x in [-1.0, 1.0] {
    for z in [-1.0, 1.0] {
      kit.worn(
        &dark_wood(),
        [BEAM, HURST - BEAM, BEAM],
        Vec3::new(x * (half - BEAM / 2.0), 0.0, z * (half - BEAM / 2.0)),
      );
    }

    kit.worn(
      &dark_wood(),
      [BEAM, BEAM, half * 2.0],
      Vec3::new(x * (half - BEAM / 2.0), HURST - BEAM, 0.0),
    );
    kit.worn(
      &dark_wood(),
      [half * 2.0 - BEAM * 2.0, BEAM, BEAM],
      Vec3::new(0.0, HURST - BEAM, x * (half - BEAM / 2.0)),
    );
  }

  let tun = [
    (TUN_RADIUS, HURST),
    (TUN_RADIUS, rim),
    (TUN_RADIUS - TUN_WALL, rim),
    (TUN_RADIUS - TUN_WALL, rim - STONE_BELOW_RIM),
    (0.0, rim - STONE_BELOW_RIM),
  ];
  let runner = [
    (STONE_RADIUS, rim - STONE_BELOW_RIM),
    (STONE_RADIUS, rim - STONE_BELOW_RIM * STONE_SHOULDER),
    (EYE * EYE_COLLAR, rim),
    (EYE, rim),
    (EYE, rim - STONE_BELOW_RIM),
  ];

  // The tun is coopered of upright staves: its grain runs up.
  kit.solid(
    lathe(&tun, kit.round_sides(SIDES, TUN_RADIUS)),
    &kit.grained(&wood(), Vec3::Y),
    Shading::Flat,
  );
  kit.turned(&stone(), &runner, SIDES, Vec3::ZERO);

  let top = MILLSTONES_HEIGHT;
  let mouth = top - HOPPER_DEPTH;

  let rail = top - HOPPER_DEPTH * RAIL_DROP;
  let hopper_half = HOPPER_SPOUT + (HOPPER_TOP - HOPPER_SPOUT) * (1.0 - RAIL_DROP);

  for x in [-1.0, 1.0] {
    for z in [-1.0, 1.0] {
      kit.worn(
        &dark_wood(),
        [HORSE_POST, rail - rim, HORSE_POST],
        Vec3::new(x * HORSE_REACH, rim, z * HORSE_REACH),
      );
    }

    // Two rails join the posts front to back; two more cross between them, close
    // against the hopper's sides, and carry it.
    kit.worn(
      &dark_wood(),
      [HORSE_POST, HORSE_POST, HORSE_REACH * 2.0 + HORSE_POST],
      Vec3::new(x * HORSE_REACH, rail - HORSE_POST, 0.0),
    );
    kit.worn(
      &dark_wood(),
      [HORSE_REACH * 2.0 - HORSE_POST, HORSE_POST, HORSE_POST],
      Vec3::new(0.0, rail - HORSE_POST, x * (hopper_half + HORSE_POST / 2.0)),
    );
  }

  // The hopper: a square funnel with real sides and a hollow, grain lying in it. A
  // four-sided lathe has its corners on the axes, so it is turned square to the frame.
  let corner = std::f64::consts::SQRT_2;
  let square = crate::math::Frame::IDENTITY.turned_y(std::f64::consts::FRAC_PI_4);
  let inner_spout = (HOPPER_SPOUT - HOPPER_WALL).max(HOPPER_WALL);
  let funnel = [
    (HOPPER_SPOUT * corner, mouth),
    (HOPPER_TOP * corner, top),
    ((HOPPER_TOP - HOPPER_WALL) * corner, top),
    (inner_spout * corner, mouth + HOPPER_WALL),
    (0.0, mouth + HOPPER_WALL),
  ];
  let grain_half = inner_spout + (HOPPER_TOP - HOPPER_WALL - inner_spout) * GRAIN_LEVEL;
  let grain_top = mouth + HOPPER_WALL + (HOPPER_DEPTH - HOPPER_WALL) * GRAIN_LEVEL;
  let grain = [
    (inner_spout * corner, mouth + HOPPER_WALL),
    (grain_half * corner, grain_top),
  ];

  // The hopper's boards run down its sloping sides, from its mouth to its spout.
  kit.solid(
    lathe(&funnel, HOPPER_SIDES).placed(&square),
    &kit.grained(&wood(), Vec3::Y),
    Shading::Flat,
  );
  kit.solid(
    lathe(&grain, HOPPER_SIDES).placed(&square),
    &linen().toned(GRAIN_TONE),
    Shading::Flat,
  );

  if kit.shows(SPOUT) {
    // The shoe that shakes grain from the hopper into the eye.
    kit.block(
      &wood(),
      [SPOUT, HOPPER_WALL * 2.0, HOPPER_SPOUT * SHOE_LENGTH],
      Vec3::new(0.0, mouth - HOPPER_WALL * SHOE_LENGTH, 0.0),
    );
    meal_bin(kit, half);
  }
}

/// How far below the hopper's rim the horse's rails run, as a share of the hopper's
/// depth.
const RAIL_DROP: f64 = 0.3;

/// How full of grain the hopper is, as a share of its depth.
const GRAIN_LEVEL: f64 = 0.7;

/// Sides of the hopper: a square funnel.
const HOPPER_SIDES: usize = 4;

/// How dark the grain in the hopper is beside clean linen: wheat is a dull gold.
const GRAIN_TONE: f64 = 0.75;

/// The spout from the tun and the open bin of meal under it, at the front corner of the
/// hurst where the round tun leaves room.
fn meal_bin(kit: &mut Kit, half: f64) {
  let (x, z) = (half - BIN[0] / 2.0, half - BIN[2] / 2.0);
  let (west, east, north, south) = (
    x - BIN[0] / 2.0,
    x + BIN[0] / 2.0,
    z - BIN[2] / 2.0,
    z + BIN[2] / 2.0,
  );
  let foot = HURST;
  let mut boards = Lattice::new(
    &[west, west + BIN_WALL, east - BIN_WALL, east],
    &[foot, foot + BIN_WALL, foot + BIN[1]],
    &[north, north + BIN_WALL, south - BIN_WALL, south],
  );

  boards.fill((west, east), (foot, foot + BIN[1]), (north, south));
  boards.cut(
    (west + BIN_WALL, east - BIN_WALL),
    (foot + BIN_WALL, foot + BIN[1]),
    (north + BIN_WALL, south - BIN_WALL),
  );
  // The bin's boards run along its longest side.
  let long_way = if BIN[0] >= BIN[2] { Vec3::X } else { Vec3::Z };

  kit.solid(
    boards.skin(Vec3::new).shape_of(|_| true),
    &kit.grained(&wood(), long_way),
    Shading::Flat,
  );
  kit.block(
    &linen(),
    [
      BIN[0] - BIN_WALL * 2.0,
      BIN[1] * MEAL_SHARE,
      BIN[2] - BIN_WALL * 2.0,
    ],
    Vec3::new(x, foot + BIN_WALL, z),
  );

  // The spout slopes from the tun's side down into the bin.
  let from = Vec3::new(
    x * SPOUT_FROM,
    foot + TUN_HEIGHT * SPOUT_HEIGHT,
    z * SPOUT_FROM,
  );
  let to = Vec3::new(x, foot + BIN[1], z);
  let square = [
    (-SPOUT / 2.0, -SPOUT / 2.0),
    (SPOUT / 2.0, -SPOUT / 2.0),
    (SPOUT / 2.0, SPOUT / 2.0),
    (-SPOUT / 2.0, SPOUT / 2.0),
  ];

  kit.solid(
    prism(&square, from, to, Vec3::Y),
    &kit.grained(&dark_wood(), to - from),
    Shading::Flat,
  );
}

/// How full of meal the bin is, as a share of its height.
const MEAL_SHARE: f64 = 0.6;

/// Where the spout leaves the tun, as a share of the way from the middle to the bin.
const SPOUT_FROM: f64 = 0.82;

/// How far up the tun the spout leaves it, as a share of the tun's height.
const SPOUT_HEIGHT: f64 = 0.75;

/// How far below the rim the runner stone's edge lies, as a share of the depth its
/// middle lies at: the stone is dressed a little higher toward its eye.
const STONE_SHOULDER: f64 = 0.4;

/// How much wider than the eye the raised collar round it is.
const EYE_COLLAR: f64 = 1.6;

/// How long the shoe under the hopper is, in widths of the hopper's spout, and how far
/// below the spout it hangs, in thicknesses of the hopper's boards.
const SHOE_LENGTH: f64 = 3.0;
