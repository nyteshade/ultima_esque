//! A window built in its opening: frame, mullions and transom, leaded lights, and for a
//! bare slit the splayed cheeks that narrow it to a loop.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading, Surface};
use crate::number::{real, whole};
use crate::shape::{Shape, cuboid};

use super::building_plan::BuildingPlan;
use super::footprint::Footprint;
use super::lay::{Grained, prism_by, rod};
use super::opening::{Opening, WindowFill};

/// Width of a window frame's members, in metres. Same value as the frame in
/// `renderer/interiors/window.js`, near enough: a 3-inch oak frame.
const FRAME_WIDTH: f64 = 0.07;

/// Depth of a window frame, front to back, in metres.
const FRAME_DEPTH: f64 = 0.08;

/// Width of a mullion or a transom, in metres: 2½ inches of oak or stone.
const MULLION: f64 = 0.06;

/// The widest a light (the glass between two mullions) is made, in metres: 18 inches,
/// as wide as a leaded panel stands up to the wind.
const WIDEST_LIGHT: f64 = 0.46;

/// The least height of a window that has a transom across it, in metres.
const TRANSOM_FROM: f64 = 1.5;

/// Height above a window's sill of its transom, as a share of the window's height.
/// Same value as the transom in window.js, which sits 0.12 of the height above the
/// middle.
const TRANSOM_SHARE: f64 = 0.62;

/// Width and height of one quarry, the diamond pane of a leaded light, in metres: 4½
/// by 6½ inches, the usual size from the fifteenth century on.
const QUARRY: (f64, f64) = (0.11, 0.165);

/// Width of a lead came, the strip two quarries are held by, in metres: a third of an
/// inch.
const CAME: f64 = 0.009;

/// How far a came stands proud of the glass each side, in metres.
const CAME_PROUD: f64 = 0.003;

/// Thickness of a pane of glass, in metres: old crown glass in lead was 3 mm; a
/// centimetre is the least that stays a solid at every level of detail.
const GLASS_THICKNESS: f64 = 0.01;

/// How far back from the outside face of a straight wall the glass stands, in metres: a
/// casement is set a hand's breadth into its reveal, out of the driving rain.
const GLASS_SETBACK: f64 = 0.12;

/// Width of an arrow loop at the outside face of the wall, in metres: 2½ inches, wide
/// enough to loose an arrow through and too narrow to be hit.
const LOOP_WIDTH: f64 = 0.06;

/// How far a loop's cheeks are let into the wall beyond the opening's sides, in metres,
/// so that no gap shows where a round tower's opening widens outward.
const CHEEK_BED: f64 = 0.02;

/// Colour of window glass by day. Same value as `dayPane` for a window seen from
/// outside in `renderer/interiors/build-plan.js`.
pub(super) const GLASS: [u8; 3] = [0x27, 0x38, 0x4a];

/// Colour of the lead of a leaded light: dull grey.
const LEAD: [u8; 3] = [0x4e, 0x52, 0x56];

impl BuildingPlan {
  /// Where the glass of a window stands, as a distance out from the origin of the
  /// opening's frame. In a straight wall, set back from the outside face; in a round
  /// tower, on the chord across the inside face, the one place a flat pane meets both
  /// jambs of an opening whose sides splay.
  pub(super) fn glass_plane(&self, opening: &Opening) -> f64 {
    let (_, ahead) = self.opening_reach(opening);

    match self.footprint {
      Footprint::Round { .. } => FRAME_DEPTH / 2.0,
      Footprint::Rect { .. } => (ahead - GLASS_SETBACK).max(0.0),
    }
  }

  /// How many lights a window `width` metres wide is divided into by its mullions: as
  /// few as keep each under [`WIDEST_LIGHT`], and never a multiple of four, so that no
  /// mullion stands a quarter of the way across (where a sash's meeting stile never
  /// was either: three lights or five, as mullioned windows are).
  fn lights(width: f64) -> usize {
    let lights = whole(((width - FRAME_WIDTH * 2.0) / WIDEST_LIGHT).ceil()).max(1);

    if lights.is_multiple_of(4) {
      lights + 1
    } else {
      lights
    }
  }

  /// A window in the frame of its opening (x along the wall, y up from its sill, z out).
  /// A glazed window is one pane across the whole opening behind a timber frame, with
  /// mullions between its lights, a transom if it is tall, and up close the lattice of
  /// lead cames that holds its diamond quarries, and its shutters. An unglazed slit
  /// gets the two splayed cheeks that narrow it to a loop at the outside face. The
  /// horizon level has no openings.
  pub(super) fn window_mesh(&self, opening: &Opening, fill: &WindowFill, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let (half, height) = (opening.width / 2.0, opening.height);
    let plane = self.glass_plane(opening);

    if detail.lod == Lod::Horizon {
      return mesh;
    }

    if !fill.glazed {
      if self.is_outside(opening) && detail.shows(LOOP_WIDTH) {
        mesh.add(&self.loop_cheeks(opening), &made.dressing, Shading::Flat);
      }

      return mesh;
    }

    let glass = Paint::new(
      GLASS,
      if fill.lit {
        Surface::LitGlass
      } else {
        Surface::Glass
      },
    );
    let pane = cuboid(
      Vec3::new(-half, 0.0, plane - GLASS_THICKNESS / 2.0),
      Vec3::new(half, height, plane + GLASS_THICKNESS / 2.0),
    );

    mesh.add(&pane, &glass, Shading::Flat);

    if detail.shows(FRAME_WIDTH) {
      let (back, front) = (plane - FRAME_DEPTH / 2.0, plane + FRAME_DEPTH / 2.0);
      let lights = Self::lights(opening.width);
      let mut members = vec![
        (-half, 0.0, -half + FRAME_WIDTH, height),
        (half - FRAME_WIDTH, 0.0, half, height),
        (-half + FRAME_WIDTH, 0.0, half - FRAME_WIDTH, FRAME_WIDTH),
        (
          -half + FRAME_WIDTH,
          height - FRAME_WIDTH,
          half - FRAME_WIDTH,
          height,
        ),
      ];

      for mullion in 1..lights {
        let x = -half + opening.width * real(mullion) / real(lights);

        members.push((
          x - MULLION / 2.0,
          FRAME_WIDTH,
          x + MULLION / 2.0,
          height - FRAME_WIDTH,
        ));
      }

      if height >= TRANSOM_FROM {
        let across = height * TRANSOM_SHARE;

        // Between the mullions, so no two members share a volume.
        for light in 0..lights {
          let edge = |at: usize| -half + opening.width * real(at) / real(lights);
          let inset = |at: usize| {
            if at == 0 || at == lights {
              FRAME_WIDTH
            } else {
              MULLION / 2.0
            }
          };

          members.push((
            edge(light) + inset(light),
            across,
            edge(light + 1) - inset(light + 1),
            across + MULLION,
          ));
        }
      }

      let mut joinery = Grained::new();

      for (left, bottom, right, top) in members {
        // Each member is grained along its length: a stile's up, a rail's across.
        let way = if right - left > top - bottom {
          Vec3::X
        } else {
          Vec3::Y
        };

        joinery.put(
          &cuboid(Vec3::new(left, bottom, back), Vec3::new(right, top, front)),
          way,
        );
      }

      joinery.paint(&mut mesh, &made.joinery, Shading::Flat);
    }

    if detail.shows(CAME) {
      mesh.add(
        &Self::cames(half, height, plane),
        &Paint::new(LEAD, Surface::Metal),
        Shading::Flat,
      );
    }

    if fill.shutters && self.is_outside(opening) {
      mesh.append(&self.shutters(opening, detail));
    }

    mesh
  }

  /// The lead of a leaded light: two families of slanting cames that cross to hold
  /// diamond quarries, over the whole pane inside its frame. They are set out so that
  /// a quarry's middle lies a quarter of the way across and up the opening, as a
  /// glazier sets out from a centred quarry in the lower light.
  fn cames(half: f64, height: f64, plane: f64) -> Shape {
    let mut lead = Shape::new();
    let slope = QUARRY.1 / QUARRY.0;
    let (left, right) = (-half + FRAME_WIDTH, half - FRAME_WIDTH);
    let (bottom, top) = (FRAME_WIDTH, height - FRAME_WIDTH);
    let datum = (half / 2.0, height / 4.0);
    let thick = GLASS_THICKNESS + CAME_PROUD * 2.0;

    for lean in [-1.0, 1.0] {
      // Each came is the line y = lean * slope * x + offset; those through the datum's
      // quarry lie half a quarry above and below its middle.
      let through = datum.1 - lean * slope * datum.0;
      let at_corners = [left, right].map(|x| lean * slope * x);
      let lowest = bottom - at_corners[0].max(at_corners[1]);
      let highest = top - at_corners[0].min(at_corners[1]);
      let first = ((lowest - through) / QUARRY.1 - 0.5).ceil();
      let count = whole((highest - through) / QUARRY.1 - 0.5 - first) + 1;

      for came in 0..count {
        let offset = through + (first + real(came) + 0.5) * QUARRY.1;
        // Clip the line to the light: between the frame's sides and its head and foot.
        let (enter, leave) = (
          (bottom - offset) / (lean * slope),
          (top - offset) / (lean * slope),
        );
        let (from, to) = (enter.min(leave).max(left), enter.max(leave).min(right));

        if to - from > CAME {
          let end = |x: f64| Vec3::new(x, lean * slope * x + offset, plane);
          let mut bar = rod(end(from), end(to), CAME);

          // A rod is square; a came is as thick as the glass and its two flanges.
          for point in &mut bar.points {
            point.z = plane + (point.z - plane) * thick / CAME;
          }

          lead.merge(&bar);
        }
      }
    }

    lead
  }

  /// The two cheeks of an arrow loop: the opening is as wide as the plan says at the
  /// inside face, where the archer stands, and each cheek closes it to a slot
  /// [`LOOP_WIDTH`] wide at the outside face.
  fn loop_cheeks(&self, opening: &Opening) -> Shape {
    let (behind, ahead) = self.opening_reach(opening);
    let half = opening.width / 2.0;
    // A round tower's opening widens outward along its radii.
    let widened = match self.footprint {
      Footprint::Round { .. } => {
        let inside = self.storey_radius(opening.storey) - self.wall_thickness;
        let chord = inside * self.half_angle(opening).cos();

        half * (chord + ahead) / chord.max(f64::MIN_POSITIVE)
      }
      Footprint::Rect { .. } => half,
    };
    let mut cheeks = Shape::new();

    for side in [-1.0, 1.0] {
      let outline = [
        (side * (half + CHEEK_BED), -behind),
        (side * (widened + CHEEK_BED), ahead),
        (side * LOOP_WIDTH / 2.0, ahead),
        (side * half, -behind),
      ];

      cheeks.merge(&prism_by(&outline, (0.0, opening.height), |x, z, y| {
        Vec3::new(x, y, z)
      }));
    }

    cheeks
  }
}
