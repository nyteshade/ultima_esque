//! The outside face of one wall, as a sheet to dress: where it runs, how high it
//! stands, and what is cut through it.

use std::f64::consts::TAU;

use crate::math::Vec3;

use super::building_plan::BuildingPlan;
use super::footprint::Footprint;
use super::lay::{Blocked, Face};
use super::opening::{Fill, Opening, WallRef};
use super::roof::RoofForm;
use super::roof_caps::{LOW_PARAPET, MERLON_HEIGHT, PARAPET_HEIGHT, crenels, round_crenels};
use super::wall_side::WallSide;

/// An opening as it lies on a wall's outside face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PanelOpening {
  /// The hole itself: its ends along the face and its foot and head above the ground.
  pub(super) hole: Blocked,
  /// What stands in it.
  pub(super) fill: Fill,
}

/// The outside face of one wall of a building: a straight wall of a rectangular one, or
/// the whole round of a tower. Places on it are metres along it (for a straight wall,
/// the same measure an [`Opening`]'s `along` is in; round a tower, metres of arc at the
/// ground's radius from the front, going east), metres above the ground, and metres
/// out of the wall.
pub(super) struct WallPanel<'a> {
  /// The sheet itself.
  pub(super) face: Face<'a>,
  /// Which wall of a rectangular building this is; `None` round a tower.
  pub(super) side: Option<WallSide>,
  /// Where the face starts and ends along itself. A tower's ends meet.
  pub(super) run: (f64, f64),
  /// Height of the top of the wall above the ground, parapet and merlons included.
  pub(super) top: f64,
  /// Under a gable: the height of the eaves, the roof's rise per metre and half its
  /// span. The face then rises to a point under the ridge.
  pub(super) gable: Option<(f64, f64, f64)>,
  /// The doors and windows cut through it.
  pub(super) openings: Vec<PanelOpening>,
  /// The gaps between its merlons, each open upward from the parapet.
  pub(super) crenels: Vec<Blocked>,
}

impl WallPanel<'_> {
  /// Where the face starts and ends along itself for a course between two heights: all
  /// of it below the eaves, narrowing to the ridge under a gable.
  pub(super) fn run_at(&self, low: f64, high: f64) -> (f64, f64) {
    match self.gable {
      Some((eaves, slope, half_span)) if high > eaves => {
        let half = (half_span - (high.max(low) - eaves) / slope).max(0.0);

        (-half, half)
      }
      _ => self.run,
    }
  }

  /// The highest the face reaches: its top, or the point of its gable.
  pub(super) fn peak(&self) -> f64 {
    match self.gable {
      Some((eaves, slope, half_span)) => eaves + half_span * slope,
      None => self.top,
    }
  }

  /// Every hole in the face: the openings and the gaps between the merlons.
  pub(super) fn holes(&self) -> Vec<Blocked> {
    self
      .openings
      .iter()
      .map(|opening| opening.hole)
      .chain(self.crenels.iter().copied())
      .collect()
  }
}

impl BuildingPlan {
  /// The height of the top of the outside walls with whatever parapet the roof has, and
  /// the height the gaps between merlons start at (the same, where there are none).
  fn parapet(&self) -> (f64, f64) {
    let eaves = self.eaves();

    match self.roof.form {
      RoofForm::Battlements => (
        eaves + PARAPET_HEIGHT + MERLON_HEIGHT,
        eaves + PARAPET_HEIGHT,
      ),
      RoofForm::Flat => (eaves + LOW_PARAPET, eaves + LOW_PARAPET),
      _ => (eaves, eaves),
    }
  }

  /// One opening of an outside wall as a hole on its face, given how many of the face's
  /// metres one of the opening's own units along the wall is.
  fn panel_opening(&self, opening: &Opening, scale: f64, half: f64) -> PanelOpening {
    let (low, high) = self.opening_rise(opening);

    PanelOpening {
      hole: Blocked {
        from: opening.along * scale - half,
        to: opening.along * scale + half,
        low,
        high,
      },
      fill: opening.fill,
    }
  }

  /// The outside face of every outside wall: four for a rectangular building, one round
  /// a tower.
  pub(super) fn wall_panels(&self) -> Vec<WallPanel<'_>> {
    let (top, gaps_from) = self.parapet();
    let toothed = matches!(self.roof.form, RoofForm::Battlements);

    match self.footprint {
      Footprint::Rect { width, depth } => WallSide::ALL
        .into_iter()
        .map(|side| {
          let (half_run, reach) = if side.runs_along_x() {
            (width / 2.0, depth / 2.0)
          } else {
            (depth / 2.0, width / 2.0)
          };
          let along = if side.runs_along_x() {
            Vec3::X
          } else {
            Vec3::Z
          };
          let gable = self.gable_frame().and_then(|frame| {
            let gabled = (frame.along == Vec3::X) != side.runs_along_x();

            gabled.then(|| (frame.eaves, frame.slope(), frame.half_span))
          });
          let cut = if toothed {
            crenels(half_run)
          } else {
            Vec::new()
          };

          WallPanel {
            face: Face::flat(side.outward() * reach, along, Vec3::Y, side.outward()),
            side: Some(side),
            run: (-half_run, half_run),
            top,
            gable,
            openings: self
              .openings
              .iter()
              .filter(|opening| opening.wall == WallRef::Outer(side))
              .map(|opening| self.panel_opening(opening, 1.0, opening.width / 2.0))
              .collect(),
            crenels: cut
              .into_iter()
              .map(|(from, to)| Blocked {
                from,
                to,
                low: gaps_from,
                high: top + 1.0,
              })
              .collect(),
          }
        })
        .collect(),
      Footprint::Round { radius, top_radius } => {
        let eaves = self.eaves();
        let face = Face::bent(move |along, up, out| {
          let angle = along / radius;
          let reach = self.radius_at(up.min(eaves)) + out;

          Vec3::new(reach * angle.sin(), up, reach * angle.cos())
        });
        let mut openings = Vec::new();

        for opening in self
          .openings
          .iter()
          .filter(|opening| opening.wall == WallRef::Round)
        {
          let turned = Opening {
            along: opening.along.rem_euclid(TAU),
            ..*opening
          };
          let half = self.half_angle(opening) * radius;
          let hole = self.panel_opening(&turned, radius, half);

          // A hole across the seam at the front is drawn at both ends of the face.
          openings.push(hole);

          for turn in [-TAU * radius, TAU * radius] {
            if hole.hole.from + turn < TAU * radius && hole.hole.to + turn > 0.0 {
              openings.push(PanelOpening {
                hole: Blocked {
                  from: hole.hole.from + turn,
                  to: hole.hole.to + turn,
                  ..hole.hole
                },
                ..hole
              });
            }
          }
        }

        let cut = if toothed {
          round_crenels(top_radius)
        } else {
          Vec::new()
        };

        vec![WallPanel {
          face,
          side: None,
          run: (0.0, TAU * radius),
          top,
          gable: None,
          openings,
          crenels: cut
            .into_iter()
            .map(|(from, to)| Blocked {
              from: from * radius,
              to: to * radius,
              low: gaps_from,
              high: top + 1.0,
            })
            .collect(),
        }]
      }
    }
  }
}
