//! A gabled roof: two slopes, the triangles of wall under its ends, and its timbers.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading, Surface};
use crate::number::{nearest, real};
use crate::shape::{cuboid, prism};

use super::building_plan::BuildingPlan;
use super::roof::RidgeAxis;

/// How far a thatched roof overhangs the wall at the eaves, in metres: thatch has no
/// gutter, so it is carried well out to drip clear of the wall.
const THATCH_OVERHANG: f64 = 0.45;

/// How far a tiled, shingled or stone roof overhangs the wall at the eaves, in metres.
const TILE_OVERHANG: f64 = 0.3;

/// How far a roof overhangs the gable wall at each end, in metres: the verge.
const VERGE: f64 = 0.25;

/// Thickness of a coat of thatch, in metres: a foot of long straw.
const THATCH_THICKNESS: f64 = 0.3;

/// Thickness of a tiled roof, tiles on battens on boards, in metres.
const TILE_THICKNESS: f64 = 0.1;

/// Distance down the slope from one course of thatch to the next, in metres.
const THATCH_COURSE: f64 = 0.45;

/// Distance down the slope from one course of tiles to the next, in metres: the gauge a
/// plain 10-inch tile is laid at is 4 inches; courses are drawn in threes.
const TILE_COURSE: f64 = 0.3;

/// How far the lower edge of a course stands proud of the one below, in metres.
const COURSE_LIP: f64 = 0.04;

/// Width and height of the cap along the ridge, in metres: a ridge tile or a roll of
/// thatch.
const RIDGE_CAP: (f64, f64) = (0.3, 0.12);

/// Width and depth of a bargeboard, in metres: the board that covers the roof's edge at
/// a gable.
const BARGEBOARD: (f64, f64) = (0.05, 0.22);

/// Spacing of the pairs of rafters, in metres: 0.6 was usual under thatch; they are
/// drawn at twice that, every other pair.
const RAFTER_SPACING: f64 = 1.2;

/// Width and depth of a rafter, in metres: a 4-by-5-inch timber.
const RAFTER: (f64, f64) = (0.1, 0.12);

/// Spacing of the tie beams that hold the walls together across the building, in
/// metres. Same value as the roof beams in `renderer/interiors/room-shell.js`.
const TIE_SPACING: f64 = 3.0;

/// Side of a tie beam, in metres. Same value as in room-shell.js, less its 0.3 rounded
/// to an 8-inch timber.
const TIE_BEAM: f64 = 0.2;

/// The frame a gabled roof is built in: where it sits and which way its ridge runs.
struct GableFrame {
  /// The direction the ridge runs, one metre long.
  along: Vec3,
  /// Half the length of the building along the ridge, over the walls.
  half_length: f64,
  /// Half the span of the building across the ridge, over the walls.
  half_span: f64,
  /// Height of the eaves above the ground.
  eaves: f64,
  /// Rise per metre of run: the tangent of the pitch.
  slope: f64,
}

impl GableFrame {
  /// A bar along the ridge with the cross-section `outline`, given as (across, up from
  /// the eaves), running `reach` metres each way from the middle.
  fn bar(&self, outline: &[(f64, f64)], from: f64, to: f64) -> crate::shape::Shape {
    let at = |along: f64| self.along * along + Vec3::Y * self.eaves;

    prism(outline, at(from), at(to), Vec3::Y)
  }
}

impl BuildingPlan {
  /// The overhang at the eaves and the thickness of the covering, for what the roof is
  /// covered with.
  fn roof_cover(&self) -> (f64, f64, f64) {
    if self.roof.cover == Surface::Thatch {
      (THATCH_OVERHANG, THATCH_THICKNESS, THATCH_COURSE)
    } else {
      (TILE_OVERHANG, TILE_THICKNESS, TILE_COURSE)
    }
  }

  /// The height of the top of a gabled roof above the ground: the eaves, half the span
  /// across the ridge times the slope, and the thickness of the covering over the ridge.
  /// The eaves for any other roof.
  #[must_use]
  pub fn ridge_height(&self) -> f64 {
    let (half_width, half_depth) = self.footprint.half_extent();

    match self.roof.form {
      super::roof::RoofForm::Gable {
        ridge,
        pitch_degrees,
      } => {
        let half_span = if ridge == RidgeAxis::AlongX {
          half_depth
        } else {
          half_width
        };
        let pitch = pitch_degrees.to_radians();
        let (_, thickness, _) = self.roof_cover();

        self.eaves() + half_span * pitch.tan() + thickness / pitch.cos() + RIDGE_CAP.1
      }
      _ => self.eaves(),
    }
  }

  /// A gabled roof over a rectangular building: the two slopes as one closed slab with
  /// its overhangs, the triangles of wall that close the ends up to it, and, nearer to,
  /// the courses of its covering, a ridge cap, bargeboards, rafters and tie beams.
  pub(super) fn gable_roof(&self, ridge: RidgeAxis, pitch_degrees: f64, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let (half_width, half_depth) = self.footprint.half_extent();
    let (along, half_length, half_span) = match ridge {
      RidgeAxis::AlongX => (Vec3::X, half_width, half_depth),
      RidgeAxis::AlongZ => (Vec3::Z, half_depth, half_width),
    };
    let slope = pitch_degrees.to_radians().tan();
    let frame = GableFrame {
      along,
      half_length,
      half_span,
      eaves: self.eaves(),
      slope,
    };
    let (overhang, thickness, course) = self.roof_cover();
    // The covering's thickness is measured square to the slope; straight up it is more.
    let lift = thickness / pitch_degrees.to_radians().cos();
    let (rise, reach) = (half_span * slope, half_span + overhang);
    let drop = -overhang * slope;
    let slab = [
      (-reach, drop),
      (0.0, rise),
      (reach, drop),
      (reach, drop + lift),
      (0.0, rise + lift),
      (-reach, drop + lift),
    ];
    let wall = self.wall_thickness;

    mesh.add(
      &frame.bar(&slab, -half_length - VERGE, half_length + VERGE),
      &made.roof,
      Shading::Flat,
    );

    for end in [-1.0, 1.0] {
      let gable = [(-half_span, 0.0), (half_span, 0.0), (0.0, rise)];
      let (outer, inner) = (end * half_length, end * (half_length - wall));

      mesh.add(
        &frame.bar(&gable, outer.min(inner), outer.max(inner)),
        &made.wall,
        Shading::Flat,
      );
    }

    if detail.shows(COURSE_LIP) {
      let run = (1.0 + slope * slope).sqrt();
      let courses = nearest(reach * run / course).max(1);

      for side in [-1.0, 1.0] {
        for at in 0..courses {
          // Each course is a wedge lying on the slope, thick at its lower edge.
          let (upper, lower) = (
            reach * real(at) / real(courses),
            reach * real(at + 1) / real(courses),
          );
          let top = |across: f64| rise + lift - across * slope;
          let wedge = [
            (side * upper, top(upper)),
            (side * lower, top(lower)),
            (
              side * (lower + COURSE_LIP * slope / run),
              top(lower) + COURSE_LIP / run,
            ),
          ];

          mesh.add(
            &frame.bar(&wedge, -half_length - VERGE, half_length + VERGE),
            &made.roof.toned(if at % 2 == 0 { 1.0 } else { COURSE_TONE }),
            Shading::Flat,
          );
        }
      }
    }

    if detail.shows(RIDGE_CAP.1) {
      let (half, tall) = (RIDGE_CAP.0 / 2.0, RIDGE_CAP.1);
      let top = rise + lift;
      let cap = [
        (-half, top - half * slope),
        (0.0, top),
        (half, top - half * slope),
        (half, top - half * slope + tall),
        (0.0, top + tall),
        (-half, top - half * slope + tall),
      ];

      mesh.add(
        &frame.bar(&cap, -half_length - VERGE, half_length + VERGE),
        &made.roof.toned(COURSE_TONE),
        Shading::Flat,
      );
    }

    if detail.shows(BARGEBOARD.0) {
      for end in [-1.0, 1.0] {
        let (near, far) = (
          end * (half_length + VERGE),
          end * (half_length + VERGE + BARGEBOARD.0),
        );

        for side in [-1.0, 1.0] {
          let under = |across: f64| rise - across * slope;
          let board = [
            (0.0, under(0.0)),
            (side * reach, under(reach)),
            (side * reach, under(reach) - BARGEBOARD.1),
            (0.0, under(0.0) - BARGEBOARD.1),
          ];

          mesh.add(
            &frame.bar(&board, near.min(far), near.max(far)),
            &made.timber,
            Shading::Flat,
          );
        }
      }
    }

    if detail.shows(RAFTER.0) {
      self.gable_timbers(&frame, &mut mesh);
    }

    mesh
  }

  /// The timbers seen from inside a gabled roof: pairs of rafters under the slopes and
  /// tie beams across the building at the eaves.
  fn gable_timbers(&self, frame: &GableFrame, mesh: &mut Mesh) {
    let inside = frame.half_length - self.wall_thickness;
    let rise = frame.half_span * frame.slope;
    let pairs = nearest(inside * 2.0 / RAFTER_SPACING).max(1);

    for at in 0..pairs {
      let middle = -inside + inside * 2.0 * (real(at) + 0.5) / real(pairs);

      for side in [-1.0, 1.0] {
        let under = |across: f64| rise - across * frame.slope;
        let rafter = [
          (0.0, under(0.0)),
          (side * frame.half_span, under(frame.half_span)),
          (side * frame.half_span, under(frame.half_span) - RAFTER.1),
          (0.0, under(0.0) - RAFTER.1),
        ];

        mesh.add(
          &frame.bar(&rafter, middle - RAFTER.0 / 2.0, middle + RAFTER.0 / 2.0),
          &self.materials.timber,
          Shading::Flat,
        );
      }
    }

    let ties = nearest(inside * 2.0 / TIE_SPACING).max(1);
    let span = frame.half_span - self.wall_thickness;

    for at in 0..ties {
      let middle = -inside + inside * 2.0 * (real(at) + 0.5) / real(ties);
      let across = frame.along.cross(Vec3::Y);
      let corner = |along: f64, side: f64, up: f64| {
        frame.along * (middle + along) + across * (side * span) + Vec3::Y * (frame.eaves + up)
      };
      let (a, b) = (
        corner(-TIE_BEAM / 2.0, -1.0, -TIE_BEAM),
        corner(TIE_BEAM / 2.0, 1.0, 0.0),
      );
      let low = Vec3::new(a.x.min(b.x), a.y, a.z.min(b.z));
      let high = Vec3::new(a.x.max(b.x), b.y, a.z.max(b.z));

      mesh.add(&cuboid(low, high), &self.materials.timber, Shading::Flat);
    }
  }
}

/// How much darker every other course of a roof is, and its ridge: weathering never
/// leaves two courses the same.
const COURSE_TONE: f64 = 0.9;
