//! Roofs that are not gabled: a tower's pointed cap, a flat roof, battlements.

use std::f64::consts::{FRAC_PI_4, SQRT_2, TAU};

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Mesh, Shading};
use crate::number::{nearest, real};
use crate::shape::{Lattice, LatticeSide, block, cylinder, frustum, lathe};

use super::building_plan::BuildingPlan;
use super::footprint::Footprint;

/// How far a tower's cap overhangs its wall, in metres.
const CAP_OVERHANG: f64 = 0.3;

/// Thickness of a flat roof or the fighting deck behind battlements, in metres: a foot
/// of timber and beaten earth, or stone flags on joists.
const DECK_THICKNESS: f64 = 0.3;

/// Height of a plain parapet round a flat roof, in metres: knee high, as mud-brick
/// houses have.
const LOW_PARAPET: f64 = 0.45;

/// Height of a battlement's parapet below the gaps, in metres: waist high.
const PARAPET_HEIGHT: f64 = 0.9;

/// Height of a merlon above the parapet, in metres: with the parapet it covers a
/// standing man (1.8 m).
const MERLON_HEIGHT: f64 = 0.9;

/// Width of a merlon, in metres. Castle merlons run 1.2 to 1.5 m.
const MERLON_WIDTH: f64 = 1.2;

/// Width of the gap between merlons, in metres: room to lean out with a bow.
const CRENEL_WIDTH: f64 = 0.8;

/// Thickness of a parapet, in metres. It must stop an arrow, not a ram.
const PARAPET_THICKNESS: f64 = 0.4;

/// Sides of a round tower's cap up close.
const CAP_SIDES: usize = 32;

/// Height of the finial on a cap's point, in metres.
const FINIAL_HEIGHT: f64 = 0.5;

/// Radius of a finial's foot, in metres.
const FINIAL_RADIUS: f64 = 0.06;

impl BuildingPlan {
  /// A pointed cap: a pyramid on a rectangular building, a cone on a round one, as a
  /// closed solid whose flat underside is the top storey's ceiling.
  pub(super) fn cap_roof(&self, pitch_degrees: f64, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let eaves = self.eaves();
    let slope = pitch_degrees.to_radians().tan();
    let apex = match self.footprint {
      Footprint::Rect { width, depth } => {
        let (half_width, half_depth) = (width / 2.0 + CAP_OVERHANG, depth / 2.0 + CAP_OVERHANG);
        let rise = half_width.min(half_depth) * slope;
        // A four-sided cone has its corners on the axes; an eighth of a turn squares it
        // to the walls, and stretching fits it to the outline.
        let frame = Frame::IDENTITY
          .turned_y(FRAC_PI_4)
          .scaled(Vec3::new(half_width * SQRT_2, rise, half_depth * SQRT_2))
          .moved(Vec3::Y * eaves);

        mesh.add(
          &frustum(1.0, 0.0, 1.0, 4).placed(&frame),
          &made.roof,
          Shading::Flat,
        );
        eaves + rise
      }
      Footprint::Round { top_radius, .. } => {
        let reach = top_radius + CAP_OVERHANG;
        let rise = reach * slope;
        let cone = lathe(
          &[(reach, eaves), (0.0, eaves + rise)],
          detail.sides(CAP_SIDES),
        );

        mesh.add(&cone, &made.roof, Shading::Soft);
        eaves + rise
      }
    };

    if detail.shows(FINIAL_RADIUS) {
      let finial = frustum(FINIAL_RADIUS, 0.0, FINIAL_HEIGHT, detail.sides(8));

      mesh.add(
        &finial.moved(Vec3::Y * (apex - FINIAL_RADIUS)),
        &made.iron,
        Shading::Soft,
      );
    }

    mesh
  }

  /// A flat roof: a deck across the top of the walls with a parapet round it, plain or
  /// toothed with merlons. The deck is the top storey's ceiling.
  pub(super) fn deck_roof(&self, toothed: bool, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let eaves = self.eaves();
    let top = eaves
      + if toothed {
        PARAPET_HEIGHT + MERLON_HEIGHT
      } else {
        LOW_PARAPET
      };
    let gaps_from = eaves + PARAPET_HEIGHT;
    let period = MERLON_WIDTH + CRENEL_WIDTH;
    let thick = PARAPET_THICKNESS.min(self.wall_thickness);

    match self.footprint {
      Footprint::Rect { width, depth } => {
        let (half_width, half_depth) = (width / 2.0, depth / 2.0);
        // The deck spans the room, wall to wall, so its top never lies over the wall's.
        let wall = self.wall_thickness;
        let deck = block(width - wall * 2.0, DECK_THICKNESS, depth - wall * 2.0);
        let mut xs = vec![
          -half_width,
          -half_width + thick,
          half_width - thick,
          half_width,
        ];
        let mut zs = vec![
          -half_depth,
          -half_depth + thick,
          half_depth - thick,
          half_depth,
        ];
        // Gaps are spaced evenly along each side, a merlon at every corner.
        let gaps = |half: f64| -> Vec<(f64, f64)> {
          let count = nearest((half * 2.0 - MERLON_WIDTH) / period);

          (0..count)
            .map(|at| {
              let middle = -half + half * 2.0 * (real(at) + 0.5) / real(count.max(1));

              (middle - CRENEL_WIDTH / 2.0, middle + CRENEL_WIDTH / 2.0)
            })
            .collect()
        };
        let toothed = toothed && detail.shows(CRENEL_WIDTH / 2.0);
        let (gaps_x, gaps_z) = if toothed {
          (gaps(half_width), gaps(half_depth))
        } else {
          (Vec::new(), Vec::new())
        };

        xs.extend(gaps_x.iter().flat_map(|&(from, to)| [from, to]));
        zs.extend(gaps_z.iter().flat_map(|&(from, to)| [from, to]));

        let mut ring = Lattice::new(&xs, &[eaves, gaps_from, top], &zs);
        let (all_x, all_z, rise) = (
          (-half_width, half_width),
          (-half_depth, half_depth),
          (eaves, top),
        );

        ring.fill(all_x, rise, (-half_depth, -half_depth + thick));
        ring.fill(all_x, rise, (half_depth - thick, half_depth));
        ring.fill((-half_width, -half_width + thick), rise, all_z);
        ring.fill((half_width - thick, half_width), rise, all_z);

        for &gap in &gaps_x {
          ring.cut(gap, (gaps_from, top), (-half_depth, -half_depth + thick));
          ring.cut(gap, (gaps_from, top), (half_depth - thick, half_depth));
        }

        for &gap in &gaps_z {
          ring.cut((-half_width, -half_width + thick), (gaps_from, top), gap);
          ring.cut((half_width - thick, half_width), (gaps_from, top), gap);
        }

        mesh.add(
          &ring.skin(Vec3::new).shape_of(|_| true),
          &made.wall,
          Shading::Flat,
        );
        mesh.add(
          &deck.moved(Vec3::Y * (eaves - DECK_THICKNESS)),
          &made.dressing,
          Shading::Flat,
        );
      }
      Footprint::Round { top_radius, .. } => {
        let sides = detail.sides(CAP_SIDES);
        let count = nearest(TAU * top_radius / period).max(1);
        let gap = CRENEL_WIDTH / top_radius;
        let toothed = toothed && detail.shows(CRENEL_WIDTH / 2.0);
        let mut angles: Vec<f64> = (0..sides)
          .map(|side| TAU * real(side) / real(sides))
          .collect();
        let middles: Vec<f64> = (0..if toothed { count } else { 0 })
          .map(|at| TAU * (real(at) + 0.5) / real(count))
          .collect();

        angles.extend(middles.iter().flat_map(|&middle| {
          [
            (middle - gap / 2.0).rem_euclid(TAU),
            (middle + gap / 2.0).rem_euclid(TAU),
          ]
        }));

        let band = (top_radius - thick, top_radius);
        let mut ring = Lattice::wrapping(&angles, &[eaves, gaps_from, top], &[band.0, band.1], TAU);

        ring.fill((-1.0, TAU + 1.0), (eaves, top), band);

        for &middle in &middles {
          ring.cut(
            (middle - gap / 2.0, middle + gap / 2.0),
            (gaps_from, top),
            band,
          );
        }

        let skin = ring
          .skin(|angle, height, reach| Vec3::new(reach * angle.sin(), height, reach * angle.cos()));
        let deck = cylinder(top_radius - self.wall_thickness, DECK_THICKNESS, sides);

        // The round faces blend; the flat tops and the sides of the gaps stay crisp.
        mesh.add(
          &skin.shape_of(|face| matches!(face.side, LatticeSide::LowW | LatticeSide::HighW)),
          &made.wall,
          Shading::Soft,
        );
        mesh.add(
          &skin.shape_of(|face| !matches!(face.side, LatticeSide::LowW | LatticeSide::HighW)),
          &made.wall,
          Shading::Flat,
        );
        mesh.add(
          &deck.moved(Vec3::Y * (eaves - DECK_THICKNESS)),
          &made.dressing,
          Shading::Soft,
        );
      }
    }

    mesh
  }
}
