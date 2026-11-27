//! The coping of a parapet: the capstones on its merlons and the weathered sills of the
//! gaps between them.

use crate::detail::Detail;
use crate::mesh::{Mesh, Shading};

use super::building_plan::BuildingPlan;
use super::lay::bar_on;
use super::plinth::{bar_pieces, runs_between};
use super::roof::RoofForm;
use super::roof_caps::PARAPET_THICKNESS;
use super::wall_panel::WallPanel;

/// Thickness of a coping stone, in metres: 3 inches.
const COPING: f64 = 0.08;

/// How far a coping stone oversails the parapet on each face, in metres: an inch and a
/// half, with a drip, so rain falls clear of the wall.
const COPING_OVERSAIL: f64 = 0.04;

/// How far the sill of a gap between merlons falls toward the outside, in metres.
const SILL_FALL: f64 = 0.03;

impl BuildingPlan {
  /// The coping of a flat roof's parapet: a capstone along the top of a plain parapet or
  /// on each merlon of a battlement, oversailing both faces, and a sill weathered
  /// outward in each gap between merlons. Empty for a roof with no parapet.
  pub(super) fn coping(&self, panels: &[WallPanel], detail: Detail) -> Mesh {
    let mut mesh = Mesh::new();
    let parapet = matches!(self.roof.form, RoofForm::Battlements | RoofForm::Flat);

    // Seen from above a parapet's top is its coping: it is drawn as far off as the
    // parapet's own thickness is seen.
    if !parapet || !detail.shows(PARAPET_THICKNESS) {
      return mesh;
    }

    let thick = PARAPET_THICKNESS.min(self.wall_thickness);
    let (inner, outer) = (-thick - COPING_OVERSAIL, COPING_OVERSAIL);

    for panel in panels {
      let top = panel.top;
      let cap = [
        (inner, top),
        (outer, top),
        (outer, top + COPING),
        (inner, top + COPING),
      ];

      for (from, to) in runs_between(panel, &panel.crenels, top - COPING, top) {
        // A straight wall's coping runs on to the corner, over its neighbour's.
        let (from, to) = if panel.side.is_some() {
          (from - COPING_OVERSAIL, to + COPING_OVERSAIL)
        } else {
          (from, to)
        };
        let stone = bar_on(
          &panel.face,
          &cap,
          (from, to),
          bar_pieces(panel, from, to, detail),
        );

        mesh.add(&stone, &self.materials.dressing, Shading::Flat);
      }

      for gap in &panel.crenels {
        let sill = [
          (inner, gap.low),
          (outer, gap.low - SILL_FALL),
          (outer, gap.low - SILL_FALL + COPING),
          (inner, gap.low + COPING),
        ];
        let stone = bar_on(
          &panel.face,
          &sill,
          (gap.from, gap.to),
          bar_pieces(panel, gap.from, gap.to, detail),
        );

        mesh.add(&stone, &self.materials.dressing, Shading::Flat);
      }
    }

    mesh
  }
}
