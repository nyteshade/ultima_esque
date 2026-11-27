//! A tomb chest: an arcaded chest of stone under a moulded slab, with an effigy on it.

use std::f64::consts::FRAC_PI_2;

use crate::math::{Frame, Vec3};
use crate::mesh::Shading;
use crate::number::real;
use crate::shape::prism;

use super::super::super::extent::Extent;
use super::super::super::kit::Kit;
use super::super::super::palette::stone_of;
use super::super::super::piece_extent::{TOMB_LENGTH, TOMB_WIDTH};
use super::beast::beast;
use super::canon::HEADS;
use super::effigy::{EFFIGY_RISE, effigy};
use super::weeper::weeper;

/// Colour of the chest's stone. Same value as the chest in
/// `renderer/interiors/furniture/tomb.js`.
const CHEST: [u8; 3] = [0x8a, 0x85, 0x7b];

/// Colour of the slab's stone. Same value as the lid in tomb.js.
const SLAB: [u8; 3] = [0x9a, 0x95, 0x8b];

/// Colour of the effigy's stone, paler than the chest: alabaster on freestone. Same
/// value as the slab on the lid in tomb.js.
const EFFIGY: [u8; 3] = [0xb4, 0xae, 0xa2];

/// Height of the step the chest stands on, in metres.
const STEP: f64 = 0.12;

/// The base moulding between the step and the chest: how far it stands out beyond the
/// chest all round and its height, in metres.
const BASE: (f64, f64) = (0.045, 0.07);

/// How far the chest is set in from the step all round, in metres.
const SET_IN: f64 = 0.125;

/// Height of the top of the slab, in metres: 0.95. Tomb chests of the fourteenth and
/// fifteenth centuries stand 0.9 to 1.1 m, so the effigy lies at the height of a
/// visitor's waist.
const SLAB_TOP: f64 = 0.95;

/// The slab: its thickness, and how far it oversails the chest all round, in metres.
const SLAB_EDGE: (f64, f64) = (0.075, 0.08);

/// The hollow moulding under the slab: its height and how far it oversails the chest.
const BED: (f64, f64) = (0.045, 0.035);

/// How round the slab's edge is worked, in metres: a bold roll.
const ROLL: f64 = 0.03;

/// How many bays the arcade has along each side and across each end.
const BAYS: (usize, usize) = (6, 3);

/// The width of an arch's light, the opening under it, as a share of a bay.
const ARCH_LIGHT: f64 = 0.25;

/// How far the arcade's shafts and arches stand proud of the chest, in metres.
const PROUD: f64 = 0.045;

/// Radius of a shaft between two bays, in metres.
const SHAFT: f64 = 0.02;

/// Sides of a shaft up close.
const SHAFT_SIDES: usize = 8;

/// Height of the arch over each bay, from its springing to the cornice, as a share of
/// the arcade's height.
const ARCH_SHARE: f64 = 0.36;

/// How far the point of each arch rises above its springing, as a share of the arch's
/// own height: the rest is the spandrel above it.
const ARCH_POINT: f64 = 0.82;

/// How far each cusp of a bay's trefoiled arch stands into the opening, as a share of
/// the bay's width.
const CUSP: f64 = 0.07;

/// How many straight lengths each side of an arch is drawn in, up close (an even
/// number, so that the cusp falls on a point).
const ARCH_STEPS: usize = 6;

/// Height of the sill the weepers stand on and of the cornice over the arches, in
/// metres.
const SILL: f64 = 0.045;

/// Height of the knight, in metres: life-size, 1.75 m, as effigies of men-at-arms are.
const KNIGHT: f64 = 1.75;

/// How far from the head end of the slab the crown of the effigy's head lies, in
/// metres: room for the corner of the lower cushion.
const HEAD_ROOM: f64 = 0.14;

/// The room a tomb takes.
pub(in crate::furniture) fn tomb_extent() -> Extent {
  Extent::floor(TOMB_WIDTH, TOMB_LENGTH, SLAB_TOP + KNIGHT * EFFIGY_RISE)
}

/// A tomb chest, its length north to south with the effigy's head to the north: a
/// step, a moulded base, a chest whose sides are an arcade of trefoiled niches with a
/// weeper standing in each, a moulded slab, and on it a knight lying in prayer with a
/// lion at his feet.
pub(in crate::furniture) fn tomb(kit: &mut Kit) {
  if kit.is_stand_in() {
    kit.block(
      &stone_of(CHEST),
      [TOMB_WIDTH, SLAB_TOP, TOMB_LENGTH],
      Vec3::ZERO,
    );

    return;
  }

  let stone = stone_of(CHEST);
  let (width, length) = (TOMB_WIDTH - SET_IN * 2.0, TOMB_LENGTH - SET_IN * 2.0);
  let foot = STEP + BASE.1;
  let head = SLAB_TOP - SLAB_EDGE.0 - BED.0;

  kit.worn(&stone, [TOMB_WIDTH, STEP, TOMB_LENGTH], Vec3::ZERO);
  kit.worn(
    &stone,
    [width + BASE.0 * 2.0, BASE.1, length + BASE.0 * 2.0],
    Vec3::Y * STEP,
  );
  // The arcade is built while the light of one of its arches (about a quarter of a bay)
  // can be seen: its niches, arches and weepers are what the chest is from 60 m as
  // much as up close.
  let arcaded = kit.shows(length / real(BAYS.0) * ARCH_LIGHT);
  // Behind the arcade the chest's face is the shadowed back of its niches; where the
  // arcade is too far off to build, it is the face itself.
  let face = if arcaded {
    stone.toned(RECESS_TONE)
  } else {
    stone
  };

  kit.block(&face, [width, head - foot, length], Vec3::Y * foot);
  kit.worn(
    &stone,
    [width + BED.1 * 2.0, BED.0, length + BED.1 * 2.0],
    Vec3::Y * head,
  );

  let slab = [
    width + SLAB_EDGE.1 * 2.0,
    SLAB_EDGE.0,
    length + SLAB_EDGE.1 * 2.0,
  ];
  let (shape, shading) = if kit.shows(ROLL) {
    (
      super::super::super::form::rounded_block(slab, ROLL, kit.detail.bands(ROLL_STEPS)),
      Shading::Round,
    )
  } else {
    (
      crate::shape::block(slab[0], slab[1], slab[2]),
      Shading::Flat,
    )
  };

  kit.solid(
    shape.moved(Vec3::Y * (SLAB_TOP - SLAB_EDGE.0)),
    &stone_of(SLAB),
    shading,
  );

  if arcaded {
    // The four faces of the chest, each seen square-on with x along it.
    let faces = [
      (0.0, length / 2.0, width, BAYS.1),
      (FRAC_PI_2, width / 2.0, length, BAYS.0),
      (FRAC_PI_2 * 2.0, length / 2.0, width, BAYS.1),
      (FRAC_PI_2 * 3.0, width / 2.0, length, BAYS.0),
    ];

    for (turn, out, along, bays) in faces {
      let face = Frame::IDENTITY.moved(Vec3::Z * out).turned_y(turn);

      kit.within(&face, |kit| arcade(kit, along, bays, (foot, head)));
    }
  }

  let carved = stone_of(EFFIGY);
  let crown = Vec3::new(0.0, SLAB_TOP, -slab[2] / 2.0 + HEAD_ROOM);
  let unit = KNIGHT / HEADS;

  effigy(kit, &carved, crown, KNIGHT);
  beast(
    kit,
    &carved,
    crown + Vec3::Z * (KNIGHT + unit * BEAST_BEYOND),
    unit,
  );
}

/// One face of the chest's arcade, built on the plane z = 0 looking along +z, `along`
/// metres wide about the origin, from `rise.0` up to `rise.1`: a sill, a cornice, a
/// shaft between each two of its `bays`, a trefoiled arch over each and a weeper in it.
fn arcade(kit: &mut Kit, along: f64, bays: usize, rise: (f64, f64)) {
  let stone = stone_of(CHEST);
  let (foot, head) = rise;
  let bay = along / real(bays);
  let springing = head - SILL - (head - foot) * ARCH_SHARE;

  for (y, height) in [(foot, SILL), (head - SILL, SILL)] {
    kit.worn(
      &stone,
      [along, height, PROUD],
      Vec3::new(0.0, y, PROUD / 2.0),
    );
  }

  for shaft in 0..=bays {
    let x = (along - SHAFT * 2.0) * (real(shaft) / real(bays) - 0.5);

    kit.turned(
      &stone,
      &[
        (SHAFT * BASE_FLARE, 0.0),
        (SHAFT, SHAFT),
        (SHAFT, springing - foot - SILL - SHAFT),
        (SHAFT * BASE_FLARE, springing - foot - SILL),
      ],
      SHAFT_SIDES,
      Vec3::new(x, foot + SILL, PROUD - SHAFT * BASE_FLARE),
    );
  }

  let arch_height = head - SILL - springing;
  let steps = kit.detail.bands(ARCH_STEPS).max(1) * 2;
  let half = bay / 2.0;

  for at in 0..bays {
    let x = bay * (real(at) + 0.5) - along / 2.0;
    // The spandrel over one bay: a rectangle with a pointed, cusped arch cut from its
    // foot. From the west springing over the point to the east, then round the top.
    let mut outline: Vec<(f64, f64)> = (0..=steps * 2)
      .map(|step| {
        let across = real(step) / real(steps) - 1.0;
        // How far up a pointed arch is at a share of its half-span from the middle:
        // an arc struck from the far springing.
        let up = ((2.0 - across.abs()).powi(2) - 1.0).max(0.0).sqrt() / 3.0_f64.sqrt();
        // A cusp half way up each side stands into the opening.
        let cusp = if step % steps == steps / 2 { CUSP } else { 0.0 };
        let opening = half - SHAFT * 2.0 - bay * cusp;

        (opening * across, arch_height * ARCH_POINT * up)
      })
      .collect();

    outline.push((half, 0.0));
    outline.push((half, arch_height));
    outline.push((-half, arch_height));
    outline.push((-half, 0.0));
    kit.solid(
      prism(
        &outline,
        Vec3::new(x, springing, 0.0),
        Vec3::new(x, springing, PROUD),
        Vec3::Y,
      ),
      &stone,
      Shading::Flat,
    );

    let niche = springing + arch_height * ARCH_POINT * WEEPER_HEAD - foot - SILL;

    weeper(
      kit,
      &stone_of(EFFIGY),
      Vec3::new(x, foot + SILL, PROUD * WEEPER_OUT),
      -Vec3::Z,
      niche,
    );
  }
}

/// How dark the back of the niches is beside the stone in the light.
const RECESS_TONE: f64 = 0.8;

/// How many strips the slab's roll is rounded in, up close.
const ROLL_STEPS: usize = 3;

/// How much wider a shaft is at its base and its capital than in its length.
const BASE_FLARE: f64 = 1.5;

/// How far up the arch over it a weeper's head reaches, as a share of the arch's rise.
const WEEPER_HEAD: f64 = 0.55;

/// How far out of its niche a weeper stands, as a share of the arcade's depth.
const WEEPER_OUT: f64 = 0.45;

/// How far beyond the knight's soles the middle of the beast lies, in heads.
const BEAST_BEYOND: f64 = 0.5;
