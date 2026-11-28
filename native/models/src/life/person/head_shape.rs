//! The skull and the face as one surface: a grid of rings and segments, pushed into
//! shape by named landmarks, and cut into the few colour regions the face has.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::number::real;
use crate::shape::Shape;

use super::super::sculpt::outward;
use super::head_measure::HeadMeasure;

/// Rings from chin to crown up close: enough that the brow, the lips and the chin each
/// fall on a ring of their own.
const NEAR_RINGS: usize = 30;

/// Segments round the head up close: enough that the nose and the eyes are not cut by a
/// segment's edge.
const NEAR_SEGMENTS: usize = 56;

/// How flat the front of the face is: the power the cosine of the angle round from the
/// face is raised to on its way into the depth. One is a ball; under it the face is
/// flatter than a ball and the cheeks come forward.
const FACE_FLATNESS: f64 = 0.62;

/// How round the back of the skull is, as the same power: over one it is fuller than a
/// ball.
const SKULL_ROUNDNESS: f64 = 0.85;

/// How far the brow ridge stands out, in metres.
const BROW_PUSH: f64 = 0.009;
/// How far an eye socket is set in, in metres.
const SOCKET_IN: f64 = 0.012;
/// How far the lid above an eye stands out, in metres.
const LID_PUSH: f64 = 0.005;
/// How far a cheekbone stands out, in metres.
const CHEEK_PUSH: f64 = 0.007;
/// How far the bridge of the nose stands out, in metres.
const BRIDGE_PUSH: f64 = 0.009;
/// How far the tip of the nose stands out, in metres.
const TIP_PUSH: f64 = 0.040;
/// How far a nostril wing stands out, in metres.
const WING_PUSH: f64 = 0.020;
/// How far the groove above the upper lip is set in, in metres.
const PHILTRUM_IN: f64 = 0.003;
/// How far each lip stands out, in metres.
const LIP_PUSH: f64 = 0.008;
/// How far the chin stands out, in metres.
const CHIN_PUSH: f64 = 0.008;
/// How far a jaw's angle stands out, in metres.
const JAW_PUSH: f64 = 0.008;
/// How far a temple is set in, in metres.
const TEMPLE_IN: f64 = 0.008;
/// How far the back of the skull stands out, in metres.
const SKULL_BACK_PUSH: f64 = 0.010;

/// Which colour region a triangle of the face belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Region {
  /// The skin of the face and skull.
  Skin,
  /// The lips, a little redder than the skin.
  Lips,
  /// The cheeks and the tip of the nose, a touch warmer than the rest.
  Warm,
}

/// One landmark of the face: where it sits on the head as shares of the half width and
/// half height, how far it spreads, and which way and how far it pushes the surface.
#[derive(Debug, Clone, Copy)]
struct Landmark {
  /// Across, as a share of the half width: 0 is the middle of the face.
  across: f64,
  /// Up, as a share of the half height: 0 is the middle of the head.
  up: f64,
  /// How far the landmark reaches across, as a share of the half width.
  spread_across: f64,
  /// How far it reaches up, as a share of the half height.
  spread_up: f64,
  /// Which way it pushes the surface, and how far, in metres.
  push: Vec3,
}

/// The landmarks of one head, in the order they are summed: the broad shapes first, the
/// small ones after.
fn landmarks(measure: &HeadMeasure) -> Vec<Landmark> {
  let up = |y: f64| (y - measure.centre.y) / measure.half_height;
  let across = |x: f64| x / measure.half_width;
  let eye = up(measure.eye_line);
  let brow = up(measure.brow_line);
  let nose = up(measure.nose_base);
  let mouth = up(measure.mouth_line);
  let chin = up(measure.chin);
  let eye_across = across(measure.eye_apart);
  let wing_across = across(measure.nose_width / 2.0);
  let mut marks = vec![
    // The back of the skull, fuller than a ball.
    Landmark {
      across: 0.0,
      up: 0.15,
      spread_across: 0.9,
      spread_up: 0.7,
      push: Vec3::new(0.0, 0.0, -SKULL_BACK_PUSH),
    },
    // The temples, set in above and behind the eyes.
    Landmark {
      across: 0.92,
      up: brow + 0.12,
      spread_across: 0.22,
      spread_up: 0.3,
      push: Vec3::new(-TEMPLE_IN, 0.0, 0.0),
    },
    Landmark {
      across: -0.92,
      up: brow + 0.12,
      spread_across: 0.22,
      spread_up: 0.3,
      push: Vec3::new(TEMPLE_IN, 0.0, 0.0),
    },
    // The brow ridge, across the whole forehead.
    Landmark {
      across: 0.0,
      up: brow,
      spread_across: 0.62,
      spread_up: 0.09,
      push: Vec3::new(0.0, 0.0, BROW_PUSH),
    },
    // The cheekbones, out and a little forward.
    Landmark {
      across: 0.66,
      up: eye - 0.2,
      spread_across: 0.24,
      spread_up: 0.16,
      push: Vec3::new(CHEEK_PUSH * 0.5, 0.0, CHEEK_PUSH),
    },
    Landmark {
      across: -0.66,
      up: eye - 0.2,
      spread_across: 0.24,
      spread_up: 0.16,
      push: Vec3::new(-CHEEK_PUSH * 0.5, 0.0, CHEEK_PUSH),
    },
    // The jaw's angle, where the jaw turns up toward the ear.
    Landmark {
      across: 0.86,
      up: chin + 0.22,
      spread_across: 0.2,
      spread_up: 0.22,
      push: Vec3::new(JAW_PUSH, 0.0, 0.0),
    },
    Landmark {
      across: -0.86,
      up: chin + 0.22,
      spread_across: 0.2,
      spread_up: 0.22,
      push: Vec3::new(-JAW_PUSH, 0.0, 0.0),
    },
    // The chin.
    Landmark {
      across: 0.0,
      up: chin + 0.1,
      spread_across: 0.3,
      spread_up: 0.12,
      push: Vec3::new(0.0, 0.0, CHIN_PUSH),
    },
    // The bridge of the nose, from the brow down.
    Landmark {
      across: 0.0,
      up: (brow + nose) / 2.0,
      spread_across: 0.1,
      spread_up: 0.22,
      push: Vec3::new(0.0, 0.0, BRIDGE_PUSH),
    },
    // The tip of the nose.
    Landmark {
      across: 0.0,
      up: nose,
      spread_across: 0.13,
      spread_up: 0.08,
      push: Vec3::new(0.0, 0.0, TIP_PUSH),
    },
    // The nostril wings.
    Landmark {
      across: wing_across,
      up: nose,
      spread_across: 0.1,
      spread_up: 0.06,
      push: Vec3::new(0.0, 0.0, WING_PUSH),
    },
    Landmark {
      across: -wing_across,
      up: nose,
      spread_across: 0.1,
      spread_up: 0.06,
      push: Vec3::new(0.0, 0.0, WING_PUSH),
    },
    // The groove above the upper lip.
    Landmark {
      across: 0.0,
      up: (nose + mouth) / 2.0,
      spread_across: 0.06,
      spread_up: 0.05,
      push: Vec3::new(0.0, 0.0, -PHILTRUM_IN),
    },
    // The upper lip and the lower.
    Landmark {
      across: 0.0,
      up: mouth + 0.045,
      spread_across: 0.3,
      spread_up: 0.04,
      push: Vec3::new(0.0, 0.0, LIP_PUSH),
    },
    Landmark {
      across: 0.0,
      up: mouth - 0.045,
      spread_across: 0.28,
      spread_up: 0.04,
      push: Vec3::new(0.0, 0.0, LIP_PUSH),
    },
  ];

  // The eye sockets, set in under the brow, and the lids above them.
  for side in [-1.0, 1.0] {
    marks.push(Landmark {
      across: eye_across * side,
      up: eye,
      spread_across: 0.2,
      spread_up: 0.12,
      push: Vec3::new(0.0, 0.0, -SOCKET_IN),
    });
    marks.push(Landmark {
      across: eye_across * side,
      up: eye + 0.075,
      spread_across: 0.17,
      spread_up: 0.05,
      push: Vec3::new(0.0, 0.0, LID_PUSH),
    });
    marks.push(Landmark {
      across: eye_across * side,
      up: eye - 0.07,
      spread_across: 0.17,
      spread_up: 0.04,
      push: Vec3::new(0.0, 0.0, LID_PUSH * 0.6),
    });
  }

  marks
}

/// How much one landmark moves the surface at a point, as a share of its push: a bell
/// that falls to nothing at the edge of the landmark's reach.
fn share(landmark: &Landmark, across: f64, up: f64) -> f64 {
  let apart = (across - landmark.across) / landmark.spread_across;
  let above = (up - landmark.up) / landmark.spread_up;

  (-(apart * apart) - above * above).exp()
}

/// The point on the head's surface at `azimuth` radians round from the face and `up` as a
/// share of the half height, pushed by the landmarks: the skull, the face and the jaw as
/// one skin.
fn surface(measure: &HeadMeasure, azimuth: f64, up: f64, marks: &[Landmark]) -> Vec3 {
  let reach = (1.0 - up * up).max(0.0).sqrt();
  let (sin, cos) = azimuth.sin_cos();
  // The face is flatter than a ball and the back of the skull rounder.
  let depth = if cos >= 0.0 {
    cos.powf(FACE_FLATNESS)
  } else {
    -(-cos).powf(SKULL_ROUNDNESS)
  };
  let across = reach * sin;
  let base = Vec3::new(
    measure.half_width * across,
    measure.centre.y + measure.half_height * up,
    measure.centre.z + measure.half_depth * reach * depth,
  );

  marks.iter().fold(base, |point, landmark| {
    point + landmark.push * share(landmark, across, up)
  })
}

/// The point on the head's surface at `azimuth` radians round from the face and `up` as a
/// share of the half height: where a hair lock starts and where it lies.
#[must_use]
pub(super) fn surface_at(measure: &HeadMeasure, azimuth: f64, up: f64) -> Vec3 {
  surface(measure, azimuth, up, &landmarks(measure))
}

/// Which region a point of the face belongs to, from where it lies.
fn region_of(measure: &HeadMeasure, point: Vec3) -> Region {
  let up = (point.y - measure.centre.y) / measure.half_height;
  let across = point.x / measure.half_width;
  let mouth = (measure.mouth_line - measure.centre.y) / measure.half_height;
  let nose = (measure.nose_base - measure.centre.y) / measure.half_height;
  let eye = (measure.eye_line - measure.centre.y) / measure.half_height;
  let half_mouth = measure.mouth_width / 2.0 / measure.half_width;
  let on_face = point.z > measure.centre.z;

  if on_face
    && (up - mouth).abs() < 0.075
    && across.abs() < half_mouth
    && point.z > measure.centre.z + measure.half_depth * 0.5
  {
    return Region::Lips;
  }

  if on_face && (up - nose).abs() < 0.06 && across.abs() < 0.16 {
    return Region::Warm;
  }

  if on_face && (up - (eye - 0.2)).abs() < 0.16 && (0.35..0.85).contains(&across.abs()) {
    return Region::Warm;
  }

  Region::Skin
}

/// The skull and the face, as one closed surface cut into its colour regions: each
/// region is a shape of its own, and the three share their edges exactly.
#[must_use]
pub(super) fn skull(measure: &HeadMeasure, detail: &Detail) -> [Shape; 3] {
  let marks = landmarks(measure);
  let rings = detail.bands(NEAR_RINGS).max(2);
  let segments = detail.sides(NEAR_SEGMENTS);
  let mut shapes = [Shape::new(), Shape::new(), Shape::new()];
  // The corner each region gives each point of the grid, ring by ring.
  let mut placed: [Vec<Vec<u32>>; 3] = [
    vec![Vec::new(); rings + 1],
    vec![Vec::new(); rings + 1],
    vec![Vec::new(); rings + 1],
  ];
  let mut grid: Vec<Vec<Vec3>> = Vec::with_capacity(rings + 1);

  for ring in 0..=rings {
    let up = real(ring) / real(rings) * 2.0 - 1.0;
    let count = if ring == 0 || ring == rings {
      1
    } else {
      segments
    };
    let row: Vec<Vec3> = (0..count)
      .map(|segment| surface(measure, TAU * real(segment) / real(segments), up, &marks))
      .collect();

    for (shape, rows) in shapes.iter_mut().zip(placed.iter_mut()) {
      rows[ring] = row.iter().map(|point| shape.point(*point)).collect();
    }

    grid.push(row);
  }

  for ring in 0..rings {
    let (near, far) = (&grid[ring], &grid[ring + 1]);

    for segment in 0..segments {
      let next = (segment + 1) % segments;
      let corners: [Vec3; 4] = if near.len() == 1 {
        [near[0], far[next], far[segment], far[segment]]
      } else if far.len() == 1 {
        [near[segment], near[next], far[0], far[0]]
      } else {
        [near[segment], near[next], far[next], far[segment]]
      };
      let middle = (corners[0] + corners[1] + corners[2] + corners[3]) * QUARTER;
      let which = match region_of(measure, middle) {
        Region::Skin => 0,
        Region::Lips => 1,
        Region::Warm => 2,
      };
      let rows = &placed[which];
      let shape = &mut shapes[which];

      if near.len() == 1 {
        shape.triangle(rows[ring][0], rows[ring + 1][next], rows[ring + 1][segment]);
      } else if far.len() == 1 {
        shape.triangle(rows[ring][segment], rows[ring][next], rows[ring + 1][0]);
      } else {
        shape.quad(
          rows[ring][segment],
          rows[ring][next],
          rows[ring + 1][next],
          rows[ring + 1][segment],
        );
      }
    }
  }

  shapes.map(outward)
}

/// A quarter, for the middle of four corners.
const QUARTER: f64 = 0.25;
