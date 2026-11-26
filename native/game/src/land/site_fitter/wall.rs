//! Building a settlement's wall, stretch by stretch.

use models::{Collider, CurtainWall, Vec3};

use super::super::built::WallStretch;
use super::super::footing::DRY_ABOVE_SEA;
use super::super::standing::Standing;
use super::super::subject::Subject;
use super::site_fitter::SiteFitter;

/// The longest stretch a wall is built in, in metres: each stretch stands level on its
/// own ground, so a shorter stretch steps down a slope in lower steps.
const WALL_STRETCH: f64 = 6.0;

/// The most the ground may fall along one stretch of wall, in metres: a slope of 1 in 2,
/// past which a wall is not built but ends at the scarp.
const WALL_MOST_FALL: f64 = 3.0;

/// How far a wall's footing goes below the lowest ground under it, in metres. Same value
/// as `FOOTING` in `models/src/site/curtain_wall.rs`.
const WALL_BELOW: f64 = 0.6;

impl SiteFitter<'_, '_> {
  /// Builds one straight run of wall from one place to another in stretches of
  /// [`WALL_STRETCH`] at most, its outside to the right of the way it runs on a map
  /// with north at the top. Each stretch
  /// stands on the highest ground under it; one whose ground is under the sea or falls
  /// more than [`WALL_MOST_FALL`] is left out, so a wall ends at the water and at a scarp.
  fn wall_run(&mut self, wall: &CurtainWall, from: (f64, f64), to: (f64, f64)) {
    let (east, south) = (to.0 - from.0, to.1 - from.1);
    let length = east.hypot(south);
    let count = (length / WALL_STRETCH).ceil().max(1.0);
    // A stretch runs along its own x with its outside to its own +z.
    let turn = (-south).atan2(east) + self.turn;
    let stretch = WallStretch {
      length: length / count,
      height: wall.height,
      thickness: wall.thickness,
      footing: WALL_MOST_FALL + WALL_BELOW,
      toothed: wall.toothed,
      stone: wall.stone,
    };
    let mut at = 0.0;

    while at < count {
      let share = (at + 0.5) / count;
      let (map_x, map_z) = self.on_map(from.0 + east * share, from.1 + south * share);
      let outline = Collider::rect(0.0, 0.0, stretch.length / 2.0, wall.thickness / 2.0, 0.0)
        .placed(turn, Vec3::new(map_x, 0.0, map_z));
      let span = self.ground.span(&outline);

      self.report.wall_stretches.0 += 1;

      if span.high >= self.ground.sea() + DRY_ABOVE_SEA && span.fall() <= WALL_MOST_FALL {
        self.report.wall_stretches.1 += 1;
        self.others.push(outline);
        self.standings.push(Standing::upright(
          Subject::Wall(stretch),
          map_x,
          span.high,
          map_z,
          turn,
        ));
      }

      at += 1.0;
    }
  }

  /// Builds the wall round a settlement, side by side, with its gap left open.
  pub(in crate::land) fn wall(&mut self, wall: &CurtainWall) {
    let (w, d) = (
      wall.half_width - wall.thickness / 2.0,
      wall.half_depth - wall.thickness / 2.0,
    );

    // Each run goes with the outside on its right: the south side either side of the
    // gap, then east, north and west.
    self.wall_run(wall, (-wall.half_width, d), (wall.gap.0, d));
    self.wall_run(wall, (wall.gap.1, d), (wall.half_width, d));
    self.wall_run(wall, (w, wall.half_depth), (w, -wall.half_depth));
    self.wall_run(wall, (wall.half_width, -d), (-wall.half_width, -d));
    self.wall_run(wall, (-w, -wall.half_depth), (-w, wall.half_depth));
  }
}
