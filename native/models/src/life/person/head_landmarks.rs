//! The landmarks of a face: where the brow, the nose, the lips and the cheeks push the
//! skull's surface out or in, so that the head reads as a face rather than a ball.

use crate::math::Vec3;

use super::head_measure::HeadMeasure;

/// How far the brow ridge stands out, in metres.
const BROW_PUSH: f64 = 0.009;
/// How far an eye socket is set in, in metres.
const SOCKET_IN: f64 = 0.010;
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
/// How far the back of the skull stands out, in metres. Measured with the face's own
/// landmarks held to the front of the head, the brow-to-back depth comes to 199 mm, so
/// this is a little less than it was when the nose was denting the back of the skull.
const SKULL_BACK_PUSH: f64 = 0.005;

/// One landmark of the face: where it sits on the head as shares of the half width and
/// half height, how far it spreads, and which way and how far it pushes the surface.
#[derive(Debug, Clone, Copy)]
pub(super) struct Landmark {
  /// Across, as a share of the half width: 0 is the middle of the face.
  pub(super) across: f64,
  /// Up, as a share of the half height: 0 is the middle of the head.
  pub(super) up: f64,
  /// How far the landmark reaches across, as a share of the half width.
  pub(super) spread_across: f64,
  /// How far it reaches up, as a share of the half height.
  pub(super) spread_up: f64,
  /// Which way it pushes the surface, and how far, in metres.
  pub(super) push: Vec3,
}

/// The landmarks of one head, in the order they are summed: the broad shapes first, the
/// small ones after.
pub(super) fn landmarks(measure: &HeadMeasure) -> Vec<Landmark> {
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
      spread_up: 0.08,
      push: Vec3::new(0.0, 0.0, LID_PUSH * 0.6),
    });
    marks.push(Landmark {
      across: eye_across * side,
      up: eye - 0.07,
      spread_across: 0.17,
      spread_up: 0.07,
      push: Vec3::new(0.0, 0.0, LID_PUSH * 0.4),
    });
  }

  marks
}

/// How much one landmark moves the surface at a point, as a share of its push: a bell
/// that falls to nothing at the edge of the landmark's reach.
pub(super) fn share(landmark: &Landmark, across: f64, up: f64) -> f64 {
  let apart = (across - landmark.across) / landmark.spread_across;
  let above = (up - landmark.up) / landmark.spread_up;

  (-(apart * apart) - above * above).exp()
}
