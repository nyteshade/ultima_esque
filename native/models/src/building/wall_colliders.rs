//! Where a building's walls are solid to someone walking: every wall, with a gap at
//! every doorway.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::model::{Collider, ColliderShape};
use crate::number::{nearest, real};

use super::building_plan::BuildingPlan;
use super::door::{DOOR_FRAME, DOOR_STOP};
use super::door_mesh::FRAME_DEPTH;
use super::footprint::Footprint;
use super::opening::{Fill, Opening, WallRef};
use super::partition::{Axis, PARTITION_THICKNESS};
use super::wall_side::WallSide;

/// The widest stretch of a round tower's wall one straight collider stands for, as a
/// share of a turn: a sixteenth keeps the straight piece within 2% of the curve.
const LARGEST_ARC: f64 = TAU / 16.0;

/// The stretches of a wall left solid between its doorways: the wall runs from `from`
/// to `to` and `gaps` are the (start, end) of each doorway along it.
fn solid_runs(from: f64, to: f64, gaps: &mut [(f64, f64)]) -> Vec<(f64, f64)> {
  let mut runs = Vec::new();
  let mut start = from;

  gaps.sort_by(|a, b| a.0.total_cmp(&b.0));

  for &(gap_from, gap_to) in gaps.iter() {
    if gap_from > start {
      runs.push((start, gap_from.min(to)));
    }

    start = start.max(gap_to);
  }

  if start < to {
    runs.push((start, to));
  }

  runs
}

impl BuildingPlan {
  /// The doorways and arches (not windows) through one wall on one storey, as the
  /// (start, end) of each along the wall.
  fn ways_through(&self, wall: WallRef, storey: usize) -> Vec<(f64, f64)> {
    self
      .openings
      .iter()
      .filter(|opening| {
        opening.wall == wall && opening.storey == storey && opening.is_way_through()
      })
      .map(Opening::span)
      .collect()
  }

  /// Every wall of one storey as collision outlines: the outside walls and the inside
  /// ones, each broken where a doorway goes through it, and the jambs of every door
  /// frame. A walker's own radius is not
  /// added; whoever tests against these adds it.
  #[must_use]
  pub fn wall_colliders(&self, storey: usize) -> Vec<Collider> {
    let mut colliders = Vec::new();
    let (base, height) = (
      self.floor_level(storey),
      self.storeys.get(storey).copied().unwrap_or(0.0),
    );
    let wall = self.wall_thickness;
    let mut rect = |x: f64, z: f64, half_width: f64, half_depth: f64, turn: f64| {
      colliders.push(Collider {
        x,
        z,
        turn,
        shape: ColliderShape::Rect {
          half_width,
          half_depth,
        },
        base,
        height,
      });
    };

    match self.footprint {
      Footprint::Rect { width, depth } => {
        let (half_width, half_depth) = (width / 2.0, depth / 2.0);

        for side in WallSide::ALL {
          let mut gaps = self.ways_through(WallRef::Outer(side), storey);
          let (reach, half_run) = if side.runs_along_x() {
            (half_depth - wall / 2.0, half_width)
          } else {
            (half_width - wall / 2.0, half_depth)
          };
          let middle = side.outward() * reach;

          for (from, to) in solid_runs(-half_run, half_run, &mut gaps) {
            let (along, half) = ((from + to) / 2.0, (to - from) / 2.0);

            if side.runs_along_x() {
              rect(along, middle.z, half, wall / 2.0, 0.0);
            } else {
              rect(middle.x, along, wall / 2.0, half, 0.0);
            }
          }
        }
      }
      Footprint::Round { .. } => {
        let outside = self.storey_radius(storey);
        let middle = outside - wall / 2.0;
        let mut gaps: Vec<(f64, f64)> = self
          .openings
          .iter()
          .filter(|opening| {
            opening.wall == WallRef::Round && opening.storey == storey && opening.is_way_through()
          })
          .map(|opening| {
            let half = self.half_angle(opening);
            let at = opening.along.rem_euclid(TAU);

            (at - half, at + half)
          })
          .collect();
        // A gap that straddles the seam is the same gap one turn on.
        let wrapped: Vec<(f64, f64)> = gaps
          .iter()
          .map(|&(from, to)| (from + TAU, to + TAU))
          .collect();

        gaps.extend(wrapped);

        for (from, to) in solid_runs(0.0, TAU, &mut gaps) {
          let pieces = nearest(((to - from) / LARGEST_ARC).ceil()).max(1);
          let arc = (to - from) / real(pieces);

          for piece in 0..pieces {
            let angle = from + arc * (real(piece) + 0.5);
            // A straight piece reaches the outside face at the ends it shares with its
            // neighbours, so the wall has no notch there. At an end of the run, which
            // is the side of a doorway, it reaches only the inside face, so that it
            // nowhere crosses the doorway's side into the way through.
            let reach =
              |at_end: bool| (if at_end { outside - wall } else { outside }) * (arc / 2.0).tan();
            let (back, on) = (reach(piece == 0), reach(piece + 1 == pieces));
            let shift = (on - back) / 2.0;

            rect(
              middle * angle.sin() + shift * angle.cos(),
              middle * angle.cos() - shift * angle.sin(),
              (back + on) / 2.0,
              wall / 2.0,
              angle,
            );
          }
        }
      }
    }

    for (at, partition) in self.partitions.iter().enumerate() {
      if partition.storey != storey {
        continue;
      }

      let mut gaps = self.ways_through(WallRef::Partition(at), storey);

      for (from, to) in solid_runs(partition.from, partition.to, &mut gaps) {
        let (along, half) = ((from + to) / 2.0, (to - from) / 2.0);

        match partition.axis {
          Axis::AlongX => rect(along, partition.at, half, PARTITION_THICKNESS / 2.0, 0.0),
          Axis::AlongZ => rect(partition.at, along, PARTITION_THICKNESS / 2.0, half, 0.0),
        }
      }
    }

    colliders.extend(self.jamb_colliders(storey));
    colliders
  }

  /// The door frames of one storey as collision outlines: in each doorway that has a
  /// door, each jamb of the frame with the stop the leaf shuts against, as deep as the
  /// frame is. The wall's own outlines stop at the structural opening; these narrow the
  /// way through to what is drawn, [`DoorSize::passage_width`].
  ///
  /// [`DoorSize::passage_width`]: super::door::DoorSize::passage_width
  fn jamb_colliders(&self, storey: usize) -> Vec<Collider> {
    let mut colliders = Vec::new();
    let (base, height) = (
      self.floor_level(storey),
      self.storeys.get(storey).copied().unwrap_or(0.0),
    );
    let jamb = DOOR_FRAME + DOOR_STOP;

    for opening in &self.openings {
      if opening.storey != storey || !matches!(opening.fill, Fill::Door(_)) {
        continue;
      }

      let Some(frame) = self.opening_frame(opening) else {
        continue;
      };

      for side in [-1.0, 1.0] {
        let middle = frame.point(Vec3::X * (side * (opening.width / 2.0 - jamb / 2.0)));

        colliders.push(Collider {
          x: middle.x,
          z: middle.z,
          // The turn that carries an outline's own x to the way the wall runs.
          turn: (-frame.x.z).atan2(frame.x.x),
          shape: ColliderShape::Rect {
            half_width: jamb / 2.0,
            half_depth: FRAME_DEPTH / 2.0,
          },
          base,
          height: height.min(opening.height),
        });
      }
    }

    colliders
  }
}
