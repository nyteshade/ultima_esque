//! A timber frame: sill beams, posts, wall plates, studs, rails and braces of real
//! scantling standing proud of the panels between them.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};
use crate::number::{real, whole};
use crate::shape::Shape;

use super::building_plan::BuildingPlan;
use super::lay::{Blocked, Grained, box_on, is_stand_in, prism_by};
use super::materials::WallBuild;
use super::opening::Fill;
use super::plinth::{PLINTH_HEIGHT, runs_between};
use super::wall_panel::WallPanel;

/// Side of a frame's main timbers (sill beams, posts, plates), in metres: 8-inch oak,
/// the usual scantling of a town house's frame.
pub(super) const FRAME_TIMBER: f64 = 0.2;

/// The share of a framed wall's face its timbers cover: a 0.14 m stud to every 0.55 m
/// panel is a fifth, and the sills, plates, rails and braces bring it to three tenths.
pub(super) const FRAME_SHARE: f64 = 0.3;

/// The share of a framed wall's face its studs and braces alone cover: a 0.14 m stud to
/// every 0.55 m panel.
pub(super) const STUD_SHARE: f64 = 0.2;

/// Width of a stud or a rail, in metres: 5½ inches.
pub(super) const STUD: f64 = 0.14;

/// The widest panel left between two uprights, in metres: 22 inches, close studding.
const STUD_SPACING: f64 = 0.55;

/// How far the frame's timbers stand proud of the daub between them, in metres: the
/// panels are set back an inch and a quarter and limewashed.
const FRAME_PROUD: f64 = 0.03;

/// How far the timbers are drawn into the wall behind its face, in metres.
const FRAME_BED: f64 = 0.05;

/// How far up a post and along the sill a brace reaches, in metres: a yard.
const BRACE_REACH: f64 = 1.0;

/// The smallest length of timber worth cutting, in metres: a stud shorter than a hand
/// and a half is left out.
const LEAST_TIMBER: f64 = 0.25;

/// How far a gable's studs stop short of the roof's underside, in metres.
const UNDER_ROOF: f64 = 0.08;

/// Where up a gable its collar rail lies, as a share of the roof's rise.
const COLLAR_SHARE: f64 = 0.5;

/// One wall's frame as it is put together.
struct FrameWall<'a> {
  /// The wall's face.
  panel: &'a WallPanel<'a>,
  /// The openings the timbers stop at.
  holes: Vec<Blocked>,
  /// Every timber so far, by the way it runs.
  timbers: Grained,
}

impl FrameWall<'_> {
  /// A timber lying along the wall between two heights, broken at openings.
  fn level(&mut self, along: (f64, f64), up: (f64, f64)) {
    for (from, to) in runs_between(self.panel, &self.holes, up.0, up.1) {
      let (from, to) = (from.max(along.0), to.min(along.1));

      if to - from >= LEAST_TIMBER {
        let face = &self.panel.face;
        let way = face.at(1.0, 0.0, 0.0) - face.at(0.0, 0.0, 0.0);

        self.put(box_on(face, (from, to), up, (-FRAME_BED, FRAME_PROUD)), way);
      }
    }
  }

  /// A timber standing between two places along the wall, broken at openings.
  fn upright(&mut self, along: (f64, f64), up: (f64, f64)) {
    let mut free = vec![up];

    for hole in &self.holes {
      if hole.from < along.1 && hole.to > along.0 {
        free = free
          .into_iter()
          .flat_map(|(low, high)| [(low, high.min(hole.low)), (low.max(hole.high), high)])
          .filter(|(low, high)| high - low >= LEAST_TIMBER)
          .collect();
      }
    }

    for part in free
      .into_iter()
      .filter(|(low, high)| high - low >= LEAST_TIMBER)
    {
      self.put(
        box_on(&self.panel.face, along, part, (-FRAME_BED, FRAME_PROUD)),
        Vec3::Y,
      );
    }
  }

  /// A brace from `from` (along, up) down or up to `to`, `STUD` wide, left out where an
  /// opening is in its way.
  fn brace(&mut self, from: (f64, f64), to: (f64, f64)) {
    let (low, high) = (from.1.min(to.1), from.1.max(to.1));
    let (start, end) = (from.0.min(to.0), from.0.max(to.0));
    let crossed = self
      .holes
      .iter()
      .any(|hole| hole.from < end && hole.to > start && hole.low < high && hole.high > low);

    if crossed {
      return;
    }

    let lean = (to.0 - from.0).signum() * STUD;
    let outline = [
      from,
      to,
      (to.0 - lean, to.1),
      (from.0, from.1 + (to.1 - from.1).signum() * STUD),
    ];
    let face = &self.panel.face;
    let way = face.at(to.0, to.1, 0.0) - face.at(from.0, from.1, 0.0);

    self.put(
      prism_by(&outline, (-FRAME_BED, FRAME_PROUD), |along, up, out| {
        face.at(along, up, out)
      }),
      way,
    );
  }

  /// Adds one timber that runs along `way`.
  fn put(&mut self, timber: Shape, way: Vec3) {
    self.timbers.put(&timber, way);
  }
}

impl BuildingPlan {
  /// The frame of a timber-framed building, wall by wall: a sill beam on the plinth,
  /// posts at the corners and beside every opening, a plate at each floor and at the
  /// eaves, a rail over each opening and under each window, studs closer than
  /// [`STUD_SPACING`] between, a brace at each end of each storey where no opening is
  /// in the way, and studs and a collar in each gable. Empty for any other building.
  pub(super) fn timber_frame(&self, panels: &[WallPanel], detail: Detail) -> Mesh {
    let mut mesh = Mesh::new();

    // The main timbers are drawn at every rung but the stand-in for the horizon, however
    // narrow on screen: they are a third of the wall's face, and a wall that turned
    // from timber to plaster between one rung and the next would change colour and
    // grain where the renderer changes rung.
    if self.materials.build != WallBuild::Framed || is_stand_in(detail) {
      return mesh;
    }

    // Studs and braces are drawn while one is at least two of the smallest features
    // seen (four pixels) wide; from farther off only the main timbers are, and the panels take the
    // studs' share of their colour (see `wall_paint_from_afar`).
    let studded = detail.shows(STUD / 2.0);

    for panel in panels.iter().filter(|panel| panel.side.is_some()) {
      let mut wall = FrameWall {
        panel,
        holes: panel.holes(),
        timbers: Grained::new(),
      };
      let (start, end) = panel.run;
      let eaves = self.eaves();

      wall.level(panel.run, (PLINTH_HEIGHT, PLINTH_HEIGHT + FRAME_TIMBER));
      wall.upright((start, start + FRAME_TIMBER), (PLINTH_HEIGHT, eaves));
      wall.upright((end - FRAME_TIMBER, end), (PLINTH_HEIGHT, eaves));

      for storey in 0..self.storeys.len() {
        let above = self.floor_level(storey + 1);
        let band = (
          if storey == 0 {
            PLINTH_HEIGHT + FRAME_TIMBER
          } else {
            self.floor_level(storey)
          },
          above - FRAME_TIMBER,
        );
        // Where the storey's posts stand: the corners, then each opening's jambs.
        let mut posts = vec![(start, start + FRAME_TIMBER), (end - FRAME_TIMBER, end)];

        wall.level(panel.run, (band.1, above));

        for opening in &panel.openings {
          let hole = opening.hole;

          if hole.low < band.0 - FRAME_TIMBER || hole.low >= band.1 {
            continue;
          }

          let jambs = [
            (hole.from - FRAME_TIMBER, hole.from),
            (hole.to, hole.to + FRAME_TIMBER),
          ];
          let across = (hole.from - FRAME_TIMBER, hole.to + FRAME_TIMBER);

          for jamb in jambs {
            wall.upright(jamb, band);
            posts.push(jamb);
          }

          if hole.high + STUD < band.1 {
            wall.level(across, (hole.high, hole.high + STUD));
          }

          if matches!(opening.fill, Fill::Window(_)) {
            wall.level(across, (hole.low - STUD, hole.low));
          }
        }

        posts.sort_by(|a, b| a.0.total_cmp(&b.0));

        for pair in posts.windows(2) {
          let (from, to) = (pair[0].1, pair[1].0);
          let studs = if studded {
            whole((to - from) / STUD_SPACING)
          } else {
            0
          };

          for stud in 1..=studs {
            let middle = from + (to - from) * real(stud) / real(studs + 1);

            wall.upright((middle - STUD / 2.0, middle + STUD / 2.0), band);
          }
        }

        if studded && band.1 - band.0 > BRACE_REACH {
          let (near, far) = (start + FRAME_TIMBER, end - FRAME_TIMBER);

          wall.brace((near, band.0 + BRACE_REACH), (near + BRACE_REACH, band.0));
          wall.brace((far, band.0 + BRACE_REACH), (far - BRACE_REACH, band.0));
        }
      }

      if let Some((_, slope, half_span)) = panel.gable {
        let rise = half_span * slope;
        let studs = if studded {
          whole(half_span * 2.0 / STUD_SPACING)
        } else {
          0
        };

        for stud in 1..=studs {
          let middle = -half_span + half_span * 2.0 * real(stud) / real(studs + 1);
          let top = eaves + (half_span - middle.abs() - STUD / 2.0) * slope - UNDER_ROOF;

          wall.upright((middle - STUD / 2.0, middle + STUD / 2.0), (eaves, top));
        }

        let level = eaves + rise * COLLAR_SHARE;
        let half = panel.run_at(level, level + STUD).1;

        wall.level((-half, half), (level, level + STUD));
      }

      wall
        .timbers
        .paint(&mut mesh, &self.materials.timber, Shading::Flat);
    }

    mesh
  }
}
