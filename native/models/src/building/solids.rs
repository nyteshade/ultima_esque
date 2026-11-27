//! Everything of a building's fabric that is solid to a walker, on every storey: walls,
//! floors, stairs and their rails.

use std::f64::consts::TAU;

use crate::model::{Collider, ColliderShape};
use crate::number::real;

use super::building_plan::{BuildingPlan, FLOOR_THICKNESS, FOOTING_DEPTH, NEWEL_RADIUS};
use super::footprint::Footprint;
use super::stair::STAIR_WIDTH;
use super::stairwell::Stairwell;
use super::standing_room::WALKER_RADIUS;

/// How high a walker lifts a foot, in metres: what is no higher than this above its
/// feet it steps onto, and what is higher stops it. Same value as `AVATAR_KNEE` in
/// `native/game/src/land/solid_walker.rs` (0.285 of 1.75 m, the lower leg's share of a
/// standing adult). A stair's riser is 0.19 m; two of them are within it.
pub const WALKER_KNEE: f64 = 0.5;

/// How tall a walker stands, in metres: what begins higher than this above its feet it
/// walks under. Same value as `AVATAR_HEIGHT` in `solid_walker.rs`.
pub const WALKER_HEIGHT: f64 = 1.75;

/// How far two neighbouring pieces of floor, or two treads, overlap, in metres: a
/// centimetre, so that a walker whose middle is exactly on the line between them still
/// has one of them underfoot.
pub(super) const SEAM: f64 = 0.01;

/// The widest piece of a round floor one straight outline stands for, in radians: a
/// twentieth of a radian keeps the piece's corners within 5 cm of the true wedge at the
/// ring a winding stair is walked on.
const FLOOR_ARC: f64 = 0.1;

impl BuildingPlan {
  /// One rectangle of floor square to the axes, between two heights.
  fn floor_rect(x: (f64, f64), z: (f64, f64), base: f64, top: f64) -> Collider {
    Collider {
      x: f64::midpoint(x.0, x.1),
      z: f64::midpoint(z.0, z.1),
      turn: 0.0,
      shape: ColliderShape::Rect {
        half_width: (x.1 - x.0) / 2.0 + SEAM,
        half_depth: (z.1 - z.0) / 2.0 + SEAM,
      },
      base,
      height: top - base,
    }
  }

  /// The floor of one storey as solids a walker stands on: the ground floor whole, down
  /// to the footing; an upper floor [`FLOOR_THICKNESS`] thick with a gap where each
  /// stair comes up through it.
  fn floor_solids(&self, storey: usize) -> Vec<Collider> {
    let top = self.floor_level(storey);
    let base = if storey == 0 {
      -FOOTING_DEPTH
    } else {
      top - FLOOR_THICKNESS
    };
    let (west, east, north, south) = self.interior(storey);
    let wells: Vec<Stairwell> = self
      .stairwells()
      .into_iter()
      .filter(|well| match *well {
        Stairwell::Rect { storey: holed, .. } | Stairwell::Sector { storey: holed, .. } => {
          holed == storey
        }
      })
      .collect();
    let mut solids = Vec::new();

    match self.footprint {
      Footprint::Rect { .. } => {
        // Cut the floor into the grid the holes' edges make, and keep every cell that
        // is not in a hole, joined along x.
        let (mut xs, mut zs) = (vec![west, east], vec![north, south]);

        for well in &wells {
          if let Stairwell::Rect {
            west: w,
            east: e,
            north: n,
            south: s,
            ..
          } = *well
          {
            xs.extend([w.clamp(west, east), e.clamp(west, east)]);
            zs.extend([n.clamp(north, south), s.clamp(north, south)]);
          }
        }

        xs.sort_by(f64::total_cmp);
        zs.sort_by(f64::total_cmp);

        let holed = |x: f64, z: f64| {
          wells.iter().any(|well| {
            matches!(*well, Stairwell::Rect { west: w, east: e, north: n, south: s, .. }
              if x > w && x < e && z > n && z < s)
          })
        };

        for rows in zs.windows(2) {
          let mut run: Option<(f64, f64)> = None;

          for columns in xs.windows(2) {
            let open = columns[1] - columns[0] > 0.0
              && rows[1] - rows[0] > 0.0
              && !holed(
                f64::midpoint(columns[0], columns[1]),
                f64::midpoint(rows[0], rows[1]),
              );

            match (open, run) {
              (true, Some((from, _))) => run = Some((from, columns[1])),
              (true, None) => run = Some((columns[0], columns[1])),
              (false, Some(x)) => {
                solids.push(Self::floor_rect(x, (rows[0], rows[1]), base, top));
                run = None;
              }
              (false, None) => {}
            }
          }

          if let Some(x) = run {
            solids.push(Self::floor_rect(x, (rows[0], rows[1]), base, top));
          }
        }
      }
      Footprint::Round { .. } => {
        let inside = self.storey_radius(storey) - self.wall_thickness;
        let ring = inside - STAIR_WIDTH;

        // The floor inside the stair's ring is whole.
        solids.push(Collider {
          base,
          ..Collider::round(0.0, 0.0, ring.max(NEWEL_RADIUS) + SEAM, top - base)
        });

        // The ring itself, in short straight pieces between the holes' ends. A piece
        // reaches the ring's outer side at its own ends, so the pieces overlap inward.
        let mut gaps: Vec<(f64, f64)> = wells
          .iter()
          .filter_map(|well| match *well {
            Stairwell::Sector { from, to, .. } => {
              let start = from.rem_euclid(TAU);

              Some((start, start + (to - from)))
            }
            Stairwell::Rect { .. } => None,
          })
          .collect();

        // A hole across the seam at the front is the same hole one turn back.
        gaps.extend(
          gaps
            .clone()
            .into_iter()
            .map(|(from, to)| (from - TAU, to - TAU)),
        );
        gaps.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut runs = Vec::new();
        let mut start = 0.0;

        for (from, to) in gaps {
          if from > start {
            runs.push((start, from.min(TAU)));
          }

          start = start.max(to);
        }

        if start < TAU {
          runs.push((start, TAU));
        }

        for (from, to) in runs {
          let pieces = crate::number::whole(((to - from) / FLOOR_ARC).ceil()).max(1);
          let arc = (to - from) / real(pieces);

          for piece in 0..pieces {
            let angle = from + arc * (real(piece) + 0.5);
            let middle = f64::midpoint(ring, inside);

            solids.push(Collider {
              x: middle * angle.sin(),
              z: middle * angle.cos(),
              turn: angle,
              shape: ColliderShape::Rect {
                half_width: inside * (arc / 2.0).tan() + SEAM,
                half_depth: (inside - ring) / 2.0 + SEAM,
              },
              base,
              height: top - base,
            });
          }
        }
      }
    }

    solids
  }

  /// Everything of the building's fabric that is solid to a walker, on every storey,
  /// each outline with the span of heights it fills (`base` and `height`, in metres
  /// above the ground outside):
  ///
  /// - every wall and inside wall of every storey, with its doorways open and the jambs
  ///   of its door frames ([`BuildingPlan::wall_colliders`]);
  /// - every floor, as something to stand on: the ground floor, and each upper floor
  ///   with a gap where a stair comes up through it;
  /// - every stair: each tread solid from the floor it leaves to its own top, so a
  ///   walker who steps onto anything up to [`WALKER_KNEE`] high climbs it by walking,
  ///   and its balustrade and the guard round its hole ([`BuildingPlan::climbs`]);
  /// - a round tower's central post, the chimney's stack above the hearth's floor, and
  ///   the low undersides of a pitched roof over the top storey
  ///   ([`BuildingPlan::eaves_strips`]).
  ///
  /// A walker of some radius and [`WALKER_HEIGHT`] with its feet at a height is stopped
  /// by an outline it touches whose top is more than [`WALKER_KNEE`] above its feet and
  /// whose base is less than its own height above them; it stands on the highest
  /// outline under its middle whose top is no more than a knee above its feet. That is
  /// the rule `native/game/src/land/solid_outline.rs` applies (`stops`, `bears`), so
  /// these outlines need nothing else to be walked: they are the `colliders` of the
  /// model [`BuildingPlan::fabric`] gives. A ladder is the one thing too steep to walk;
  /// see [`ClimbKind::Ladder`].
  ///
  /// [`ClimbKind::Ladder`]: super::ClimbKind::Ladder
  #[must_use]
  pub fn solids(&self) -> Vec<Collider> {
    let mut solids = Vec::new();

    for storey in 0..self.storeys.len() {
      let (base, height) = (
        self.floor_level(storey),
        self.storeys.get(storey).copied().unwrap_or(0.0),
      );

      solids.extend(self.wall_colliders(storey));
      solids.extend(self.floor_solids(storey));

      // The post ends at the top floor, which no flight leaves.
      if self.footprint.is_round() && storey + 1 < self.storeys.len() {
        solids.push(Collider {
          base,
          ..Collider::round(0.0, 0.0, NEWEL_RADIUS, height)
        });
      }

      if let Some(chimney) = &self.chimney
        && storey > 0
      {
        solids.push(Collider {
          base,
          ..Collider::rect(
            chimney.x,
            chimney.z,
            chimney.side / 2.0,
            chimney.side / 2.0,
            height,
          )
        });
      }
    }

    solids.extend(self.eaves_strips_short_by(WALKER_RADIUS));

    for climb in self.climbs() {
      solids.extend(climb.treads);
      solids.extend(climb.guards);
    }

    solids
  }

  /// Height above the ground outside of what a walker stands on with its middle at
  /// (`x`, `z`) and its feet near `near`: the top of the highest of
  /// [`BuildingPlan::solids`] under that point that is no more than [`WALKER_KNEE`]
  /// above `near`: the tread under a walker on a stair, the floor elsewhere. `None`
  /// where nothing of the building is underfoot (outside it, or over a stair's hole
  /// with nothing below within reach).
  #[must_use]
  pub fn floor_height_at(&self, x: f64, z: f64, near: f64) -> Option<f64> {
    self
      .solids()
      .iter()
      .filter(|solid| solid.blocks(x, z, 0.0))
      .map(|solid| solid.base + solid.height)
      .filter(|&top| top <= near + WALKER_KNEE)
      .reduce(f64::max)
  }
}
