//! What makes a crypt's passages masonry: piers and string courses on the walls,
//! burial niches with their bones, flagged floors, and arches over the narrow ways.

use std::f64::consts::PI;

use rules::interiors::dungeon::{CELL, WALL_HEIGHT};

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::real;
use crate::shape::prism;

use crate::landmark::kit::{Chance, Kit, THIN_SIDES};
use crate::landmark::palette::STONE_MOTTLE;

use super::dungeon_level::DungeonLevel;
use super::wall_face::{WAYS, WallFace, cell_middle, open_cells, wall_faces};

/// The pier on a wall face: its width, how far it stands out, and the height and
/// overhang of its capital, in metres. Half-piers 2 ft wide at 13 ft centres, as a
/// vaulted undercroft's are.
const PIER: (f64, f64, f64, f64) = (0.6, 0.2, 0.3, 0.08);

/// Height of the string course's foot, its depth and how far it stands out, in
/// metres: the line the vault springs from, level with the springing of the arches
/// (see [`ARCH`]), so that each arch rises from the capital of a pier under it.
const STRING: (f64, f64, f64) = (ARCH.0, 0.16, 0.07);

/// Height of the plinth course and how far it stands out, in metres.
const PLINTH: (f64, f64) = (0.35, 0.06);

/// One burial niche (a loculus): its width, its height and how deep it looks, in
/// metres: a shelf for one body, 6 ft 6 in by 20 in.
const NICHE: (f64, f64, f64) = (1.95, 0.5, 0.04);

/// Heights of the feet of the two tiers of niches, in metres.
const TIERS: [f64; 2] = [0.75, 1.75];

/// Of ten wall faces, how many hold niches; the rest carry a pier.
const NICHED: usize = 4;

/// Colour seen in a niche: darkness.
const DARK: [u8; 3] = [0x0c, 0x0b, 0x0a];

/// Colour of old bone.
const BONE: [u8; 3] = [0xd8, 0xcf, 0xb4];

/// Colour of the dressed stone of piers, courses and arches: lighter than the
/// walling. Same value as the kerb's in `level_mesh.rs`.
const DRESSED: [u8; 3] = [0xb9, 0xb3, 0xa6];

/// The floor's flags: how many lie along a cell's side, the joint between them and
/// how far they stand above the bed, in metres. 6 ft 6 in flags.
const FLAGS: (usize, f64, f64) = (2, 0.04, 0.03);

/// How a flag's face is worn: one hollow to a flag, 4 mm deep, so a floor of five
/// hundred cells stays cheap.
const FLAG_FACE: (f64, f64) = (2.0, 0.004);

/// How far one flag differs in brightness from the next, as a share.
const FLAG_TONE: f64 = 0.12;

/// The arch over a narrow way: the height it springs from, the depth of its ring and
/// its thickness along the way, in metres. A round arch across a 13 ft passage.
const ARCH: (f64, f64, f64) = (2.3, 0.35, 0.5);

/// How many pieces the arch's curve is cut in up close.
const ARCH_CUTS: usize = 12;

/// Seed of the crypt's dressing. Any fixed number serves.
const SEED: u32 = 0x0c27_9907;

/// Adds the crypt's dressing to a level's model.
pub(super) fn dress(level: &DungeonLevel, detail: Detail, model: &mut Model) {
  let mut kit = Kit::new(detail);
  let dressed = Paint::new(DRESSED, Surface::Masonry).mottled(STONE_MOTTLE);

  if !kit.is_close() {
    return;
  }

  for face in wall_faces(level) {
    let mut chance = Chance::new(SEED ^ level.level, face.number);

    on_face(&mut kit, &face, &dressed, &mut chance);
  }

  for (column, row) in open_cells(level) {
    let middle = cell_middle(column, row);
    let open = WAYS.map(|(dx, dz)| level.layout.open_at(column + dx, row + dz));
    let mut chance = Chance::new(
      SEED ^ level.level,
      u32::try_from(row * 64 + column).unwrap_or(0),
    );

    if kit.is_near() {
      flags(&mut kit, middle, level, &mut chance);
    }

    // A way one cell wide, walled on both sides: an arch across it.
    if open == [false, true, false, true] {
      arch(&mut kit, middle, Vec3::X, &dressed);
    } else if open == [true, false, true, false] {
      arch(&mut kit, middle, Vec3::Z, &dressed);
    }
  }

  model.add(&kit.finish());
}

/// Adds what one wall face carries: a plinth and a string course, and niches or a
/// pier.
fn on_face(kit: &mut Kit, face: &WallFace, dressed: &Paint, chance: &mut Chance) {
  let along = face.along();
  // A box on the wall: `size` is along the face, up, and out from it.
  let on_wall = |kit: &mut Kit, size: [f64; 3], aside: f64, up: f64, paint: &Paint| {
    let frame = Frame {
      x: along,
      y: Vec3::Y,
      z: face.inward,
      origin: face.foot + along * aside + Vec3::Y * up + face.inward * (size[2] / 2.0),
    };

    kit.place(
      crate::shape::block(size[0], size[1], size[2]),
      &frame,
      paint,
      Shading::Flat,
    );
  };

  on_wall(kit, [CELL, PLINTH.0, PLINTH.1], 0.0, 0.0, dressed);
  on_wall(kit, [CELL, STRING.1, STRING.2], 0.0, STRING.0, dressed);

  if chance.below(10) >= NICHED {
    // The pier rises to its capital, and the arch or the vault springs from that.
    on_wall(kit, [PIER.0, STRING.0 - PIER.2, PIER.1], 0.0, 0.0, dressed);
    on_wall(
      kit,
      [PIER.0 + 2.0 * PIER.3, PIER.2, PIER.1 + PIER.3],
      0.0,
      STRING.0 - PIER.2,
      dressed,
    );

    return;
  }

  let dark = Paint::new(DARK, Surface::Plain);
  let bone = Paint::new(BONE, Surface::Plain);

  for foot in TIERS {
    on_wall(kit, [NICHE.0, NICHE.1, NICHE.2], 0.0, foot, &dark);
    on_wall(
      kit,
      [NICHE.0 + 0.2, 0.08, NICHE.2 + 0.06],
      0.0,
      foot - 0.08,
      dressed,
    );

    if !kit.is_near() || chance.below(4) == 0 {
      continue;
    }

    // What is left of who lies there: long bones on the shelf and a skull.
    let shelf = face.foot + Vec3::Y * (foot + 0.03) + face.inward * (NICHE.2 + 0.03);

    for _ in 0..3 + chance.below(3) {
      let at = shelf + along * chance.about(NICHE.0 / 2.0 - 0.3);
      let half = along * chance.between(0.12, 0.2) + face.inward * chance.about(0.02);

      kit.rod((at - half, 0.014), (at + half, 0.014), THIN_SIDES, &bone);
    }

    let skull = Frame::IDENTITY.scaled(Vec3::new(0.085, 0.09, 0.1)).moved(
      shelf
        + along * (NICHE.0 / 2.0 - 0.2) * if chance.below(2) == 0 { 1.0 } else { -1.0 }
        + Vec3::Y * 0.07,
    );

    kit.rock(1.0, 2, 0.12, face.number, &skull, &bone);
  }
}

/// Lays a cell's floor with flags.
fn flags(kit: &mut Kit, middle: Vec3, level: &DungeonLevel, chance: &mut Chance) {
  let stone = Paint::new(level.kind.floor(), Surface::FlagFloor).mottled(STONE_MOTTLE);
  let (count, joint, proud) = FLAGS;
  let side = CELL / real(count);

  for row in 0..count {
    for column in 0..count {
      let at = middle
        + Vec3::new(
          (real(column) + 0.5) * side - CELL / 2.0,
          0.0,
          (real(row) + 0.5) * side - CELL / 2.0,
        );

      kit.hewn_at(
        [side - joint, proud, side - joint],
        at,
        FLAG_FACE,
        &stone.toned(1.12 * chance.tone(FLAG_TONE)),
        chance.seed(),
      );
    }
  }
}

/// Adds a round arch over the cell at `middle`, spanning along `across`.
fn arch(kit: &mut Kit, middle: Vec3, across: Vec3, dressed: &Paint) {
  let (spring, ring, thick) = ARCH;
  let outer = CELL / 2.0;
  let inner = outer - ring;
  let cuts = kit.bands(ARCH_CUTS).max(3);
  // The ring's outline, seen along the way: out along the outer curve and back
  // along the inner, flattened to fit under the walls' height.
  let squash = (WALL_HEIGHT - spring) / outer;
  let mut outline: Vec<(f64, f64)> = (0..=cuts)
    .map(|cut| {
      let angle = PI * real(cut) / real(cuts);

      (outer * angle.cos(), spring + outer * squash * angle.sin())
    })
    .collect();

  outline.extend((0..=cuts).rev().map(|cut| {
    let angle = PI * real(cut) / real(cuts);

    (inner * angle.cos(), spring + inner * squash * angle.sin())
  }));

  let way = Vec3::Y.cross(across);
  // The outline's side axis is `up` crossed with the way the prism is carried.
  let from = middle - way * (thick / 2.0);

  kit.add(
    &prism(&outline, from, from + way * thick, Vec3::Y),
    dressed,
    Shading::Flat,
  );
}
