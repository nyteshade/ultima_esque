//! What an opening in an outside wall is dressed with: a lintel bearing on the wall each
//! side, a relieving arch over it, jamb stones, a weathered sill; or boards cased round.

use crate::detail::Detail;
use crate::mesh::{Mesh, Paint, Shading};
use crate::number::{nearest, real};

use super::building_plan::BuildingPlan;
use super::lay::{Blocked, Tones, bar_on, box_on, prism_by, vary};
use super::materials::WallBuild;
use super::opening::{Fill, WindowFill};
use super::plinth::bar_pieces;
use super::wall_panel::{PanelOpening, WallPanel};

/// Height of a lintel, in metres: an 8-inch stone or oak beam.
pub(super) const LINTEL_HEIGHT: f64 = 0.2;

/// How far a lintel bears on the wall each side of its opening, in metres: 6 inches,
/// the least a mason gives a lintel.
pub(super) const LINTEL_BEARING: f64 = 0.15;

/// Height of a sill at its back, in metres: a 4-inch stone.
pub(super) const SILL_HEIGHT: f64 = 0.1;

/// How far a sill runs past its opening each side, in metres: its horns, built into
/// the jambs.
pub(super) const SILL_HORN: f64 = 0.08;

/// How far a sill stands out from the wall, in metres: 3 inches, to throw water clear.
const SILL_PROUD: f64 = 0.08;

/// How far the front of a sill falls below its back, in metres: weathered at about 1
/// in 3 so rain runs off.
const SILL_FALL: f64 = 0.045;

/// How far a lintel, a jamb stone or an arch stands proud of the wall, in metres.
const DRESSING_PROUD: f64 = 0.04;

/// How far dressings are let into the wall behind its face, in metres.
const DRESSING_BED: f64 = 0.1;

/// The narrowest opening that is given a relieving arch, in metres: a yard. A slit or
/// a small window's lintel carries the wall above without one.
const ARCH_FROM: f64 = 0.85;

/// The rise of a relieving arch, as a share of half its span: a flat segmental arch.
const ARCH_RISE: f64 = 0.32;

/// Depth of a relieving arch's ring of stones, in metres: 9 inches.
const ARCH_RING: f64 = 0.22;

/// Width of one stone of an arch at the ring's middle, in metres.
const VOUSSOIR: f64 = 0.17;

/// The joint between two stones of an arch or of a jamb, in metres.
const DRESSED_JOINT: f64 = 0.01;

/// Height of a jamb stone, in metres.
const JAMB_HEIGHT: f64 = 0.26;

/// How far a jamb's stones run back along the wall from the opening, long and short by
/// turns, in metres.
const JAMB_FACES: (f64, f64) = (0.3, 0.17);

/// Width of the boards cased round an opening in a boarded wall, in metres: a 4-inch
/// architrave.
const CASING: f64 = 0.1;

/// How far a casing board stands proud of a boarded wall, in metres.
const CASING_PROUD: f64 = 0.035;

/// How much darker and lighter than the dressing's paint one dressed stone may be.
const DRESSED_TONES: (f64, f64) = (0.9, 1.06);

impl BuildingPlan {
  /// True when a window is dressed with a projecting sill: a glazed one. A bare slit's
  /// foot is the wall itself.
  fn has_sill(fill: &Fill) -> bool {
    matches!(fill, Fill::Window(WindowFill { glazed: true, .. }))
  }

  /// Everything on a wall's face that the wall's stones or boards are laid round: each
  /// opening, the lintel over it and the sill under it, the gaps between merlons.
  pub(super) fn dressed_holes(&self, panel: &WallPanel) -> Vec<Blocked> {
    let mut holes = panel.holes();

    for opening in &panel.openings {
      let hole = opening.hole;

      match self.materials.build {
        WallBuild::Timber => holes.push(Blocked {
          from: hole.from - CASING,
          to: hole.to + CASING,
          low: hole.low - CASING,
          high: hole.high + CASING,
        }),
        _ => {
          holes.push(Blocked {
            from: hole.from - LINTEL_BEARING,
            to: hole.to + LINTEL_BEARING,
            low: hole.high,
            high: hole.high + LINTEL_HEIGHT,
          });

          if Self::has_sill(&opening.fill) {
            holes.push(Blocked {
              from: hole.from - SILL_HORN,
              to: hole.to + SILL_HORN,
              low: hole.low - SILL_HEIGHT,
              high: hole.low,
            });
          }
        }
      }
    }

    holes
  }

  /// The dressings of every opening in a wall's face. In stone: a lintel, jamb stones
  /// long and short by turns, a relieving arch over the wider openings and a weathered
  /// sill under each glazed window. In mud brick: a timber lintel and a sill. In boards:
  /// a casing all round. A timber frame's openings are framed by its own posts and
  /// rails.
  pub(super) fn opening_dressings(&self, panel: &WallPanel, at: usize, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let mut stones = Tones::new(DRESSED_TONES);
    let seed = self.fabric_seed();

    if made.build == WallBuild::Framed || !detail.shows(DRESSING_PROUD) {
      return mesh;
    }

    for (place, opening) in panel.openings.iter().enumerate() {
      let hole = opening.hole;
      let chance = |what: usize| vary(seed, at * 64 + place, what);

      if made.build == WallBuild::Timber {
        self.casing(panel, opening, &mut mesh);

        continue;
      }

      let lintel = [
        (-DRESSING_BED, hole.high),
        (DRESSING_PROUD, hole.high),
        (DRESSING_PROUD, hole.high + LINTEL_HEIGHT),
        (-DRESSING_BED, hole.high + LINTEL_HEIGHT),
      ];
      let span = (hole.from - LINTEL_BEARING, hole.to + LINTEL_BEARING);
      let paint: &Paint = if made.build == WallBuild::Stone {
        &made.dressing
      } else {
        &made.timber
      };

      mesh.add(
        &bar_on(
          &panel.face,
          &lintel,
          span,
          bar_pieces(panel, span.0, span.1, detail),
        ),
        // A timber lintel is grained along the wall it spans.
        &paint.along(panel.face.at(span.1, hole.high, 0.0) - panel.face.at(span.0, hole.high, 0.0)),
        Shading::Flat,
      );

      if Self::has_sill(&opening.fill) {
        let sill = [
          (-DRESSING_BED, hole.low - SILL_HEIGHT),
          (SILL_PROUD, hole.low - SILL_HEIGHT),
          (SILL_PROUD, hole.low - SILL_FALL),
          (-DRESSING_BED, hole.low),
        ];
        let span = (hole.from - SILL_HORN, hole.to + SILL_HORN);

        mesh.add(
          &bar_on(
            &panel.face,
            &sill,
            span,
            bar_pieces(panel, span.0, span.1, detail),
          ),
          &made.dressing,
          Shading::Flat,
        );
      }

      if made.build != WallBuild::Stone || !detail.shows(DRESSED_JOINT) {
        continue;
      }

      // Jamb stones up each side, long and short by turns.
      let count = nearest((hole.high - hole.low) / JAMB_HEIGHT).max(1);
      let height = (hole.high - hole.low) / real(count);

      for (side, edge) in [(-1.0, hole.from), (1.0, hole.to)] {
        for stone in 0..count {
          let reach = if stone % 2 == 0 {
            JAMB_FACES.0
          } else {
            JAMB_FACES.1
          };
          let far = edge + side * reach;
          let low = hole.low + height * real(stone);
          let block = box_on(
            &panel.face,
            (edge.min(far), edge.max(far)),
            (low + DRESSED_JOINT, low + height),
            (-DRESSING_BED, DRESSING_PROUD),
          );

          stones.put(&block, chance(stone * 2 + usize::from(side > 0.0)));
        }
      }

      let half = (hole.to - hole.from) / 2.0 + LINTEL_BEARING;
      let spring = hole.high + LINTEL_HEIGHT;
      let rise = half * ARCH_RISE;

      if hole.to - hole.from >= ARCH_FROM && spring + rise + ARCH_RING < panel.peak() {
        // A segment of a circle through the two springings and the crown.
        let radius = (half * half + rise * rise) / (2.0 * rise);
        let (middle, centre) = ((hole.from + hole.to) / 2.0, spring + rise - radius);
        let sweep = (half / radius).asin();
        let count = nearest(sweep * 2.0 * radius / VOUSSOIR).max(3) | 1;

        for stone in 0..count {
          let turn = |edge: usize| -sweep + sweep * 2.0 * real(edge) / real(count);
          let (from, to) = (
            turn(stone) + DRESSED_JOINT / 2.0 / radius,
            turn(stone + 1) - DRESSED_JOINT / 2.0 / radius,
          );
          let corner =
            |angle: f64, reach: f64| (middle + reach * angle.sin(), centre + reach * angle.cos());
          let outline = [
            corner(from, radius),
            corner(to, radius),
            corner(to, radius + ARCH_RING),
            corner(from, radius + ARCH_RING),
          ];
          let block = prism_by(
            &outline,
            (-DRESSING_BED, DRESSING_PROUD),
            |along, up, out| panel.face.at(along, up, out),
          );

          stones.put(&block, chance(100 + stone));
        }
      }
    }

    stones.paint(&mut mesh, &made.dressing, Shading::Flat);
    mesh
  }

  /// The boards cased round one opening of a boarded wall: head, sill and two jambs.
  fn casing(&self, panel: &WallPanel, opening: &PanelOpening, mesh: &mut Mesh) {
    let hole = opening.hole;
    let out = (-CASING_PROUD, CASING_PROUD);
    let boards = [
      (
        (hole.from - CASING, hole.to + CASING),
        (hole.high, hole.high + CASING),
      ),
      (
        (hole.from - CASING, hole.to + CASING),
        (hole.low - CASING, hole.low),
      ),
      ((hole.from - CASING, hole.from), (hole.low, hole.high)),
      ((hole.to, hole.to + CASING), (hole.low, hole.high)),
    ];

    for (board, (along, up)) in boards.into_iter().enumerate() {
      // A door has no board under it: its threshold is there.
      if board == 1 && !matches!(opening.fill, Fill::Window(_)) {
        continue;
      }

      // A head or a sill board runs along the wall, a jamb up it.
      let (from, to) = if along.1 - along.0 > up.1 - up.0 {
        ((along.0, up.0), (along.1, up.0))
      } else {
        ((along.0, up.0), (along.0, up.1))
      };
      let way = panel.face.at(to.0, to.1, 0.0) - panel.face.at(from.0, from.1, 0.0);

      mesh.add(
        &box_on(&panel.face, along, up, out),
        &self.materials.timber.along(way),
        Shading::Flat,
      );
    }
  }
}
