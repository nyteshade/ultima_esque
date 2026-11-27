//! What grows on an animal's head: horns, a boss, or a stag's or an elk's antlers.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};

use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, limb, tilted_egg};
use super::bones::NECK;
use super::build::{Build, Headgear};
use super::coat::{ANTLER, DARK, PALE_HORN};

/// A horn or a tine: points as (out to the side, up from the head, along the head
/// toward the nose) in metres from where it grows, with the radius at each.
type Course = [(f64, f64, f64, f64)];

/// Cattle's horns: out from the poll, then up and a little forward, to a point.
const CURVED: [(f64, f64, f64, f64); 4] = [
  (0.0, 0.0, 0.0, 0.034),
  (0.12, 0.03, 0.02, 0.026),
  (0.2, 0.1, 0.05, 0.016),
  (0.22, 0.19, 0.09, 0.004),
];

/// An antelope's horns: up and back in a long sweep, ringed along their length.
const RINGED: [(f64, f64, f64, f64); 7] = [
  (0.0, 0.0, 0.0, 0.022),
  (0.015, 0.06, -0.015, 0.02),
  (0.03, 0.12, -0.04, 0.019),
  (0.045, 0.18, -0.07, 0.016),
  (0.06, 0.24, -0.11, 0.012),
  (0.068, 0.29, -0.17, 0.008),
  (0.07, 0.32, -0.24, 0.003),
];

/// How far each ring stands proud of the horn, as a share of its radius.
const RING_PROUD: f64 = 0.18;

/// A musk ox's horns: down from the boss beside the face, then out and up to the tip.
const HOOKED: [(f64, f64, f64, f64); 5] = [
  (0.0, 0.0, 0.0, 0.05),
  (0.1, -0.06, 0.02, 0.042),
  (0.15, -0.16, 0.06, 0.03),
  (0.17, -0.14, 0.14, 0.018),
  (0.16, -0.06, 0.19, 0.006),
];

/// The boss a musk ox's horns grow from, across the brow: half-size.
const BOSS: Vec3 = Vec3::new(0.15, 0.05, 0.09);

/// A stag's antler: the beam up, back and out to its crown, with the brow tine, the
/// tine above it and two points at the crown, each from a point on the beam.
const BEAM: [(f64, f64, f64, f64); 5] = [
  (0.0, 0.0, 0.0, 0.026),
  (0.05, 0.18, -0.05, 0.022),
  (0.12, 0.38, -0.1, 0.018),
  (0.17, 0.56, -0.1, 0.014),
  (0.19, 0.72, -0.03, 0.008),
];
/// A tine of an antler: the place on the beam it grows from, and its own course from
/// there as two points of [`Course`].
type Tine = (usize, [(f64, f64, f64, f64); 2]);

/// See [`BEAM`]: each tine.
const TINES: [Tine; 4] = [
  (0, [(0.0, 0.04, 0.0, 0.016), (0.03, 0.12, 0.22, 0.004)]),
  (1, [(0.0, 0.0, 0.0, 0.014), (0.03, 0.08, 0.19, 0.004)]),
  (3, [(0.0, 0.0, 0.0, 0.011), (0.06, 0.14, 0.04, 0.003)]),
  (4, [(0.0, 0.0, 0.0, 0.008), (-0.02, 0.1, -0.06, 0.003)]),
];

/// An elk's antler: a short beam out to the side, the broad palm it opens into (middle,
/// half-size, and how far it rises toward its outer edge in radians), and the points
/// along the palm's edge.
const PALM_BEAM: [(f64, f64, f64, f64); 2] = [(0.0, 0.0, 0.0, 0.035), (0.2, 0.08, -0.02, 0.032)];
/// See [`PALM_BEAM`].
const PALM_AT: Vec3 = Vec3::new(0.42, 0.18, -0.02);
/// See [`PALM_BEAM`].
const PALM: Vec3 = Vec3::new(0.24, 0.035, 0.17);
/// See [`PALM_BEAM`].
const PALM_RISE: f64 = 0.45;
/// See [`PALM_BEAM`]: points along the palm's edge, from front to back.
const PALM_POINTS: [(f64, f64); 5] = [
  (0.3, 0.13),
  (0.4, 0.07),
  (0.5, 0.0),
  (0.58, -0.07),
  (0.62, -0.13),
];
/// How long each point is, and its radius at the root.
const PALM_POINT: (f64, f64) = (0.11, 0.016);

/// Where on the head what grows there starts: out to each side and up from the poll, as
/// shares of the head's half-width.
const GROWS_OUT: f64 = 0.55;
/// See [`GROWS_OUT`].
const GROWS_UP: f64 = 0.7;

/// Sides round a horn up close.
const HORN_SIDES: usize = 10;

/// Whatever grows on the head of an animal built to `build`, whose poll is at `poll`
/// and whose jaw is toward `under`.
pub(super) fn add_headgear(
  mesh: &mut LifeMesh,
  detail: &Detail,
  build: &Build,
  poll: Vec3,
  under: Vec3,
) {
  let hung = Hung::on(NECK);
  // Horns and antlers grow from the top of the skull, which faces away from the jaw;
  // their courses are given in the animal's own up and forward, whatever the face's
  // droop, as they stand on a living head.
  let crown = -under;
  let (up, along) = (Vec3::Y, Vec3::Z);

  for side in [-1.0, 1.0] {
    let from = poll
      + Vec3::new(side * build.head_radius * GROWS_OUT, 0.0, 0.0)
      + crown * (build.head_radius * GROWS_UP);
    let course = |points: &Course| -> Vec<(Vec3, f64)> {
      points
        .iter()
        .map(|&(out, rise, forward, radius)| {
          (
            from + Vec3::new(side * out, 0.0, 0.0) + up * rise + along * forward,
            radius,
          )
        })
        .collect()
    };
    let horn = |points: &Course, color: [u8; 3]| {
      (
        limb(detail, &course(points), HORN_SIDES),
        Paint::new(color, Surface::Plain),
      )
    };

    match build.headgear {
      Headgear::Bare => {}
      Headgear::Curved => {
        let (shape, paint) = horn(&CURVED, PALE_HORN);

        mesh.add(&shape, &paint, Shading::Round, hung);
      }
      Headgear::Ringed => {
        let ringed: Vec<(f64, f64, f64, f64)> = RINGED
          .iter()
          .enumerate()
          .map(|(at, &(out, rise, forward, radius))| {
            let proud = if at % 2 == 1 { 1.0 + RING_PROUD } else { 1.0 };

            (out, rise, forward, radius * proud)
          })
          .collect();
        let (shape, paint) = horn(&ringed, DARK);

        mesh.add(&shape, &paint, Shading::Round, hung);
      }
      Headgear::Boss => {
        let (shape, paint) = horn(&HOOKED, PALE_HORN);

        mesh.add(&shape, &paint, Shading::Round, hung);
      }
      Headgear::Branching => {
        let beam = course(&BEAM);
        let paint = Paint::new(ANTLER, Surface::Bark);

        mesh.add(
          &limb(detail, &beam, HORN_SIDES),
          &paint,
          Shading::Round,
          hung,
        );

        for (on, tine) in TINES {
          if let Some(&(root, _)) = beam.get(on) {
            let path: Vec<(Vec3, f64)> = tine
              .iter()
              .map(|&(out, rise, forward, radius)| {
                (
                  root + Vec3::new(side * out, 0.0, 0.0) + up * rise + along * forward,
                  radius,
                )
              })
              .collect();

            mesh.add(
              &limb(detail, &path, HORN_SIDES / 2),
              &paint,
              Shading::Round,
              hung,
            );
          }
        }
      }
      Headgear::Palmate => {
        let paint = Paint::new(ANTLER, Surface::Bark);
        let (beam, _) = horn(&PALM_BEAM, ANTLER);

        mesh.add(&beam, &paint, Shading::Round, hung);
        mesh.add(
          &tilted_egg(
            detail,
            from + Vec3::new(side * PALM_AT.x, 0.0, 0.0) + up * PALM_AT.y + along * PALM_AT.z,
            PALM,
            Vec3::Z,
            side * PALM_RISE,
            NEAR_CUTS - 1,
          ),
          &paint,
          Shading::Round,
          hung,
        );

        if detail.shows(PALM_POINT.1 * 2.0) {
          for (out, forward) in PALM_POINTS {
            let root =
              from + Vec3::new(side * out, 0.0, 0.0) + up * (out * PALM_RISE) + along * forward;

            mesh.add(
              &limb(
                detail,
                &[(root, PALM_POINT.1), (root + up * PALM_POINT.0, 0.0)],
                HORN_SIDES / 2,
              ),
              &paint,
              Shading::Round,
              hung,
            );
          }
        }
      }
    }
  }

  if build.headgear == Headgear::Boss {
    mesh.add(
      &egg(
        detail,
        poll + crown * (build.head_radius * GROWS_UP),
        BOSS,
        NEAR_CUTS - 1,
      ),
      &Paint::new(PALE_HORN, Surface::Plain),
      Shading::Round,
      hung,
    );
  }
}
