//! What makes a cave's passages a cave: stalagmites and stalactites along the walls,
//! fallen rock on the floor, and pools.

use rules::interiors::dungeon::{CELL, WALL_HEIGHT};

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::{real, whole};
use crate::shape::tube;

use crate::landmark::kit::{Chance, Kit, Section, loft, rock_paint};

use super::dungeon_level::DungeonLevel;
use super::level_mesh::cave_roof_hang;
use super::wall_face::{WallFace, cell_middle, open_cells, wall_faces};

/// Of ten wall faces, how many have dripstone on them.
const DRIPPING: usize = 4;

/// The least and the most a stalagmite stands, in metres, and its radius at the foot
/// as a share of its height. They grow a centimetre in a century or so; a cave old
/// enough to walk in has them from ankle to head high.
const STALAGMITE: (f64, f64, f64) = (0.3, 1.7, 0.16);

/// The least and the most a stalactite hangs, in metres, and its radius at the root
/// as a share of its length: thinner than what grows under it.
const STALACTITE: (f64, f64, f64) = (0.3, 1.4, 0.09);

/// How far from the wall dripstone stands, at most, in metres: inside the walker's
/// half-width of it, so nothing unseen is walked into.
const BY_THE_WALL: f64 = 0.4;

/// How far out from the wall's head a stalactite may hang, in metres: under the lip
/// of the rock, which is as far as the wall's own roughness overhangs.
const OVERHANG: f64 = 0.15;

/// Colour of dripstone: calcite, paler than the rock it grows on.
const CALCITE: [u8; 3] = [0x9a, 0x92, 0x80];

/// Of twenty open cells, how many have fallen rock on the floor, and how many a pool.
const STREWN: (usize, usize) = (5, 1);

/// The least and the most a fallen rock is across, as a radius in metres: small
/// enough to step over.
const RUBBLE: (f64, f64) = (0.07, 0.2);

/// A pool: its radius as a share of a cell's half-width, and the height of its
/// water above the floor, in metres: a film in a hollow.
const POOL: (f64, f64) = (0.75, 0.035);

/// Colour of water in the dark.
const DARK_WATER: [u8; 3] = [0x1d, 0x3a, 0x4a];

/// How many sides a piece of dripstone has up close.
const SIDES: usize = 14;

/// How many rings a piece of dripstone is cut into along its length, up close: it thickens
/// in rings as the water that runs down it leaves its calcite, so its outline swells and
/// narrows a few times between its foot and its point.
const RINGS: usize = 14;

/// How far a ring of dripstone swells beyond its smooth taper, at most, as a share of its
/// radius there.
const RING_SWELL: f64 = 0.12;

/// The stations of `path`, a few points of a piece of dripstone from foot to point, each
/// a place and a radius, followed at `rings` stations evenly along it, each ring's radius
/// swelling or narrowing a little by `chance`. The last station keeps its point.
fn ringed(path: &[(Vec3, f64)], rings: usize, chance: &mut Chance) -> Vec<(Vec3, f64)> {
  let spans = path.len().saturating_sub(1).max(1);
  let rings = rings.max(spans);

  (0..=rings)
    .map(|ring| {
      let along = real(ring) / real(rings) * real(spans);
      let span = whole(along).min(spans - 1);
      let share = along - real(span);
      let ((from, from_wide), (to, to_wide)) = (path[span], path[span + 1]);
      let swell = if ring == rings {
        1.0
      } else {
        1.0 + chance.about(RING_SWELL)
      };

      (
        from + (to - from) * share,
        (from_wide + (to_wide - from_wide) * share) * swell,
      )
    })
    .collect()
}

/// Seed of the cave's dressing. Any fixed number serves.
const SEED: u32 = 0x0ca7_e001;

/// Adds the cave's dressing to a level's model.
pub(super) fn dress(level: &DungeonLevel, detail: Detail, model: &mut Model) {
  let mut kit = Kit::new(detail);

  if !kit.is_close() {
    return;
  }

  for face in wall_faces(level) {
    let mut chance = Chance::new(SEED ^ level.level, face.number);

    if chance.below(10) < DRIPPING {
      dripstone(&mut kit, &face, &mut chance);
    }
  }

  for (column, row) in open_cells(level) {
    let middle = cell_middle(column, row);
    let mut chance = Chance::new(
      SEED ^ level.level,
      u32::try_from(row * 64 + column).unwrap_or(0),
    );
    let draw = chance.below(20);

    if draw < STREWN.0 {
      for _ in 0..2 + chance.below(4) {
        let radius = chance.between(RUBBLE.0, RUBBLE.1);
        let frame = Frame::IDENTITY
          .scaled(Vec3::new(1.0, 0.6, chance.between(0.7, 1.0)))
          .turned_y(chance.angle())
          .moved(
            middle
              + Vec3::new(
                chance.about(CELL * 0.4),
                radius * 0.3,
                chance.about(CELL * 0.4),
              ),
          );

        kit.rock(
          radius,
          2,
          0.3,
          chance.seed(),
          &frame,
          &rock_paint(level.kind.wall()),
        );
      }
    } else if draw < STREWN.0 + STREWN.1 {
      // A pool: a film of still water with a wavering edge.
      let reach = CELL / 2.0 * POOL.0;
      let phase = chance.angle();
      let ring = |up: f64, share: f64| {
        Section::level(middle + Vec3::Y * up, reach * share, reach * share, 0.0)
      };

      kit.add(
        &loft(
          &[ring(0.0, 1.0), ring(POOL.1, 0.94)],
          kit.sides(28).max(6),
          |_, angle| {
            0.8 + 0.12 * (2.0 * angle + phase).sin() + 0.08 * (3.0 * angle + 2.0 * phase).sin()
          },
        ),
        &Paint::new(DARK_WATER, Surface::Water),
        Shading::Soft,
      );
    }
  }

  model.add(&kit.finish());
}

/// Adds dripstone along one wall face: stalagmites at its foot and stalactites hung
/// from its head, where water has run down the rock.
fn dripstone(kit: &mut Kit, face: &WallFace, chance: &mut Chance) {
  let calcite = Paint::new(CALCITE, Surface::Stone)
    .mottled(0.1)
    .shaded(0.25);
  let sides = kit.sides(SIDES).max(5);
  let along = face.along();

  for _ in 0..1 + chance.below(3) {
    let foot = face.foot
      + along * chance.about(CELL * 0.42)
      + face.inward * chance.between(0.05, BY_THE_WALL);
    let tall = chance.between(STALAGMITE.0, STALAGMITE.1);
    let wide = tall * STALAGMITE.2 * chance.between(0.8, 1.2);
    let lean = Vec3::new(chance.about(0.06), 0.0, chance.about(0.06)) * tall;
    // Dripstone thickens in rings and comes to a blunt point.
    let path = ringed(
      &[
        (foot - Vec3::Y * 0.1, wide * 1.25),
        (foot + Vec3::Y * (tall * 0.25) + lean * 0.25, wide * 0.8),
        (foot + Vec3::Y * (tall * 0.6) + lean * 0.6, wide * 0.5),
        (foot + Vec3::Y * (tall * 0.9) + lean * 0.9, wide * 0.25),
        (foot + Vec3::Y * tall + lean, 0.0),
      ],
      kit.bands(RINGS),
      chance,
    );

    kit.add(&tube(&path, sides), &calcite, Shading::Soft);
  }

  for _ in 0..1 + chance.below(4) {
    let under =
      face.foot + along * chance.about(CELL * 0.45) + face.inward * chance.between(-0.1, OVERHANG);
    // Hung from the roof where it is: it hangs down in swells of its own.
    let root = under + Vec3::Y * (WALL_HEIGHT - 0.05 - cave_roof_hang(under.x, under.z));
    let long = chance.between(STALACTITE.0, STALACTITE.1);
    let wide = long * STALACTITE.2 * chance.between(0.8, 1.3);
    let path = ringed(
      &[
        (root + Vec3::Y * 0.05, wide * 1.3),
        (root - Vec3::Y * (long * 0.4), wide * 0.7),
        (root - Vec3::Y * (long * 0.8), wide * 0.35),
        (root - Vec3::Y * long, 0.0),
      ],
      kit.bands(RINGS),
      chance,
    );

    kit.add(&tube(&path, sides), &calcite, Shading::Soft);
  }
}
