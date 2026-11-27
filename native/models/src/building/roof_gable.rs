//! A gabled roof: two slopes with their covering, the triangles of wall under its ends,
//! its ridge and its timbers.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};

use super::building_plan::BuildingPlan;
use super::gable_frame::GableFrame;
use super::lay::pieces_are_laid;
use super::masonry::JOINT_TONE;
use super::roof::{RidgeAxis, RoofForm};
use super::roof_thatch::THATCH_THICKNESS;
use super::roof_units::{BEDDING, RoofSlope, lay_units};
use super::roofing::Roofing;

/// How far a thatched roof overhangs the wall at the eaves, in metres: thatch has no
/// gutter, so it is carried 18 inches out to drip clear of the wall.
const THATCH_OVERHANG: f64 = 0.45;

/// How far a tiled, shingled or stone roof overhangs the wall at the eaves, in metres: a
/// foot.
const TILE_OVERHANG: f64 = 0.3;

/// How far a roof overhangs the gable wall at each end, in metres: the verge.
const VERGE: f64 = 0.25;

/// Thickness of the boards and battens a tiled roof's covering lies on, in metres,
/// square to the slope: inch boards under inch-and-a-half battens.
const DECK_THICKNESS: f64 = 0.06;

/// Thickness of a tiled roof in all, in metres, square to the slope: the deck, the bed
/// the tiles' tails stand on and a tile.
const TILE_THICKNESS: f64 = DECK_THICKNESS + BEDDING + 0.015;

/// Height of the cap along the ridge above the covering, in metres: a ridge tile, or
/// the block ridge of a thatch.
const RIDGE_CAP: f64 = 0.12;

/// The size of timber that must be worth drawing for a roof's carpentry to be drawn, in
/// metres: a rafter's width.
const CARPENTRY_SEEN: f64 = 0.1;

/// How far short of the covering's edge at the eaves a rafter's foot is cut, in metres:
/// 2 inches, so the covering oversails it and drips clear.
const RAFTER_CUT: f64 = 0.05;

/// Mixed into the seed of a roof's covering for each slope.
const SLOPE_SEEDS: [u32; 2] = [0x736c_6f70, 0x736c_6f71];

impl BuildingPlan {
  /// The overhang at the eaves and the thickness of the covering, square to the slope,
  /// for what the roof is covered with.
  fn roof_cover(&self) -> (f64, f64) {
    if self.roofing() == Roofing::Thatch {
      (THATCH_OVERHANG, THATCH_THICKNESS)
    } else {
      (TILE_OVERHANG, TILE_THICKNESS)
    }
  }

  /// The frame of the building's gabled roof, or `None` if its roof is not gabled.
  pub(super) fn gable_frame(&self) -> Option<GableFrame> {
    let RoofForm::Gable {
      ridge,
      pitch_degrees,
    } = self.roof.form
    else {
      return None;
    };
    let (half_width, half_depth) = self.footprint.half_extent();
    let (along, across, half_length, half_span) = match ridge {
      RidgeAxis::AlongX => (Vec3::X, Vec3::Z, half_width, half_depth),
      RidgeAxis::AlongZ => (Vec3::Z, Vec3::X, half_depth, half_width),
    };

    Some(GableFrame {
      along,
      across,
      half_length,
      half_span,
      eaves: self.eaves(),
      pitch: pitch_degrees.to_radians(),
      overhang: self.roof_cover().0,
      verge: VERGE,
    })
  }

  /// The height of the top of a gabled roof above the ground: the eaves, half the span
  /// across the ridge times the slope, the thickness of the covering over the ridge and
  /// its cap. The eaves for any other roof.
  #[must_use]
  pub fn ridge_height(&self) -> f64 {
    match self.gable_frame() {
      Some(frame) => {
        self.eaves() + frame.rise() + self.roof_cover().1 / frame.pitch.cos() + RIDGE_CAP
      }
      None => self.eaves(),
    }
  }

  /// A gabled roof over a rectangular building: the triangles of wall that close its
  /// ends, its covering (a coat of thatch, or a deck with every tile, slate or shake
  /// laid on it), its ridge and, where they can be seen, its timbers. From far off the
  /// covering is one slab with the same outline.
  pub(super) fn gable_roof(&self, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let Some(frame) = self.gable_frame() else {
      return mesh;
    };
    let (rise, reach) = (frame.rise(), frame.reach());
    let (half, wall) = (frame.half_roof(), self.wall_thickness);
    let roofing = self.roofing();
    let lift = self.roof_cover().1 / frame.pitch.cos();
    let slab = |thick: f64| {
      let drop = frame.under(reach);

      [
        (-reach, drop),
        (0.0, rise),
        (reach, drop),
        (reach, drop + thick),
        (0.0, rise + thick),
        (-reach, drop + thick),
      ]
    };

    for end in [-1.0, 1.0] {
      let gable = [(-frame.half_span, 0.0), (frame.half_span, 0.0), (0.0, rise)];
      let (outer, inner) = (end * frame.half_length, end * (frame.half_length - wall));

      mesh.add(
        &frame.bar(&gable, outer.min(inner), outer.max(inner)),
        // A boarded gable's boards run level across it.
        &if self.walls_are_laid(detail) {
          made.wall.toned(JOINT_TONE)
        } else {
          self.wall_paint_from_afar(detail, None)
        }
        .along(frame.across),
        Shading::Flat,
      );
    }

    // Up close the covering is laid piece by piece; farther off it is one surface in
    // the covering's mean tone, on which the renderer draws its own courses.
    let unit = roofing.unit().filter(|_| pieces_are_laid(detail));

    if roofing == Roofing::Thatch && pieces_are_laid(detail) {
      mesh.append(&self.thatch_coat(&frame, detail));
    } else if let Some(unit) = unit {
      let deck = DECK_THICKNESS / frame.pitch.cos();
      let bed = deck + BEDDING / frame.pitch.cos();

      mesh.add(
        &frame.bar(&slab(deck), -half, half),
        &made.boards.along(frame.along),
        Shading::Flat,
      );

      for (side, seed) in [(-1.0, SLOPE_SEEDS[0]), (1.0, SLOPE_SEEDS[1])] {
        let face = frame.slope_face(side, bed);
        let up = face.at(0.0, 1.0, 0.0) - face.at(0.0, 0.0, 0.0);
        let slope = RoofSlope {
          face,
          length: frame.slope_length(),
          run: &|_| (-half, half),
          per_metre: &|_| 1.0,
          up_slope: &move |_| up,
        };

        lay_units(&mut mesh, &slope, &unit, &made.roof, seed, detail);
      }
    } else {
      // A covering with a grain (shingles, boards) runs up each slope to the ridge.
      let (sin, cos) = frame.pitch.sin_cos();

      mesh.add_along(
        &frame.bar(&slab(lift), -half, half),
        &made.roof.toned(roofing.mean_tone()),
        Shading::Flat,
        |point| Vec3::Y * sin - frame.across * (point.dot(frame.across).signum() * cos),
      );
    }

    if roofing != Roofing::Thatch && detail.shows(RIDGE_CAP) {
      mesh.append(&self.ridge_tiles(&frame, rise + lift, RIDGE_CAP, detail));
    }

    if detail.shows(CARPENTRY_SEEN) {
      let thatched = roofing == Roofing::Thatch;
      // A thatch's eaves are cut square to the slope, so its underside starts that far
      // back from the edge; the rafters stop behind it.
      let cut = RAFTER_CUT
        + if thatched {
          THATCH_THICKNESS * frame.pitch.sin()
        } else {
          0.0
        };

      self.gable_timbers(&frame, !thatched, cut, &mut mesh);
    }

    mesh
  }
}
