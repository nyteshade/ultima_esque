//! Floors laid piece by piece and the joists that carry the upper ones.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading, Surface};
use crate::number::{real, whole};
use crate::shape::cuboid;

use super::building_plan::{BuildingPlan, FLOOR_THICKNESS};
use super::footprint::Footprint;
use super::lay::{
  Blocked, Coursing, Face, Grained, Tones, fine_share, pieces_are_laid, pillow, vary,
};
use super::materials::laid_block;
use super::shell_lattice::BOARDS_THICKNESS;
use super::stairwell::Stairwell;

/// The least and greatest width of a floorboard, in metres: 7 to 10 inches, as wide as
/// oak and elm were sawn.
const BOARD_WIDTHS: (f64, f64) = (0.18, 0.25);

/// The least and greatest length of a floorboard, in metres: 7 to 14 feet.
const BOARD_LENGTHS: (f64, f64) = (2.1, 4.2);

/// The least and greatest depth of a row of flagstones, in metres: 18 to 30 inches.
const FLAG_ROWS: (f64, f64) = (0.45, 0.75);

/// The least and greatest length of a flagstone, in metres.
const FLAG_LENGTHS: (f64, f64) = (0.5, 1.0);

/// How far a board or a flag stands above the joint beside it, in metres: a quarter of
/// an inch, the wear and the gap a foot feels. It is under the thickness of a rug.
const FLOOR_PROUD: f64 = 0.006;

/// How far a board's or a flag's edge falls back to the joint, in metres.
const FLOOR_INSET: f64 = 0.004;

/// How deep a floor's pieces are bedded, in metres.
const FLOOR_BED: f64 = 0.004;

/// How much darker and lighter than the floor's paint one piece may be, as factors.
const FLOOR_TONES: (f64, f64) = (0.86, 1.1);

/// How much darker than a floor's pieces its joints are, as a factor.
pub(super) const FLOOR_JOINT_TONE: f64 = 0.55;

/// The tone a laid floor has taken as a whole, as a factor on its paint: the middle of
/// [`FLOOR_TONES`] over the pieces' faces and [`FLOOR_JOINT_TONE`] over the strips
/// their edges fall back across (two edges of [`FLOOR_INSET`] on a board about 0.2 m
/// wide: a twenty-fifth of the floor). A level that does not lay the floor piece by
/// piece paints it this tone.
pub(super) const FLOOR_MEAN_TONE: f64 = (FLOOR_TONES.0 + FLOOR_TONES.1) / 2.0
  * (1.0 - FLOOR_INSET * 2.0 / 0.2)
  + FLOOR_JOINT_TONE * FLOOR_INSET * 2.0 / 0.2;

/// Width of a joist, in metres: 4 inches.
const JOIST_WIDTH: f64 = 0.1;

/// Spacing of the joists, middle to middle, in metres: 16 inches.
const JOIST_SPACING: f64 = 0.4;

/// How far a joist bears into the wall at each end, in metres.
const JOIST_BEARING: f64 = 0.08;

/// The shortest length of joist worth cutting, in metres.
const LEAST_JOIST: f64 = 0.2;

/// Mixed into the plan's seed for each floor.
const FLOOR_SEED: u32 = 0x666c_6f72;

impl BuildingPlan {
  /// True when the floors are drawn piece by piece at this level of detail, so that
  /// what lies under the pieces is the joints between them.
  pub(super) fn floors_are_laid(&self, detail: Detail) -> bool {
    pieces_are_laid(detail)
  }

  /// The holes in one storey's floor that stairs come up through, as (west, east,
  /// north, south).
  fn wells_in(&self, storey: usize) -> Vec<(f64, f64, f64, f64)> {
    self
      .stairwells()
      .into_iter()
      .filter_map(|well| match well {
        Stairwell::Rect {
          storey: holed,
          west,
          east,
          north,
          south,
        } if holed == storey => Some((west, east, north, south)),
        _ => None,
      })
      .collect()
  }

  /// Every floor laid piece by piece: flagstones in rows or boards along the building's
  /// length on the ground floor, boards on each upper floor round the holes its stairs
  /// come up through. A round tower's ground floor is flagged across its circle.
  pub(super) fn floor_pieces(&self, detail: Detail) -> Mesh {
    let mut mesh = Mesh::new();

    if !self.floors_are_laid(detail) {
      return mesh;
    }

    let fine = fine_share(detail);
    let storeys = if self.footprint.is_round() {
      1
    } else {
      self.storeys.len()
    };

    for storey in 0..storeys {
      let (west, east, north, south) = self.interior(storey);
      let level = self.floor_level(storey);
      let paint = if storey == 0 {
        self.materials.floor
      } else {
        self.materials.boards
      };
      let flagged = paint.surface != Surface::BoardFloor;
      // Boards run the long way of the building; the sheet's "up" is across them.
      let long_x = east - west >= south - north;
      let (run, rise) = if long_x {
        ((west, east), (north, south))
      } else {
        ((north, south), (west, east))
      };
      let face = if long_x {
        Face::flat(Vec3::Y * level, Vec3::X, Vec3::Z, Vec3::Y)
      } else {
        Face::flat(Vec3::Y * level, Vec3::Z, Vec3::X, Vec3::Y)
      };
      let blocked: Vec<Blocked> = self
        .wells_in(storey)
        .into_iter()
        .map(|(w, e, n, s)| {
          if long_x {
            Blocked {
              from: w,
              to: e,
              low: n,
              high: s,
            }
          } else {
            Blocked {
              from: n,
              to: s,
              low: w,
              high: e,
            }
          }
        })
        .collect();
      let radius = self.storey_radius(storey) - self.wall_thickness;
      let round = self.footprint.is_round();
      let across = |low: f64, high: f64| {
        if round {
          // The chord of the floor's circle that a row lies wholly within.
          let far = low.abs().max(high.abs());
          let half = (radius * radius - far * far).max(0.0).sqrt();

          (-half, half)
        } else {
          run
        }
      };
      let seed = self.fabric_seed().wrapping_add(FLOOR_SEED);
      let coursing = Coursing {
        rise,
        heights: if flagged { FLAG_ROWS } else { BOARD_WIDTHS },
        lengths: if flagged { FLAG_LENGTHS } else { BOARD_LENGTHS },
        seed,
        pieces_seed: seed.wrapping_add(crate::number::index(storey + 1)),
        blocked: &blocked,
        run: &across,
      };
      let mut tones = Tones::new(FLOOR_TONES);

      for piece in coursing.lay() {
        let chance = |what: usize| vary(seed, piece.course + storey * 4096, piece.place + what);
        let block = pillow(
          &face,
          &piece,
          FLOOR_INSET,
          FLOOR_PROUD,
          FLOOR_BED,
          chance(0) < fine,
        );

        tones.put(&block, chance(1_000));
      }

      // Boards are grained along their length; flagstones have no grain.
      let way = match (flagged, long_x) {
        (true, _) => Vec3::ZERO,
        (false, true) => Vec3::X,
        (false, false) => Vec3::Z,
      };

      tones.paint(&mut mesh, &laid_block(&paint).along(way), Shading::Flat);
    }

    mesh
  }

  /// The joists under each upper floor of a rectangular building: timbers at their real
  /// spacing across the shorter way of the building, bearing in the walls, each cut at
  /// a stair's hole and trimmed round it. With the boards they make up the floor's
  /// [`FLOOR_THICKNESS`]; from below they are the ceiling.
  pub(super) fn floor_joists(&self, detail: Detail) -> Mesh {
    let mut mesh = Mesh::new();
    let Footprint::Rect { .. } = self.footprint else {
      return mesh;
    };

    if !detail.shows(JOIST_WIDTH) {
      return mesh;
    }

    let mut joists = Grained::new();

    for storey in 1..self.storeys.len() {
      let (west, east, north, south) = self.interior(storey);
      let top = self.floor_level(storey) - BOARDS_THICKNESS;
      let under = self.floor_level(storey) - FLOOR_THICKNESS;
      let span_z = south - north <= east - west;
      // In the joists' own measure: `along` is the way they span, `across` the way
      // they are spaced.
      let (along, across) = if span_z {
        ((north, south), (west, east))
      } else {
        ((west, east), (north, south))
      };
      let wells: Vec<((f64, f64), (f64, f64))> = self
        .wells_in(storey)
        .into_iter()
        .map(|(w, e, n, s)| {
          if span_z {
            ((n, s), (w, e))
          } else {
            ((w, e), (n, s))
          }
        })
        .collect();
      let mut timber = |along: (f64, f64), across: (f64, f64)| {
        let (a, b) = if span_z {
          (
            Vec3::new(across.0, under, along.0),
            Vec3::new(across.1, top, along.1),
          )
        } else {
          (
            Vec3::new(along.0, under, across.0),
            Vec3::new(along.1, top, across.1),
          )
        };

        if along.1 - along.0 >= LEAST_JOIST && across.1 - across.0 > 0.0 {
          joists.put(&cuboid(a, b), b - a);
        }
      };
      let count = whole((across.1 - across.0) / JOIST_SPACING).max(1);

      for joist in 0..count {
        let middle = across.0 + (across.1 - across.0) * (real(joist) + 0.5) / real(count);
        let sides = (middle - JOIST_WIDTH / 2.0, middle + JOIST_WIDTH / 2.0);
        let mut parts = vec![(along.0 - JOIST_BEARING, along.1 + JOIST_BEARING)];

        for &(well_along, well_across) in &wells {
          if well_across.0 < sides.1 && well_across.1 > sides.0 {
            parts = parts
              .into_iter()
              .flat_map(|(from, to)| [(from, to.min(well_along.0)), (from.max(well_along.1), to)])
              .collect();
          }
        }

        for part in parts {
          timber(part, sides);
        }
      }

      // Trimmers round each hole: along its two sides and across its two ends.
      for &(well_along, well_across) in &wells {
        for edge in [well_across.0 - JOIST_WIDTH, well_across.1] {
          timber(well_along, (edge, edge + JOIST_WIDTH));
        }

        for edge in [well_along.0 - JOIST_WIDTH, well_along.1] {
          timber(
            (edge, edge + JOIST_WIDTH),
            (well_across.0 - JOIST_WIDTH, well_across.1 + JOIST_WIDTH),
          );
        }
      }
    }

    joists.paint(&mut mesh, &self.materials.timber, Shading::Flat);
    mesh
  }
}
