//! A shop or tavern counter: a framed and panelled front under a plank top, open to the
//! keeper behind, with what is sold standing on it.

use std::f64::consts::FRAC_PI_2;

use crate::math::{Frame, Vec3};
use crate::model::MarkerKind;
use crate::number::{nearest, real};

use super::super::across::Across;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, earthenware, mixed, pale_wood, wood};
use super::super::piece::Piece;
use super::super::piece_extent::{BARREL_HEIGHT, BARREL_RADIUS, COUNTER_DEPTH, COUNTER_HEIGHT};
use super::super::wares::{LOAF, bowl, cheese, jug, knife, loaf, mug};
use super::barrel::barrel;

/// Thickness of the counter's top, in metres: two-inch oak, to take a dropped cask.
const TOP: f64 = 0.05;

/// Width of one plank of the top, in metres: eight-inch boards.
const PLANK: f64 = 0.2;

/// How far the top overhangs the front of the carcass, in metres: room for knees and a
/// lip to lean on.
const OVERHANG: f64 = 0.08;

/// How far the top overhangs each end, in metres: a thumb's width.
const END_OVERHANG: f64 = 0.02;

/// Height of the recessed kick board at the foot of the front, in metres: four inches.
const KICK: f64 = 0.1;

/// How far the kick board is set back from the front's frame, in metres: toe room.
const KICK_BACK: f64 = 0.05;

/// Thickness of the front's frame of stiles and rails, in metres: inch-and-a-quarter
/// stuff.
const FRAME: f64 = 0.032;

/// Width of a stile or a rail of the front, in metres: three and a half inches.
const STILE: f64 = 0.09;

/// How wide each panel of the front is, about, in metres.
const PANEL: f64 = 0.7;

/// How far a panel lies behind the face of its frame, in metres: half an inch.
const SUNK: f64 = 0.013;

/// How wide the margin is between a panel's raised field and its frame, in metres: the
/// bevel a panel-raising plane cuts, an inch and a half.
const BEVEL: f64 = 0.04;

/// How far a panel's raised field stands forward of its margin, in metres.
const RAISED: f64 = 0.007;

/// Thickness of the carcass's boards (ends, shelves, the panels' backing), in metres.
const BOARD: f64 = 0.025;

/// Radius of the pegs that pin each tenon, in metres: three-eighths oak pins.
const PEG: f64 = 0.005;

/// How far a peg's head stands proud of the frame, in metres.
const PEG_PROUD: f64 = 0.002;

/// Sides of a peg's head.
const PEG_SIDES: usize = 6;

/// Height of the keeper's shelf under the top, in metres: half way up, where a hand
/// falls.
const SHELF: f64 = 0.5;

/// How far behind the counter's north edge the keeper stands, in metres: an arm's
/// length from the top.
const KEEPER_REACH: f64 = 0.45;

/// How large the keg on the counter is beside a full barrel: a firkin, a ninth of a
/// barrique's volume, is under half its size each way.
const KEG_SCALE: f64 = 0.36;

/// Where things stand along the counter, as shares of its length from its middle: the
/// keg at the keeper's left hand, and the rest spread as they are put down.
const KEG_AT: f64 = 0.06;

/// See [`KEG_AT`]: the three mugs.
const MUGS_AT: [f64; 3] = [-0.36, -0.3, 0.22];

/// See [`KEG_AT`]: the jug.
const JUG_AT: f64 = -0.2;

/// See [`KEG_AT`]: the bread board with its loaf and knife.
const BREAD_AT: f64 = 0.36;

/// See [`KEG_AT`]: the wheel of cheese.
const CHEESE_AT: f64 = -0.07;

/// See [`KEG_AT`]: the stack of bowls.
const BOWLS_AT: f64 = 0.17;

/// The bread board: its length, thickness and width, in metres. A scrubbed sycamore
/// board big enough for a loaf and the knife beside it.
const BREAD_BOARD: [f64; 3] = [0.4, 0.018, 0.24];

/// How many bowls are stacked on the counter, and how far each stands above the one it
/// nests in, in metres.
const BOWLS: (usize, f64) = (4, 0.022);

/// A counter `width` metres long with its top at [`COUNTER_HEIGHT`], panelled on the
/// customers' side (south), open to the keeper on the north, with a keg, mugs, a jug,
/// bread, cheese and bowls on it.
pub(in crate::furniture) fn counter(kit: &mut Kit, piece: &Piece, width: f64) {
  kit.mark(
    MarkerKind::Post,
    Vec3::new(0.0, 0.0, -COUNTER_DEPTH / 2.0 - KEEPER_REACH),
  );

  let under = COUNTER_HEIGHT - TOP;
  let body = width - END_OVERHANG * 2.0;
  let panels = nearest(body / PANEL).max(1);
  // The share of the front its frame covers, for the one colour the two mix to.
  let stiles = STILE * real(panels + 1) / body;
  let rails = STILE * 2.0 / (under - KICK);
  let front_mix = mixed(&dark_wood(), &wood(), stiles + rails * (1.0 - stiles));

  if kit.is_stand_in() {
    kit.block(
      &front_mix,
      [width, COUNTER_HEIGHT, COUNTER_DEPTH],
      Vec3::ZERO,
    );

    return;
  }

  let north = -COUNTER_DEPTH / 2.0;
  let face = COUNTER_DEPTH / 2.0 - OVERHANG;
  let carcass_depth = face - north;
  let carcass_z = (face + north) / 2.0;

  kit.planks(
    &wood(),
    [width, TOP, COUNTER_DEPTH],
    Vec3::Y * under,
    Across::Z,
    PLANK,
  );
  front(kit, body, under, face, &front_mix);

  // The two ends, boarded upright, and the kick board set back between them.
  for side in [-1.0, 1.0] {
    kit.planks(
      &dark_wood(),
      [BOARD, under, carcass_depth - FRAME],
      Vec3::new(side * (body - BOARD) / 2.0, 0.0, carcass_z - FRAME / 2.0),
      Across::Z,
      PLANK,
    );
  }

  kit.block(
    &dark_wood().toned(KICK_TONE),
    [body - BOARD * 2.0, KICK, BOARD],
    Vec3::new(0.0, 0.0, face - KICK_BACK - BOARD / 2.0),
  );

  // The keeper's side: a floor board and a shelf between the ends.
  let shelf = [
    body - BOARD * 2.0,
    BOARD,
    carcass_depth - FRAME - SUNK - BOARD,
  ];
  let shelf_z = north + shelf[2] / 2.0;

  for y in [KICK, SHELF] {
    kit.worn(&wood(), shelf, Vec3::new(0.0, y, shelf_z));
  }

  for (at, share) in SHELF_WARES_AT.into_iter().enumerate() {
    let on = Vec3::new(share * body, SHELF + BOARD, shelf_z);

    if at % 2 == 0 {
      jug(kit, &earthenware(), on);
    } else {
      bowl(kit, &pale_wood(), on);
    }
  }

  wares(kit, piece, width);
}

/// The customers' side: stiles and rails pegged together, a raised panel in each
/// opening. `body` is its width, `under` the height of the top's underside and `face`
/// how far south of the counter's middle its frame's face is. Where the frame is too
/// fine to build it is one board of `mix`, the colour panels and frame mix to.
fn front(kit: &mut Kit, body: f64, under: f64, face: f64, mix: &crate::mesh::Paint) {
  let height = under - KICK;

  if !kit.shows(STILE) {
    kit.block(
      mix,
      [body, height, FRAME],
      Vec3::new(0.0, KICK, face - FRAME / 2.0),
    );

    return;
  }

  let panels = nearest(body / PANEL).max(1);
  let pitch = (body - STILE) / real(panels);
  let frame_z = face - FRAME / 2.0;
  let stile_x = |at: usize| -body / 2.0 + STILE / 2.0 + pitch * real(at);

  for at in 0..=panels {
    kit.worn(
      &wood(),
      [STILE, height, FRAME],
      Vec3::new(stile_x(at), KICK, frame_z),
    );
  }

  for at in 0..panels {
    let middle = (stile_x(at) + stile_x(at + 1)) / 2.0;
    let opening = pitch - STILE;

    // The rails are tenoned into the stiles, so they run between them.
    for y in [KICK, under - STILE] {
      kit.worn(
        &wood(),
        [opening, STILE, FRAME],
        Vec3::new(middle, y, frame_z),
      );
    }

    // The panel fills the opening behind the frame's face; its field is raised.
    let panel = [opening, height - STILE * 2.0, BOARD];
    let panel_z = face - SUNK - BOARD / 2.0;

    kit.block(
      &dark_wood(),
      panel,
      Vec3::new(middle, KICK + STILE, panel_z),
    );

    if kit.shows(RAISED) {
      kit.worn(
        &dark_wood(),
        [panel[0] - BEVEL * 2.0, panel[1] - BEVEL * 2.0, RAISED],
        Vec3::new(
          middle,
          KICK + STILE + BEVEL,
          panel_z + BOARD / 2.0 + RAISED / 2.0,
        ),
      );
    }
  }

  if !kit.shows(PEG) {
    return;
  }

  // Two pegs through each end of each rail, where its tenon sits in the stile.
  for at in 0..=panels {
    for y in [KICK + STILE / 2.0, under - STILE / 2.0] {
      for peg in PEGS_AT {
        let head = Vec3::new(stile_x(at) + peg.0 * STILE, y + peg.1 * STILE, face);

        kit.rod(
          &dark_wood(),
          head - Vec3::Z * PEG,
          head + Vec3::Z * PEG_PROUD,
          (PEG, PEG),
          PEG_SIDES,
        );
      }
    }
  }
}

/// What stands on the counter `width` metres long: a keg in its cradle, mugs, a jug, a
/// wheel of cheese, a stack of bowls, and a loaf on a board with its knife.
fn wares(kit: &mut Kit, piece: &Piece, width: f64) {
  let on = |share: f64, z: f64| Vec3::new(share * width, COUNTER_HEIGHT, z);

  // Too big to leave out at any level: it is a quarter of the counter's height. A keg
  // on its side, bung up, its head toward the keeper.
  let keg = Frame::IDENTITY
    .scaled(Vec3::new(KEG_SCALE, KEG_SCALE, KEG_SCALE))
    .moved(Vec3::Y * (-BARREL_HEIGHT * KEG_SCALE / 2.0))
    .turned_about(Vec3::X, -FRAC_PI_2)
    .moved(on(KEG_AT, KEG_Z) + Vec3::Y * (BARREL_RADIUS * KEG_SCALE + CRADLE));

  kit.within(&keg, |kit| barrel(kit, piece));

  for z in CRADLES_Z {
    kit.block(
      &dark_wood(),
      [
        BARREL_RADIUS * KEG_SCALE * CRADLE_SPAN,
        CRADLE * CRADLE_SPAN,
        CRADLE,
      ],
      on(KEG_AT, z),
    );
  }

  for (at, share) in MUGS_AT.into_iter().enumerate() {
    mug(kit, on(share, WARES_Z[at % WARES_Z.len()]));
  }

  jug(kit, &earthenware(), on(JUG_AT, WARES_Z[1]));
  cheese(kit, on(CHEESE_AT, WARES_Z[0]));

  for nested in 0..BOWLS.0 {
    bowl(
      kit,
      &pale_wood(),
      on(BOWLS_AT, WARES_Z[1]) + Vec3::Y * (BOWLS.1 * real(nested)),
    );
  }

  if kit.shows(BREAD_BOARD[2] / 2.0) {
    let board = on(BREAD_AT, 0.0);

    kit.worn(&pale_wood(), BREAD_BOARD, board);
    loaf(
      kit,
      board
        + Vec3::new(
          -BREAD_BOARD[0] / 2.0 + LOAF.0,
          BREAD_BOARD[1],
          -LOAF.1 / 2.0,
        ),
    );
    knife(
      kit,
      board + Vec3::new(-BREAD_BOARD[0] / 4.0, BREAD_BOARD[1], LOAF.1 + KNIFE_OFF),
    );
  }
}

/// Where the two pegs of a joint are, as shares of a stile's width from the joint's
/// middle: one above the other, toward the rail, as tenons are draw-bored.
const PEGS_AT: [(f64, f64); 2] = [(0.0, -0.22), (0.0, 0.22)];

/// Where the vessels on the keeper's shelf stand, as shares of the counter's length
/// from its middle: jugs and bowls by turns.
const SHELF_WARES_AT: [f64; 5] = [-0.4, -0.24, -0.05, 0.2, 0.38];

/// How much darker the recessed kick board is than the front: it is always in shadow.
const KICK_TONE: f64 = 0.7;

/// Height of the cradle the keg lies in, in metres.
const CRADLE: f64 = 0.03;

/// Where the small wares stand across the counter, by turns, in metres south of its
/// middle. Same values as the mugs in `renderer/interiors/furniture/counter.js`.
const WARES_Z: [f64; 2] = [0.12, -0.1];

/// How far south of the loaf's side the knife lies, in metres.
const KNIFE_OFF: f64 = 0.03;

/// Where the keg's middle lies across the counter, in metres south of its middle:
/// toward the keeper.
const KEG_Z: f64 = -0.08;

/// Where the two cradle boards under the keg stand, in metres south of the counter's
/// middle: under the keg's two quarter hoops.
const CRADLES_Z: [f64; 2] = [-0.2, 0.04];

/// How much wider than the keg's radius, and taller than the gap under it, a cradle
/// board is: it cups the keg's sides.
const CRADLE_SPAN: f64 = 1.6;
