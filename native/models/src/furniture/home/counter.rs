//! A shop or tavern counter.

use std::f64::consts::FRAC_PI_2;

use crate::math::{Frame, Vec3};
use crate::model::MarkerKind;
use crate::number::{nearest, real};

use super::super::kit::Kit;
use super::super::palette::{dark_wood, plain, wood};
use super::super::piece::Piece;
use super::super::piece_extent::{COUNTER_DEPTH, COUNTER_HEIGHT};
use super::barrel::barrel;
use super::tableware::mug;

/// Thickness of the counter's top, in metres: a two-inch slab.
const TOP: f64 = 0.06;

/// How far the top overhangs the front of the carcass, in metres: room for knees and a
/// lip to lean on.
const OVERHANG: f64 = 0.08;

/// Height of the recessed kick board at the foot of the front, in metres.
const KICK: f64 = 0.1;

/// Thickness of the front's frame of stiles and rails, standing proud of its panels, in
/// metres.
const FRAME: f64 = 0.02;

/// Width of a stile or a rail of the front, in metres.
const STILE: f64 = 0.08;

/// How wide each panel of the front is, about, in metres.
const PANEL: f64 = 0.7;

/// How far behind the counter's north edge the keeper stands, in metres: an arm's
/// length from the top.
const KEEPER_REACH: f64 = 0.45;

/// How large the keg on the counter is beside a full barrel: a firkin, a ninth of a
/// barrique's volume, is under half its size each way.
const KEG_SCALE: f64 = 0.36;

/// Colours of the mugs, pewter and wood by turns. Same values as the mugs in
/// `renderer/interiors/furniture/counter.js`.
const MUGS: [[u8; 3]; 2] = [[0x8a, 0x83, 0x78], [0x6b, 0x4a, 0x2e]];

/// Where the mugs stand along the counter, as shares of its length. Same values as in
/// counter.js.
const MUGS_AT: [f64; 4] = [-0.36, -0.1, 0.22, 0.4];

/// Where the keg lies along the counter, as a share of its length: at the keeper's
/// left hand, clear of the mugs.
const KEG_AT: f64 = 0.06;

/// A counter `width` metres long with its top at [`COUNTER_HEIGHT`], panelled on the
/// customers' side (south), open to the keeper on the north, with mugs and a keg on it.
pub(in crate::furniture) fn counter(kit: &mut Kit, piece: &Piece, width: f64) {
  kit.mark(
    MarkerKind::Post,
    Vec3::new(0.0, 0.0, -COUNTER_DEPTH / 2.0 - KEEPER_REACH),
  );

  if kit.is_stand_in() {
    kit.block(
      &dark_wood(),
      [width, COUNTER_HEIGHT, COUNTER_DEPTH],
      Vec3::ZERO,
    );

    return;
  }

  let under = COUNTER_HEIGHT - TOP;
  let carcass_depth = COUNTER_DEPTH - OVERHANG - FRAME;
  let carcass_z = -COUNTER_DEPTH / 2.0 + carcass_depth / 2.0;
  let face = -COUNTER_DEPTH / 2.0 + carcass_depth;

  kit.block(
    &dark_wood(),
    [width - FRAME * 2.0, under - KICK, carcass_depth],
    Vec3::new(0.0, KICK, carcass_z),
  );
  kit.block(
    &dark_wood().toned(KICK_TONE),
    [width - STILE, KICK, carcass_depth - FRAME * 2.0],
    Vec3::new(0.0, 0.0, carcass_z),
  );
  kit.worn(
    &wood(),
    [width, TOP, COUNTER_DEPTH],
    Vec3::new(0.0, under, 0.0),
  );

  if kit.shows(FRAME) {
    let panels = nearest(width / PANEL).max(1);
    let pitch = (width - STILE) / real(panels);
    let frame_z = face + FRAME / 2.0;

    for at in 0..=panels {
      let x = -width / 2.0 + STILE / 2.0 + pitch * real(at);

      kit.block(
        &wood(),
        [STILE, under - KICK, FRAME],
        Vec3::new(x, KICK, frame_z),
      );
    }

    for y in [KICK, under - STILE] {
      kit.block(
        &wood(),
        [width - STILE, STILE, FRAME],
        Vec3::new(0.0, y, frame_z),
      );
    }
  }

  if kit.shows(MUG_SIZE) {
    for (at, share) in MUGS_AT.into_iter().enumerate() {
      let z = MUGS_Z[at % MUGS_Z.len()];

      kit.within(
        &Frame::at(Vec3::new(share * width, COUNTER_HEIGHT, z)),
        |kit| {
          mug(kit, &plain(MUGS[at % MUGS.len()]));
        },
      );
    }

    // A keg on its side, bung up, its head toward the keeper.
    let keg = Frame::IDENTITY
      .scaled(Vec3::new(KEG_SCALE, KEG_SCALE, KEG_SCALE))
      .moved(Vec3::Y * (-super::super::piece_extent::BARREL_HEIGHT * KEG_SCALE / 2.0))
      .turned_about(Vec3::X, -FRAC_PI_2)
      .moved(Vec3::new(
        KEG_AT * width,
        COUNTER_HEIGHT + super::super::piece_extent::BARREL_RADIUS * KEG_SCALE + CRADLE,
        KEG_Z,
      ));

    kit.within(&keg, |kit| barrel(kit, piece));

    for z in CRADLES_Z {
      kit.block(
        &dark_wood(),
        [
          super::super::piece_extent::BARREL_RADIUS * KEG_SCALE * CRADLE_SPAN,
          CRADLE * CRADLE_SPAN,
          CRADLE,
        ],
        Vec3::new(KEG_AT * width, COUNTER_HEIGHT, z),
      );
    }
  }
}

/// How much darker the recessed kick board is than the front: it is always in shadow.
const KICK_TONE: f64 = 0.7;

/// The size of a mug, in metres, for deciding whether the things on the counter are
/// near enough to be worth building.
const MUG_SIZE: f64 = 0.1;

/// Height of the cradle the keg lies in, in metres.
const CRADLE: f64 = 0.03;

/// Where the mugs stand across the counter, by turns, in metres south of its middle.
/// Same values as in counter.js.
const MUGS_Z: [f64; 2] = [0.12, -0.1];

/// Where the keg's middle lies across the counter, in metres south of its middle:
/// toward the keeper.
const KEG_Z: f64 = -0.08;

/// Where the two cradle boards under the keg stand, in metres south of the counter's
/// middle: under the keg's two quarter hoops.
const CRADLES_Z: [f64; 2] = [-0.2, 0.04];

/// How much wider than the keg's radius, and taller than the gap under it, a cradle
/// board is: it cups the keg's sides.
const CRADLE_SPAN: f64 = 1.6;
