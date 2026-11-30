//! A dungeon level as a mesh.

use rules::interiors::dungeon::{CELL, DEPTH, GRID, WALL_HEIGHT};

use crate::detail::{Detail, Modelled};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Marker, MarkerKind, Model};
use crate::number::real;
use crate::shape::{Lattice, LatticeSide, block, scatter};

use super::dungeon_kind::DungeonKind;
use super::dungeon_level::DungeonLevel;
use super::{cave_dressing, crypt_dressing};

/// Thickness of the rock under the floor, in metres. Same value as the floor slab in
/// `renderer/interiors/dungeon/dungeon.js`.
const FLOOR_THICKNESS: f64 = 0.4;

/// How many pieces each 4 m cell of wall is cut into, each way and up, up close: a
/// crypt's walls are flat, and four is enough for them.
const WALL_PIECES: usize = 4;

/// How many pieces each 4 m cell of a cave is cut into, each way and up, up close: ten, a
/// corner every 40 cm, so that the rock's lumps of [`CAVE_LUMPS`] show as rounded rock. Cut
/// into four and pushed about a corner at a time, the walls were a few big flat facets
/// with sharp creases between them.
const CAVE_PIECES: usize = 10;

/// How far a cave's walls are pushed in and out, in metres, in all. Same reach as the
/// rough wall of `renderer/interiors/dungeon/rough-wall.js`, which is roughened by 0.22 of
/// its 2 m half-width.
const CAVE_ROUGH: f64 = 0.45;

/// The sizes of a cave wall's bulges and of the lumps on them, in metres, and the share of
/// [`CAVE_ROUGH`] each takes: the rock leans and swells a couple of metres at a time, and
/// is knobbly a hand or two across.
const CAVE_LUMPS: [(f64, f64); 2] = [(2.5, 0.78), (0.6, 0.22)];

/// How far a cave's roof hangs down at most below the walls' height, in metres: it is rock,
/// not a ceiling, and swells down in lumps as its walls swell in.
const CAVE_ROOF_HANG: f64 = 0.5;

/// The size of the swells of a cave's roof, in metres.
const CAVE_ROOF_LUMP: f64 = 2.0;

/// How near the walls' height a corner must be to be one of the roof's, in metres.
const ON_THE_ROOF: f64 = 1e-6;

/// How far a cave's roof hangs below the walls' height over the point `x` east and `z`
/// south of the level's middle, in metres: what its dripstone is hung from.
pub(super) fn cave_roof_hang(x: f64, z: f64) -> f64 {
  CAVE_ROOF_HANG * (0.5 + 0.5 * lump(Vec3::new(x, WALL_HEIGHT, z), CAVE_ROOF_LUMP, ROUGH_SEED + 4))
}

/// Smooth noise of `point` at lumps about `size` metres across, -1 to 1: the hashed
/// values at the corners of a lattice of that size, blended between by a smooth step each
/// way, so that it rounds from one lattice corner to the next with no crease.
fn lump(point: Vec3, size: f64, seed: u32) -> f64 {
  let at = point * (1.0 / size);
  let base = Vec3::new(at.x.floor(), at.y.floor(), at.z.floor());
  let smooth = |value: f64| value * value * (3.0 - 2.0 * value);
  let (tx, ty, tz) = (
    smooth(at.x - base.x),
    smooth(at.y - base.y),
    smooth(at.z - base.z),
  );
  let corner = |dx: f64, dy: f64, dz: f64| scatter(base + Vec3::new(dx, dy, dz), seed);
  let mix = |a: f64, b: f64, t: f64| a + (b - a) * t;
  let near = mix(
    mix(corner(0.0, 0.0, 0.0), corner(1.0, 0.0, 0.0), tx),
    mix(corner(0.0, 1.0, 0.0), corner(1.0, 1.0, 0.0), tx),
    ty,
  );
  let far = mix(
    mix(corner(0.0, 0.0, 1.0), corner(1.0, 0.0, 1.0), tx),
    mix(corner(0.0, 1.0, 1.0), corner(1.0, 1.0, 1.0), tx),
    ty,
  );

  mix(near, far, tz)
}

/// Seed of a cave's roughness. Any fixed number serves.
const ROUGH_SEED: u32 = 0x0c0a_7e55;

/// Width, tread depth and rise of each of the steps at the way in, in metres, and how
/// many there are. Same values as in dungeon.js.
const STEPS: (f64, f64, f64, usize) = (2.2, 0.5, 0.3, 4);

/// Colour of the steps and the kerb round the way down. Same value as in dungeon.js.
const DRESSED: [u8; 3] = [0xb9, 0xb3, 0xa6];

/// Colour of the pit at the way down. Same value as in dungeon.js.
const PIT: [u8; 3] = [0x05, 0x05, 0x05];

/// Side of the pit at the way down, and the width and height of its kerb, in metres.
/// Same values as in dungeon.js.
const PIT_SIZE: (f64, f64, f64) = (2.6, 0.3, 0.3);

/// How far the floor and the walls wander in colour, as a share.
const ROCK_MOTTLE: f64 = 0.08;

/// How far a cave's floor rises above its lowest, at most, in metres.
const UNEVEN: f64 = 0.1;

/// The size of the swells of a cave's floor, in metres: it rises and falls smoothly, as a
/// floor of trodden rock and grit does, not a corner at a time.
const FLOOR_SWELL: f64 = 1.5;

impl Modelled for DungeonLevel {
  /// The level: its floor, its walls and its roof as one closed mass of rock (rough and leaning
  /// in a cave, square in a crypt), the steps at the way in, the pit at the way down,
  /// and everything lying about. The walls block, as plain outlines a cell at a time.
  fn model(&self, detail: Detail) -> Model {
    let mut model = Model::new();
    let half = f64::from(GRID) * CELL / 2.0;
    let pieces = detail.bands(if self.kind == DungeonKind::Cave {
      CAVE_PIECES
    } else {
      WALL_PIECES
    });
    let cells = usize::try_from(GRID).unwrap_or(0);
    let lines: Vec<f64> = (0..=cells * pieces)
      .map(|at| -half + real(at) * CELL / real(pieces))
      .collect();
    let heights: Vec<f64> = (0..=pieces)
      .map(|at| real(at) * WALL_HEIGHT / real(pieces))
      .collect();
    let mut rises = vec![-FLOOR_THICKNESS];

    rises.extend(&heights);
    rises.push(WALL_HEIGHT + FLOOR_THICKNESS);

    let mut rock = Lattice::new(&lines, &rises, &lines);

    rock.fill((-half, half), (-FLOOR_THICKNESS, 0.0), (-half, half));
    // The rock overhead: the browser's level is open to a dark sky, but this one lies
    // under the hill it is cut into, and its chambers have a roof of rock as thick as
    // their floor.
    rock.fill(
      (-half, half),
      (WALL_HEIGHT, WALL_HEIGHT + FLOOR_THICKNESS),
      (-half, half),
    );

    for row in 0..GRID {
      for column in 0..GRID {
        let beside_floor =
          (-1..=1).any(|dy| (-1..=1).any(|dx| self.layout.open_at(column + dx, row + dy)));

        if !self.layout.open_at(column, row) && beside_floor {
          let (west, north) = (
            -half + f64::from(column) * CELL,
            -half + f64::from(row) * CELL,
          );

          rock.fill(
            (west, west + CELL),
            (0.0, WALL_HEIGHT),
            (north, north + CELL),
          );
          model.colliders.push(Collider::rect(
            west + CELL / 2.0,
            north + CELL / 2.0,
            CELL / 2.0,
            CELL / 2.0,
            WALL_HEIGHT,
          ));
        }
      }
    }

    let rough = if self.kind == DungeonKind::Cave {
      CAVE_ROUGH
    } else {
      0.0
    };
    let skin = rock.skin(|x, y, z| {
      let point = Vec3::new(x, y, z);

      // The floor and the level's outer edge stay where they are; a cave's walls above
      // the floor are pushed about.
      if rough == 0.0 || y < 0.0 || x.abs() >= half || z.abs() >= half {
        point
      } else if y == 0.0 {
        // A cave's floor is never level: it rises and dips by a hand's breadth,
        // which a walker's feet take without a step.
        point + Vec3::Y * (UNEVEN * (0.5 + 0.5 * lump(point, FLOOR_SWELL, ROUGH_SEED + 2)))
      } else {
        // Smooth swells and lumps, not every corner on its own: the rock rounds from one
        // corner to the next. The roof hangs down in swells of its own.
        let lumpy = |seed: u32| {
          CAVE_LUMPS
            .iter()
            .zip(0..)
            .map(|(&(size, share), octave)| lump(point, size, seed + octave * 16) * share)
            .sum::<f64>()
        };
        let hang = if (y - WALL_HEIGHT).abs() < ON_THE_ROOF {
          cave_roof_hang(x, z)
        } else {
          0.0
        };

        point + Vec3::new(lumpy(ROUGH_SEED), 0.0, lumpy(ROUGH_SEED + 1)) * rough - Vec3::Y * hang
      }
    });
    let floor = Paint::new(self.kind.floor(), Surface::FlagFloor).mottled(ROCK_MOTTLE);
    let wall_surface = if rough == 0.0 {
      Surface::Masonry
    } else {
      Surface::Stone
    };
    let wall = Paint::new(self.kind.wall(), wall_surface).mottled(ROCK_MOTTLE);
    let is_floor =
      |face: &crate::shape::LatticeFace| face.cell[1] < 0.0 && face.side == LatticeSide::HighV;
    let shading = if rough == 0.0 {
      Shading::Flat
    } else {
      Shading::Round
    };

    model
      .solid
      .add(&skin.shape_of(is_floor), &floor, Shading::Flat);
    model
      .solid
      .add(&skin.shape_of(|face| !is_floor(face)), &wall, shading);

    let dressed = Paint::new(DRESSED, Surface::Stone);

    for step in 0..STEPS.3 {
      let stone = block(STEPS.0, STEPS.2 * real(step + 1), STEPS.1);
      let at = Vec3::new(
        self.way_in.0,
        0.0,
        self.way_in.1 - STEPS.1 * 1.2 - real(step) * STEPS.1,
      );

      model.solid.add(&stone.moved(at), &dressed, Shading::Flat);
    }

    if self.level < DEPTH {
      let (x, z) = self.way_down;
      let pit = block(PIT_SIZE.0, PIT_DEPTH, PIT_SIZE.0);

      model.solid.add(
        &pit.moved(Vec3::new(x, 0.0, z)),
        &Paint::new(PIT, Surface::Plain),
        Shading::Flat,
      );

      for (dx, dz, width, depth) in [
        (
          0.0,
          -PIT_SIZE.0 / 2.0 - PIT_SIZE.1 / 2.0,
          PIT_SIZE.0 + PIT_SIZE.1 * 2.0,
          PIT_SIZE.1,
        ),
        (
          -PIT_SIZE.0 / 2.0 - PIT_SIZE.1 / 2.0,
          0.0,
          PIT_SIZE.1,
          PIT_SIZE.0,
        ),
        (
          PIT_SIZE.0 / 2.0 + PIT_SIZE.1 / 2.0,
          0.0,
          PIT_SIZE.1,
          PIT_SIZE.0,
        ),
      ] {
        let kerb = block(width, PIT_SIZE.2, depth);

        model.solid.add(
          &kerb.moved(Vec3::new(x + dx, 0.0, z + dz)),
          &dressed,
          Shading::Flat,
        );
      }
    }

    for strewn in &self.strewn {
      model.add_placed(
        &strewn.piece.model(detail),
        0.0,
        Vec3::new(strewn.x, 0.0, strewn.z),
      );
    }

    match self.kind {
      DungeonKind::Cave => cave_dressing::dress(self, detail, &mut model),
      DungeonKind::Crypt => crypt_dressing::dress(self, detail, &mut model),
    }

    model.markers.push(Marker {
      kind: MarkerKind::Entrance,
      at: Vec3::new(self.way_in.0, 0.0, self.way_in.1),
      facing: 0.0,
    });
    model
  }
}

/// Height of the dark slab that stands for the pit at the way down, in metres. Same
/// value as in dungeon.js.
const PIT_DEPTH: f64 = 0.08;
