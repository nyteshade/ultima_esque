//! A window built in its opening: frame, glazing bars, glass, sill, lintel and shutters.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading, Surface};
use crate::shape::cuboid;

use super::building_plan::BuildingPlan;
use super::footprint::Footprint;
use super::opening::{Opening, WindowFill};

/// Width of a window frame's members, in metres. Same value as the frame in
/// `renderer/interiors/window.js`, near enough: a 3-inch casement frame.
const FRAME_WIDTH: f64 = 0.07;

/// Depth of a window frame, front to back, in metres.
const FRAME_DEPTH: f64 = 0.08;

/// Width of a glazing bar, in metres. Same value as in window.js.
const BAR_WIDTH: f64 = 0.04;

/// Depth of a glazing bar, in metres.
const BAR_DEPTH: f64 = 0.05;

/// Thickness of a pane of glass, in metres: old crown glass in lead was 3 mm; a
/// centimetre is the least that stays a solid at every level of detail.
const GLASS_THICKNESS: f64 = 0.01;

/// How far back from the outside face of a straight wall the glass stands, in metres: a
/// casement is set a hand's breadth into its reveal, out of the driving rain.
const GLASS_SETBACK: f64 = 0.12;

/// How far a stone sill stands out from the wall, in metres, to throw water clear.
const SILL_PROUD: f64 = 0.06;

/// Height of a sill or a lintel stone, in metres.
const SILL_HEIGHT: f64 = 0.1;

/// How much wider than the opening a sill or lintel is at each side, in metres: the
/// bearing a lintel needs on the wall.
const SILL_SHOULDER: f64 = 0.12;

/// How far a sill or lintel is let into the wall behind its face, in metres.
const SILL_BEDDING: f64 = 0.1;

/// How far a lintel stands out from the wall, in metres.
const LINTEL_PROUD: f64 = 0.02;

/// Thickness of a shutter, in metres: an inch board.
const SHUTTER_THICKNESS: f64 = 0.03;

/// The gap between an open shutter and the wall it lies against, in metres: the hinge.
const SHUTTER_GAP: f64 = 0.01;

/// Height above a window's sill of the bar across it, as a share of the window's
/// height. Same value as the transom in window.js, which sits 0.12 of the height above
/// the middle.
const TRANSOM_SHARE: f64 = 0.62;

/// Colour of window glass by day. Same value as `dayPane` for a window seen from
/// outside in `renderer/interiors/build-plan.js`.
const GLASS: [u8; 3] = [0x27, 0x38, 0x4a];

/// Colour of shutters. Same value as `shutters` in `renderer/interiors/yard/building.js`.
const SHUTTER_GREEN: [u8; 3] = [0x4f, 0x6a, 0x4a];

impl BuildingPlan {
  /// Where the glass of a window stands, as a distance out from the origin of the
  /// opening's frame. In a straight wall, set back from the outside face; in a round
  /// tower, on the chord across the inside face, the one place a flat pane meets both
  /// jambs of an opening whose sides splay.
  fn glass_plane(&self, opening: &Opening) -> f64 {
    let (_, ahead) = self.opening_reach(opening);

    match self.footprint {
      Footprint::Round { .. } => FRAME_DEPTH / 2.0,
      Footprint::Rect { .. } => (ahead - GLASS_SETBACK).max(0.0),
    }
  }

  /// A window in the frame of its opening (x along the wall, y up from its sill, z out).
  /// A glazed window gets a timber frame, a cross of glazing bars, a pane of glass, a
  /// stone sill and lintel and, if it has them, shutters folded back on the wall. An
  /// unglazed slit gets only its lintel. The horizon level has no openings.
  pub(super) fn window_mesh(&self, opening: &Opening, fill: &WindowFill, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let (half, height) = (opening.width / 2.0, opening.height);
    let (_, ahead) = self.opening_reach(opening);
    let plane = self.glass_plane(opening);

    if detail.lod == Lod::Horizon {
      return mesh;
    }

    if self.is_outside(opening) && detail.shows(SILL_HEIGHT) {
      let lintel = cuboid(
        Vec3::new(-half - SILL_SHOULDER, height, ahead - SILL_BEDDING),
        Vec3::new(
          half + SILL_SHOULDER,
          height + SILL_HEIGHT,
          ahead + LINTEL_PROUD,
        ),
      );

      mesh.add(&lintel, &made.dressing, Shading::Flat);

      if fill.glazed {
        let sill = cuboid(
          Vec3::new(-half - SILL_SHOULDER, -SILL_HEIGHT, ahead - SILL_BEDDING),
          Vec3::new(half + SILL_SHOULDER, 0.0, ahead + SILL_PROUD),
        );

        mesh.add(&sill, &made.dressing, Shading::Flat);
      }
    }

    if !fill.glazed {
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
      let members = [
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

      for (left, bottom, right, top) in members {
        let member = cuboid(Vec3::new(left, bottom, back), Vec3::new(right, top, front));

        mesh.add(&member, &made.joinery, Shading::Flat);
      }

      if detail.shows(BAR_WIDTH) {
        let (back, front) = (plane - BAR_DEPTH / 2.0, plane + BAR_DEPTH / 2.0);
        let across = height * TRANSOM_SHARE;
        let bars = [
          (
            -BAR_WIDTH / 2.0,
            FRAME_WIDTH,
            BAR_WIDTH / 2.0,
            height - FRAME_WIDTH,
          ),
          (
            -half + FRAME_WIDTH,
            across,
            -BAR_WIDTH / 2.0,
            across + BAR_WIDTH,
          ),
          (
            BAR_WIDTH / 2.0,
            across,
            half - FRAME_WIDTH,
            across + BAR_WIDTH,
          ),
        ];

        for (left, bottom, right, top) in bars {
          let bar = cuboid(Vec3::new(left, bottom, back), Vec3::new(right, top, front));

          mesh.add(&bar, &made.joinery, Shading::Flat);
        }
      }
    }

    if fill.shutters && self.is_outside(opening) && detail.shows(SHUTTER_THICKNESS) {
      let shutter = Paint::new(SHUTTER_GREEN, Surface::Wood);
      let (back, front) = (ahead + SHUTTER_GAP, ahead + SHUTTER_GAP + SHUTTER_THICKNESS);

      for side in [-1.0, 1.0] {
        let (near, far) = (
          side * (half + SILL_SHOULDER),
          side * (half + SILL_SHOULDER + half),
        );
        let board = cuboid(
          Vec3::new(near.min(far), 0.0, back),
          Vec3::new(near.max(far), height, front),
        );

        mesh.add(&board, &shutter, Shading::Flat);
      }
    }

    mesh
  }
}
