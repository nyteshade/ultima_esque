//! A pointed cap: a cone on a round tower, a pyramid on a square one, covered piece by
//! piece and ending in a finial.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};
use crate::number::{nearest, real};
use crate::shape::{Shape, lathe, tube};

use super::building_plan::BuildingPlan;
use super::footprint::Footprint;
use super::lay::{Face, outward, pieces_are_laid, rod};
use super::roof_caps::CAP_SIDES;
use super::roof_units::{BEDDING, RoofSlope, lay_units};
use super::roofing::Roofing;
use super::shell::LEAST_ROUND_SIDES;

/// How far a tower's cap overhangs its wall, in metres: a foot.
const CAP_OVERHANG: f64 = 0.3;

/// Height of the finial on a cap's point, in metres: an iron spike with a ball, a yard
/// tall, as weathervanes' spindles are.
const FINIAL_HEIGHT: f64 = 0.9;

/// Radius of a finial's ball, in metres: a fist.
const FINIAL_BALL: f64 = 0.07;

/// Radius of the lead or iron collar that covers the cap's point under the finial, in
/// metres.
const FINIAL_COLLAR: f64 = 0.2;

/// Sides of a finial up close.
const FINIAL_SIDES: usize = 10;

/// Radius of a wooden roll a lead roof's sheets are dressed over, in metres: a 2-inch
/// roll under the lead.
const LEAD_ROLL: f64 = 0.03;

/// Spacing of the rolls of a lead roof at the eaves, in metres: sheets were cast about
/// 2 feet wide.
const LEAD_BAY: f64 = 0.6;

/// Sides of a lead roll up close.
const ROLL_SIDES: usize = 6;

/// Thickness of a hip tile's roll along the edge between two slopes, in metres.
const HIP_ROLL: f64 = 0.18;

/// Mixed into the seed of a cap's covering.
const CAP_SEED: u32 = 0x6361_7073;

impl BuildingPlan {
  /// A pointed cap as a closed solid whose flat underside is the top storey's ceiling,
  /// with its covering laid on it up close: lead in bays between rolls, or tiles,
  /// slates, shakes or flags in courses that narrow to the point.
  pub(super) fn spire_roof(&self, pitch_degrees: f64, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let eaves = self.eaves();
    let pitch = pitch_degrees.to_radians();
    let (sin, cos) = pitch.sin_cos();
    let roofing = self.roofing();
    let unit = roofing
      .unit()
      .filter(|_| roofing != Roofing::Lead && pieces_are_laid(detail));
    let afar = made.roof.toned(roofing.mean_tone());
    let deck = if unit.is_some() { &made.boards } else { &afar };
    let apex = match self.footprint {
      Footprint::Round { top_radius, .. } => {
        let sides = detail.sides(CAP_SIDES).max(LEAST_ROUND_SIDES);
        let reach = top_radius + CAP_OVERHANG;
        let length = reach / cos;

        // Boards and shingles are grained up the cone, toward its apex.
        let apex = Vec3::Y * (eaves + reach * pitch.tan());
        let up_the_cone = move |point: Vec3| (apex - point).unit_or(Vec3::Y);

        mesh.add_along(
          &lathe(&[(reach, eaves), (0.0, eaves + reach * pitch.tan())], sides),
          deck,
          Shading::Soft,
          up_the_cone,
        );

        // The cone as a sheet: the angle round it, the distance up it and out of it.
        // The cone is built with flat sides, whose middles lie inside the true cone by
        // its radius less that radius times the cosine of half a side; the pieces are
        // bedded that much deeper so none floats over a side's middle.
        let sag = reach * (1.0 - (std::f64::consts::PI / real(sides)).cos());
        let face = Face::bent(move |angle, up, out| {
          let lifted = if out < 0.0 { out - sag } else { out };
          let radius = reach - up * cos + (lifted + BEDDING) * sin;
          let height = eaves + up * sin + (lifted + BEDDING) * cos;

          Vec3::new(radius * angle.sin(), height, radius * angle.cos())
        });
        let covered = length - FINIAL_COLLAR / cos;

        if let Some(unit) = unit {
          let slope = RoofSlope {
            face,
            length: covered,
            run: &|_| (0.0, TAU),
            per_metre: &|up| 1.0 / (reach - up * cos),
            up_slope: &up_the_cone,
          };

          lay_units(&mut mesh, &slope, &unit, &made.roof, CAP_SEED, detail);
        } else if roofing == Roofing::Lead && detail.shows(LEAD_ROLL) {
          let rolls = nearest(TAU * reach / LEAD_BAY).max(3);

          for roll in 0..rolls {
            let angle = TAU * real(roll) / real(rolls);
            let path = [
              (face.at(angle, 0.0, 0.0), LEAD_ROLL),
              (face.at(angle, covered, 0.0), LEAD_ROLL),
            ];

            mesh.add(
              &tube(&path, detail.sides(ROLL_SIDES)),
              &made.roof,
              Shading::Soft,
            );
          }
        }

        eaves + reach * pitch.tan()
      }
      Footprint::Rect { width, depth } => {
        let (half_width, half_depth) = (width / 2.0 + CAP_OVERHANG, depth / 2.0 + CAP_OVERHANG);
        let top = Vec3::new(0.0, eaves + half_width.min(half_depth) * pitch.tan(), 0.0);
        let corners = [
          Vec3::new(-half_width, eaves, half_depth),
          Vec3::new(half_width, eaves, half_depth),
          Vec3::new(half_width, eaves, -half_depth),
          Vec3::new(-half_width, eaves, -half_depth),
        ];
        let mut pyramid = Shape::new();

        for corner in corners {
          pyramid.point(corner);
        }

        pyramid.point(top);
        pyramid.quad(3, 2, 1, 0);

        for side in 0..4 {
          pyramid.triangle(side, (side + 1) % 4, 4);
        }

        // Boards and shingles are grained up each face, toward the apex.
        mesh.add_along(&outward(pyramid), deck, Shading::Flat, |point| {
          (top - point).unit_or(Vec3::Y)
        });

        for side in 0..4 {
          let (from, to) = (corners[side], corners[(side + 1) % 4]);
          let middle = from.lerp(to, 0.5);
          let along = (to - from).unit_or(Vec3::X);
          let up = (top - middle).unit_or(Vec3::Y);
          let out = along.cross(up).unit_or(Vec3::Y);
          let out = if out.y < 0.0 { -out } else { out };
          let (half, length) = ((to - from).length() / 2.0, (top - middle).length());

          if let Some(unit) = unit {
            let covered = length * (1.0 - FINIAL_COLLAR / half);
            let slope = RoofSlope {
              face: Face::flat(middle + out * BEDDING, along, up, out),
              length: covered,
              run: &|up| (-half * (1.0 - up / length), half * (1.0 - up / length)),
              per_metre: &|_| 1.0,
              up_slope: &move |_| up,
            };

            lay_units(
              &mut mesh,
              &slope,
              &unit,
              &made.roof,
              CAP_SEED + index_of(side),
              detail,
            );
          }

          if detail.shows(HIP_ROLL) {
            mesh.add(
              &rod(from, top, HIP_ROLL),
              &made.roof.toned(HIP_TONE),
              Shading::Flat,
            );
          }
        }

        top.y
      }
    };

    if detail.shows(FINIAL_HEIGHT) {
      let foot = apex - FINIAL_COLLAR * pitch.tan();
      let ball = apex + FINIAL_HEIGHT * BALL_SHARE;
      let finial = lathe(
        &[
          (FINIAL_COLLAR, foot),
          (FINIAL_BALL / 2.0, apex + FINIAL_BALL),
          (FINIAL_BALL / 3.0, ball - FINIAL_BALL),
          (FINIAL_BALL, ball),
          (FINIAL_BALL / 3.0, ball + FINIAL_BALL),
          (0.0, apex + FINIAL_HEIGHT),
        ],
        detail.sides(FINIAL_SIDES),
      );

      mesh.add(&finial, &made.iron, Shading::Soft);
    }

    mesh
  }
}

/// A side of a pyramid as a number to mix into a seed.
fn index_of(side: usize) -> u32 {
  crate::number::index(side)
}

/// Where up a finial its ball sits, as a share of its height.
const BALL_SHARE: f64 = 0.55;

/// How much darker the hip tiles along a pyramid's edges are than its slopes.
const HIP_TONE: f64 = 0.85;
