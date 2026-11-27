//! A rowing boat: a clinker-built skiff with its thwarts and oars.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::{real, whole};
use crate::shape::{Station, prism, sweep, tube};

use super::kit::{Kit, THIN_SIDES};
use super::palette::{DARK_TIMBER, TIMBER};

/// Length of the boat, in metres: a 13-foot skiff, which two can row and four sit in.
/// The capsule in `renderer/models/harbour.js` was 3.8 m.
const LENGTH: f64 = 4.0;

/// Half the boat's beam at its widest, in metres. harbour.js has 0.62.
const HALF_BEAM: f64 = 0.65;

/// Depth of the hull amidships, keel to gunwale, in metres.
const DEPTH: f64 = 0.5;

/// Thickness of the planking, in metres: inch-thick cut, less a plane's worth.
const PLANKING: f64 = 0.022;

/// How many strakes (planks) each side of the hull is built from.
const STRAKES: usize = 5;

/// How far each strake stands proud of the one below it where they overlap, in metres:
/// the land of a clinker hull, half a plank's thickness and more.
const LAND: f64 = 0.014;

/// How far each strake's lower edge hangs below the joint, over the strake under it,
/// in metres.
const LAP: f64 = 0.02;

/// How many frames the hull is drawn through along its length, up close.
const FRAMES: usize = 18;

/// The fewest frames the hull is ever drawn through: enough to show both ends rising.
const FEWEST_FRAMES: usize = 9;

/// The hull's size at the very stern, as a share of amidships: a wide transom.
const STERN_SHARE: f64 = 0.6;

/// The hull's size just short of the stem, as a share of amidships. At the stem itself
/// the planking closes to a point, as it does on the stem post.
const STEM_SHARE: f64 = 0.14;

/// How much higher the gunwale is at the ends than amidships, in metres: the sheer.
const SHEER: f64 = 0.12;

/// How deep the boat floats, in metres: the keel's depth under the water with nobody
/// aboard.
const DRAUGHT: f64 = 0.14;

/// Where the three thwarts sit, as shares of half the length from amidships (-1 the
/// stern, 1 the stem).
const THWARTS: [f64; 3] = [-0.62, -0.05, 0.5];

/// Width fore and aft and thickness of a thwart, in metres: a 9-inch board.
const THWART: (f64, f64) = (0.22, 0.03);

/// How high in the hull a thwart sits, as a share of the depth there.
const THWART_HEIGHT: f64 = 0.62;

/// Length of an oar, in metres: 8 feet, twice the beam, the usual rule for a skiff.
const OAR_LENGTH: f64 = 2.4;

/// Radius of an oar's loom, in metres.
const OAR_RADIUS: f64 = 0.022;

/// Length, width and thickness of an oar's blade, in metres.
const BLADE: (f64, f64, f64) = (0.6, 0.13, 0.016);

/// How far each side of the middle the shipped oars lie, in metres.
const OAR_ASIDE: f64 = 0.2;

/// Colour of the hull. Same value as in harbour.js.
const HULL: [u8; 3] = [0x6a, 0x4a, 0x2e];

/// A point of the hull's outer skin amidships, a share of the way from keel (0) to
/// gunwale (1), on the +x side: (aside, up) in metres, and the direction out of it.
fn skin(share: f64) -> ((f64, f64), (f64, f64)) {
  let angle = FRAC_PI_2 * share;

  (
    (HALF_BEAM * angle.sin(), DEPTH * (1.0 - angle.cos())),
    (angle.sin(), -angle.cos()),
  )
}

/// The hull's cross-section amidships: the lapped strakes outside and the smooth
/// planking inside, an open U `PLANKING` thick.
fn section(strakes: usize) -> Vec<(f64, f64)> {
  let mut outer = vec![skin(0.0).0];
  let mut inner = Vec::new();

  for strake in 1..=strakes {
    let ((x, y), (nx, ny)) = skin(real(strake) / real(strakes));

    outer.push((x, y));
    inner.push((x - nx * PLANKING, y - ny * PLANKING));

    if strake < strakes {
      // The upper strake's lower edge hangs a little below the joint, over the lower
      // strake: -ny and nx are the direction along the skin toward the gunwale.
      outer.push((x + nx * LAND + ny * LAP, y + ny * LAND - nx * LAP));
    }
  }

  let mirrored = |points: &[(f64, f64)]| -> Vec<(f64, f64)> {
    points.iter().rev().map(|&(x, y)| (-x, y)).collect()
  };
  let mut outline = outer.clone();

  // Up the outside to starboard, down the inside, across the keel, up the inside to
  // port and down the outside again.
  outline.extend(inner.iter().rev());
  outline.push((0.0, PLANKING));
  outline.extend(mirrored(&inner).into_iter().rev());
  outline.extend(mirrored(&outer[1..]));
  outline
}

/// The hull's size at a place along its length (-1 the stern, 1 the stem), as a share
/// of amidships.
fn fullness(along: f64) -> f64 {
  let end = if along < 0.0 { STERN_SHARE } else { STEM_SHARE };

  end + (1.0 - end) * (1.0 - along * along).max(0.0).sqrt()
}

/// How far the keel has risen at a place along the hull, in metres: the hull grows
/// shallower toward its ends and the gunwale sweeps up.
fn rise(along: f64) -> f64 {
  DEPTH * (1.0 - fullness(along)) + SHEER * along * along - DRAUGHT
}

/// How much wider than the hull its stand-in on the horizon is drawn.
const HORIZON_BEAM: f64 = 1.15;

/// The fewest strakes a side the hull is ever drawn with.
const FEWEST_STRAKES: usize = 3;

/// Width and depth of the keel, in metres: 2 in by 3 in of oak.
const KEEL: (f64, f64) = (0.05, 0.07);

/// Radius of the gunwale's rubbing strake, in metres.
const GUNWALE: f64 = 0.02;

/// How far apart the ribs are, in metres: 7 in, as a clinker dinghy's steamed timbers
/// are spaced, and half the thickness of one.
const RIB_APART: f64 = 0.18;

/// Half the thickness of a rib, in metres.
const RIB: f64 = 0.009;

/// How many pieces each half of a rib is bent in.
const RIB_PIECES: usize = 5;

/// The thole pins: their radius and height, how far aft of the middle thwart the
/// first of each pair stands, and how far apart a pair's two pins are, in metres.
const THOLE: (f64, f64, f64, f64) = (0.012, 0.11, 0.25, 0.09);

/// Builds the boat, floating at y = 0 with its stem to the south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let hull = Paint::new(HULL, Surface::Wood);
  let timber = Paint::new(TIMBER, Surface::Wood);
  let station = |along: f64| Station {
    at: Vec3::new(0.0, rise(along), along * LENGTH / 2.0),
    scale: fullness(along),
  };

  kit.collide(Collider {
    base: -DRAUGHT,
    ..Collider::rect(0.0, 0.0, HALF_BEAM, LENGTH / 2.0, DEPTH)
  });

  if kit.is_horizon() {
    // The hull's plan, carried up through its depth: square at the stern, full
    // amidships, drawn to the stem.
    // A sixth wider than the hull, for the oars and the gunwales it leaves out.
    let half = HALF_BEAM * HORIZON_BEAM;
    let (stern, stem) = (half * (STERN_SHARE + 0.2), half * (STEM_SHARE + 0.25));
    let plan = [
      (-stern, -LENGTH / 2.0),
      (stern, -LENGTH / 2.0),
      (half, -LENGTH / 8.0),
      (stem, LENGTH / 2.0),
      (-stem, LENGTH / 2.0),
      (-half, -LENGTH / 8.0),
    ];

    kit.add(
      &prism(
        &plan,
        Vec3::Y * -DRAUGHT,
        Vec3::Y * (DEPTH - DRAUGHT),
        -Vec3::Z,
      ),
      &hull,
      Shading::Flat,
    );

    return kit.finish();
  }

  let frames = detail.bands(FRAMES).max(FEWEST_FRAMES);
  // Never fewer than three strakes a side: fewer would cut the bilge's curve off.
  let strakes = detail.bands(STRAKES).max(FEWEST_STRAKES);
  let mut stations: Vec<Station> = (0..=frames)
    .map(|frame| station(real(frame) / real(frames) * 2.0 - 1.0))
    .collect();

  if let Some(stem) = stations.last_mut() {
    stem.scale = 0.0;
  }

  kit.add(
    &sweep(&section(strakes), &stations, Vec3::Y, false),
    &hull,
    Shading::Soft,
  );

  // The transom: the stern's section filled in, a plank thick.
  let stern = station(-1.0);
  let board: Vec<(f64, f64)> = (0..=strakes * 2)
    .map(|at| {
      let share = real(at.abs_diff(strakes)) / real(strakes);
      let ((x, y), _) = skin(share);

      (
        if at < strakes { -x } else { x } * stern.scale,
        y * stern.scale,
      )
    })
    .collect();

  // The board stands square to the hull's own run there, as the hull's end does.
  let run = stations
    .get(1)
    .map_or(Vec3::Z, |next| (next.at - stern.at).unit_or(Vec3::Z));

  kit.add(
    &prism(&board, stern.at, stern.at + run * PLANKING, Vec3::Y),
    &hull,
    Shading::Flat,
  );

  // The keel, proud of the garboards, and the stem post it rises into.
  let keel = |along: f64| station(along).at - Vec3::Y * (KEEL.1 / 2.0);
  let pieces = detail.bands(FRAMES / 2).max(2);

  for piece in 0..pieces {
    let (from, to) = (
      real(piece) / real(pieces) * 2.0 - 1.0,
      real(piece + 1) / real(pieces) * 2.0 - 1.0,
    );

    kit.beam(keel(from), keel(to), KEEL.0, KEEL.1, &timber);
  }

  // The gunwales: a rubbing strake along each sheer.
  let sheer = |along: f64, side: f64| {
    let here = station(along);
    let ((x, y), _) = skin(1.0);

    here.at + Vec3::new(side * x * here.scale, y * here.scale, 0.0)
  };

  for side in [-1.0, 1.0] {
    let path: Vec<(Vec3, f64)> = (0..=frames)
      .map(|frame| (sheer(real(frame) / real(frames) * 2.0 - 1.0, side), GUNWALE))
      .collect();

    kit.add(
      &tube(&path, kit.sides(THIN_SIDES).max(5)),
      &timber,
      Shading::Soft,
    );
  }

  if kit.is_near() {
    // The ribs: steamed timbers bent round the inside of the planking, a hand apart
    // for each strake's width; and two pairs of thole pins for the oars.
    let ribs = whole(LENGTH * 0.8 / RIB_APART);

    for rib in 0..ribs {
      let along = (real(rib) + 0.5) / real(ribs) * 1.6 - 0.85;
      let here = station(along);
      let path: Vec<(Vec3, f64)> = (0..=RIB_PIECES * 2)
        .map(|piece| {
          let share = real(piece.abs_diff(RIB_PIECES)) / real(RIB_PIECES);
          let side = if piece < RIB_PIECES { -1.0 } else { 1.0 };
          let ((x, y), (nx, ny)) = skin(share);
          let inset = PLANKING + RIB;

          (
            here.at + Vec3::new(side * (x - nx * inset), y - ny * inset, 0.0) * here.scale,
            RIB,
          )
        })
        .collect();

      kit.add(&tube(&path, 4), &timber, Shading::Soft);
    }

    for along in [THWARTS[1] + THOLE.2, THWARTS[1] + THOLE.2 + THOLE.3] {
      for side in [-1.0, 1.0] {
        let foot = sheer(along * 2.0 / LENGTH, side);

        kit.rod(
          (foot, THOLE.0),
          (foot + Vec3::Y * THOLE.1, THOLE.0),
          THIN_SIDES,
          &timber,
        );
      }
    }
  }

  for along in THWARTS {
    let (here, share) = (station(along), THWART_HEIGHT);
    let ((x, y), _) = skin(share);
    let size = [(x - PLANKING) * 2.0 * here.scale, THWART.1, THWART.0];

    kit.boxed(size, here.at + Vec3::Y * (y * here.scale), &timber);
  }

  // The oars are drawn at every level: thin, but as long as half the boat.
  {
    let dark = Paint::new(DARK_TIMBER, Surface::Wood);
    let rest = station(THWARTS[1]).at.y + skin(THWART_HEIGHT).0.1 + THWART.1 + OAR_RADIUS;

    for side in [-1.0, 1.0] {
      let grip = Vec3::new(side * OAR_ASIDE, rest, -OAR_LENGTH / 2.0);
      let neck = grip + Vec3::Z * (OAR_LENGTH - BLADE.0);

      kit.rod((grip, OAR_RADIUS), (neck, OAR_RADIUS), THIN_SIDES, &dark);
      kit.boxed(
        [BLADE.1, BLADE.2, BLADE.0],
        neck + Vec3::Z * (BLADE.0 / 2.0),
        &dark,
      );
    }
  }

  kit.finish()
}
