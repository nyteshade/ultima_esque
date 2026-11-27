//! What a stone wall has besides its stones: a plinth it stands on, dressed quoins at
//! its corners and a string course at each floor.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};
use crate::number::{nearest, real, whole};
use crate::shape::cuboid;

use super::building_plan::{BuildingPlan, FLOOR_RISE, FOOTING_DEPTH};
use super::footprint::Footprint;
use super::lay::{Blocked, Tones, bar_on, vary};
use super::materials::WallBuild;
use super::wall_panel::WallPanel;

/// Height of the plinth's top above the ground, in metres: a foot above the floor,
/// where the wall's foot is splashed by rain off the ground.
pub(super) const PLINTH_HEIGHT: f64 = FLOOR_RISE + 0.3;

/// How far the plinth stands out from the wall above it, in metres: 2 inches, the
/// offset a wall's footing course is given.
pub(super) const PLINTH_PROUD: f64 = 0.05;

/// The longest piece a bar that follows a wall is built in, in metres: on a round
/// tower a 0.3 m chord lies within 3 mm of the curve.
const BAR_PIECE: f64 = 0.3;

/// Height of a quoin, in metres: a foot, taller than any course of rubble.
const QUOIN_HEIGHT: f64 = 0.3;

/// Length of a quoin's long and short faces, in metres: laid alternately along each
/// wall so the corner is bonded both ways.
const QUOIN_FACES: (f64, f64) = (0.52, 0.27);

/// How far a quoin or a string course stands proud of the wall, in metres: more than
/// the roughest rubble, so it reads as dressed stone set forward.
const DRESSED_PROUD: f64 = 0.04;

/// The joint between two quoins, in metres.
const QUOIN_JOINT: f64 = 0.01;

/// Height of a string course, in metres: a 5-inch band.
const STRING_HEIGHT: f64 = 0.13;

/// How much darker and lighter than the dressing's paint a quoin may be, as factors.
const QUOIN_TONES: (f64, f64) = (0.9, 1.06);

/// The stretches of a wall's face left between its holes at a height, given as the
/// (start, end) of each: the wall's run less every hole that crosses the band from
/// `low` to `high`.
pub(super) fn runs_between(
  panel: &WallPanel,
  holes: &[Blocked],
  low: f64,
  high: f64,
) -> Vec<(f64, f64)> {
  let mut gaps: Vec<(f64, f64)> = holes
    .iter()
    .filter(|hole| hole.low < high && hole.high > low)
    .map(|hole| (hole.from, hole.to))
    .collect();
  let (mut start, end) = panel.run_at(low, high);
  let mut runs = Vec::new();

  gaps.sort_by(|a, b| a.0.total_cmp(&b.0));

  for (from, to) in gaps {
    if from > start {
      runs.push((start, from.min(end)));
    }

    start = start.max(to);
  }

  if start < end {
    runs.push((start, end));
  }

  runs
}

/// How many pieces a bar along a wall's face from `from` to `to` is built in: one on a
/// straight wall; round a tower, one to every [`BAR_PIECE`] up close and fewer from
/// farther off, as the tower itself has fewer sides.
pub(super) fn bar_pieces(panel: &WallPanel, from: f64, to: f64, detail: Detail) -> usize {
  if panel.side.is_some() {
    1
  } else {
    detail.bands(whole(((to - from) / BAR_PIECE).ceil()).max(1))
  }
}

impl BuildingPlan {
  /// The plinth every wall stands on: a footing course standing out from the wall with
  /// a weathered (sloped) top, broken at each doorway.
  pub(super) fn plinth(&self, panels: &[WallPanel], detail: Detail) -> Mesh {
    let mut mesh = Mesh::new();

    // It is seen as far off as its height is: a band of its own colour under the wall.
    if !detail.shows(PLINTH_HEIGHT) {
      return mesh;
    }

    let outline = [
      (-PLINTH_PROUD, -FOOTING_DEPTH),
      (PLINTH_PROUD, -FOOTING_DEPTH),
      (PLINTH_PROUD, PLINTH_HEIGHT - PLINTH_PROUD),
      (0.0, PLINTH_HEIGHT),
      (-PLINTH_PROUD, PLINTH_HEIGHT),
    ];

    for panel in panels {
      // A straight wall's plinth runs on past its ends to meet its neighbour's.
      let past = if panel.side.is_some() {
        PLINTH_PROUD
      } else {
        0.0
      };

      for (from, to) in runs_between(panel, &panel.holes(), FLOOR_RISE, PLINTH_HEIGHT) {
        let from = if from == panel.run.0 {
          from - past
        } else {
          from
        };
        let to = if to == panel.run.1 { to + past } else { to };
        let bar = bar_on(
          &panel.face,
          &outline,
          (from, to),
          bar_pieces(panel, from, to, detail),
        );

        mesh.add(&bar, &self.materials.plinth, Shading::Flat);
      }
    }

    mesh
  }

  /// The dressed stone of a stone building's walls: quoins up every corner, long face
  /// and short face by turns, and a string course round the building at each upper
  /// floor, broken where an opening crosses it.
  pub(super) fn wall_dressings(&self, panels: &[WallPanel], detail: Detail) -> Mesh {
    let mut mesh = Mesh::new();
    let made = &self.materials;

    // Quoins and strings are seen as far off as their faces are, as paler stone.
    if made.build != WallBuild::Stone || !detail.shows(STRING_HEIGHT) {
      return mesh;
    }

    let outline = |level: f64| {
      [
        (-DRESSED_PROUD, level - STRING_HEIGHT),
        (DRESSED_PROUD, level - STRING_HEIGHT),
        (DRESSED_PROUD, level - DRESSED_PROUD),
        (0.0, level),
        (-DRESSED_PROUD, level),
      ]
    };

    for panel in panels {
      for storey in 1..self.storeys.len() {
        let level = self.floor_level(storey);

        for (from, to) in runs_between(panel, &panel.holes(), level - STRING_HEIGHT, level) {
          let bar = bar_on(
            &panel.face,
            &outline(level),
            (from, to),
            bar_pieces(panel, from, to, detail),
          );

          mesh.add(&bar, &made.dressing, Shading::Flat);
        }
      }
    }

    if let Footprint::Rect { width, depth } = self.footprint {
      let mut tones = Tones::new(QUOIN_TONES);
      let top = panels
        .first()
        .map_or(self.eaves(), |panel| panel.top.min(self.eaves() + 1.0));
      let count = nearest((top - PLINTH_HEIGHT) / QUOIN_HEIGHT).max(1);
      let height = (top - PLINTH_HEIGHT) / real(count);

      for (corner, (east, south)) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
        .into_iter()
        .enumerate()
      {
        let (x, z) = (east * width / 2.0, south * depth / 2.0);
        let mut block = |low: f64, high: f64, along_x: f64, along_z: f64, chance: f64| {
          let a = Vec3::new(x - east * along_x, low, z - south * along_z);
          let b = Vec3::new(x + east * DRESSED_PROUD, high, z + south * DRESSED_PROUD);

          tones.put(
            &cuboid(
              Vec3::new(a.x.min(b.x), a.y, a.z.min(b.z)),
              Vec3::new(a.x.max(b.x), b.y, a.z.max(b.z)),
            ),
            chance,
          );
        };

        // From far off a corner's quoins are one pier of their mean width, in their
        // mean tone.
        if !detail.shows(DRESSED_PROUD) {
          let mean = f64::midpoint(QUOIN_FACES.0, QUOIN_FACES.1);

          block(PLINTH_HEIGHT, top, mean, mean, 0.5);

          continue;
        }

        for quoin in 0..count {
          let (along_x, along_z) = if (quoin + corner).is_multiple_of(2) {
            QUOIN_FACES
          } else {
            (QUOIN_FACES.1, QUOIN_FACES.0)
          };
          let low = PLINTH_HEIGHT + height * real(quoin);

          block(
            low + QUOIN_JOINT,
            low + height,
            along_x,
            along_z,
            vary(self.fabric_seed(), corner, quoin),
          );
        }
      }

      tones.paint(&mut mesh, &made.dressing, Shading::Flat);
    }

    mesh
  }
}
