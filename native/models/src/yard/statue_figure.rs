//! The statue's figure: a robed man in contrapposto, modelled over oval sections to
//! the sculptors' canon of seven and a half heads.

use std::f64::consts::FRAC_PI_2;

use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading};
use crate::shape::{prism, tube};

use crate::landmark::kit::{Kit, Section, loft};

/// Height of the figure, in metres: 1.9, a little over life size, as a statue set
/// above the eye must be to read as a man.
pub(super) const FIGURE_HEIGHT: f64 = 1.9;

/// Height of the head from chin to crown, in metres. The canon the figure is built
/// to (Lysippos's, the one academic sculptors teach) makes the body seven and a half
/// heads tall: the chin at 6.5 heads, the nipples at 5.5, the navel at 4.5, the
/// crotch at 3.6, the knee at 2; the shoulders two heads wide and the hips one and
/// a half.
const HEAD: f64 = FIGURE_HEIGHT / 7.5;

/// The body under its robe, from the hem to the neck: for each section its height,
/// how far east its middle is, half its width and half its depth, in metres. The
/// weight is on the figure's right leg (the west one), so the hips ride to the west
/// and the chest comes back over them.
const BODY: [(f64, f64, f64, f64); 14] = [
  (0.02, 0.0, 0.33, 0.27),
  (0.1, 0.0, 0.31, 0.25),
  (0.3, 0.0, 0.285, 0.23),
  (0.51, -0.005, 0.26, 0.21),
  (0.75, -0.015, 0.235, 0.19),
  (0.91, -0.03, 0.215, 0.17),
  (1.02, -0.035, 0.2, 0.15),
  (1.14, -0.02, 0.16, 0.125),
  (1.25, 0.0, 0.175, 0.13),
  (1.37, 0.01, 0.2, 0.145),
  (1.48, 0.01, 0.225, 0.13),
  (1.55, 0.005, 0.215, 0.105),
  (1.6, 0.0, 0.09, 0.075),
  (1.66, -0.005, 0.058, 0.06),
];

/// Which section of [`BODY`] is the girdle at the waist: the robe falls in folds
/// below it.
const WAIST: usize = 7;

/// How far the hips and the shoulders are tipped, in radians: the hip of the leg that
/// bears the weight rides high and the shoulder over it drops, which is what
/// contrapposto is.
const TIP: (f64, f64) = (-0.07, 0.06);

/// How deep the robe's folds are at the hem, as a share of its radius, and how many
/// of the two sets of folds go round the figure.
const FOLDS: (f64, f64, f64) = (0.17, 7.0, 11.0);

/// Where the free leg's knee presses the robe out: the angle round the figure (a
/// quarter turn is straight ahead), how wide the swelling is, in radians, and how far
/// it pushes at the knee, as a share of the radius.
const KNEE: (f64, f64, f64) = (1.05, 0.42, 0.17);

/// Which section of [`BODY`] the knee is at.
const KNEE_AT: usize = 3;

/// The head from the chin up: height above the chin, half its width and half its
/// depth, in metres.
const SKULL: [(f64, f64, f64); 8] = [
  (0.005, 0.03, 0.04),
  (0.04, 0.056, 0.078),
  (0.09, 0.075, 0.094),
  (0.125, 0.08, 0.098),
  (0.15, 0.082, 0.1),
  (0.2, 0.077, 0.096),
  (0.235, 0.05, 0.07),
  (0.25, 0.02, 0.03),
];

/// The beard from the cheeks down: height above the chin, how far ahead of the
/// head's middle, half its width and half its depth, in metres. A full beard cut
/// square a hand below the chin, as a scholar's or a king's is carved.
const BEARD: [(f64, f64, f64, f64); 6] = [
  (0.06, 0.035, 0.068, 0.06),
  (0.03, 0.045, 0.066, 0.062),
  (0.0, 0.055, 0.062, 0.06),
  (-0.04, 0.065, 0.054, 0.05),
  (-0.08, 0.072, 0.04, 0.036),
  (-0.1, 0.075, 0.02, 0.018),
];

/// Which section of [`SKULL`] is at the eyes, half way up the head, and which at the
/// brow over them.
const EYE_SECTION: usize = 3;

/// Which section of [`SKULL`] is at the brow.
const BROW_SECTION: usize = 4;

/// The eyes: how far each is round from the middle of the face, in radians, how wide
/// its hollow is, in radians, and how deep, as a share of the head's radius there.
const EYES: (f64, f64, f64) = (0.42, 0.2, 0.09);

/// How far the head is turned toward the weight-bearing side, in radians.
const HEAD_TURN: f64 = -0.3;

/// How many sides the body has up close.
const SIDES: usize = 40;

/// The right arm, from inside the shoulder to the hand on the sword's pommel: points in
/// metres and the sleeve's radius at each.
const SWORD_ARM: [(Vec3, f64); 5] = [
  (Vec3::new(-0.15, 1.53, 0.0), 0.03),
  (Vec3::new(-0.225, 1.5, 0.0), 0.072),
  (Vec3::new(-0.275, 1.22, 0.03), 0.058),
  (Vec3::new(-0.21, 1.02, 0.2), 0.056),
  (Vec3::new(-0.17, 0.99, 0.25), 0.074),
];

/// The left arm, bent to hold a book against the chest.
const BOOK_ARM: [(Vec3, f64); 5] = [
  (Vec3::new(0.15, 1.53, 0.0), 0.03),
  (Vec3::new(0.225, 1.5, 0.0), 0.072),
  (Vec3::new(0.3, 1.24, 0.03), 0.058),
  (Vec3::new(0.17, 1.27, 0.17), 0.056),
  (Vec3::new(0.1, 1.31, 0.19), 0.072),
];

/// The sword: where its point rests and where its pommel is, in metres, the width of
/// its blade at the cross, and half the length of the cross. An arming sword with a
/// 32 in blade.
const SWORD: (Vec3, Vec3, f64, f64) = (
  Vec3::new(-0.16, 0.0, 0.31),
  Vec3::new(-0.16, 0.98, 0.265),
  0.055,
  0.1,
);

/// The book: its width, height and thickness, in metres, and where its middle is.
const BOOK: ([f64; 3], Vec3) = ([0.17, 0.23, 0.05], Vec3::new(0.03, 1.2, 0.17));

/// Adds the figure, standing at the origin of the kit's current space and facing
/// south.
pub(super) fn figure(kit: &mut Kit, stone: &Paint) {
  let sides = kit.sides(SIDES).max(5);
  let near = kit.is_near();
  let sections: Vec<Section> = BODY
    .iter()
    .enumerate()
    .map(|(number, &(up, east, across, deep))| {
      let tip = if number <= WAIST { TIP.0 } else { TIP.1 };

      Section {
        at: Vec3::new(east, up, 0.0),
        across: (Vec3::X * across).turned_about(Vec3::Z, tip),
        deep: Vec3::Z * deep,
      }
    })
    .collect();
  let body = loft(&sections, sides, |section, angle| {
    if section > WAIST || !kit.is_close() {
      return 1.0;
    }

    // Folds deepen toward the hem; the knee presses them flat and pushes out.
    let low = 1.0 - crate::number::real(section) / crate::number::real(WAIST + 1);
    let knee = (-((angle - KNEE.0) / KNEE.1).powi(2)).exp();
    let reach = 1.0 - (crate::number::real(section.abs_diff(KNEE_AT)) / 3.0).min(1.0);
    let wave = 0.6 * (FOLDS.1 * angle + 1.9 * low).cos() + 0.4 * (FOLDS.2 * angle + 0.6).cos();
    // A fold of cloth is a sharp ridge between broad hollows, not a sine.
    let folds = wave.signum() * wave.abs().sqrt();

    1.0 + FOLDS.0 * (0.35 + 0.65 * low) * folds * (1.0 - 0.8 * knee * reach) + KNEE.2 * knee * reach
  });

  kit.add(&body, stone, Shading::Round);

  // The head, turned a little, on the neck the body ends in.
  let chin = FIGURE_HEIGHT - HEAD;
  let skull: Vec<Section> = SKULL
    .iter()
    .map(|&(up, across, deep)| {
      Section::level(Vec3::new(-0.005, chin + up, 0.012), across, deep, HEAD_TURN)
    })
    .collect();

  kit.add(
    &loft(&skull, kit.sides(SIDES * 3 / 4).max(5), |section, angle| {
      // The jaw is narrower in front than the skull behind, and the face is flat;
      // the eyes lie in hollows under the brow, which stands out over them.
      let front = angle.sin().max(0.0);
      let eyes = (-((angle - FRAC_PI_2).abs() - EYES.0).powi(2) / (EYES.1 * EYES.1)).exp();

      match section {
        0 | 1 => 1.0 - 0.12 * front,
        EYE_SECTION => 1.0 - 0.04 * front - EYES.2 * eyes,
        BROW_SECTION => 1.0 - 0.04 * front + EYES.2 / 2.0 * eyes,
        _ => 1.0 - 0.04 * front,
      }
    }),
    stone,
    Shading::Round,
  );

  // The beard, from the cheeks down over the chin, turned with the head: the mass
  // that makes a carved head read as a man's face from across a square.
  let forward = Vec3::Z.turned_y(HEAD_TURN);
  let beard: Vec<Section> = BEARD
    .iter()
    .rev()
    .map(|&(up, ahead, across, deep)| {
      Section::level(
        Vec3::new(-0.005, chin + up, 0.012) + forward * ahead,
        across,
        deep,
        HEAD_TURN,
      )
    })
    .collect();

  kit.add(
    &loft(&beard, kit.sides(SIDES / 2).max(5), |_, _| 1.0),
    stone,
    Shading::Round,
  );

  for arm in [SWORD_ARM, BOOK_ARM] {
    kit.add(
      &tube(&arm, kit.sides(SIDES / 3).max(5)),
      stone,
      Shading::Round,
    );
  }

  // The sword: point down before the right foot, both its edges and its cross.
  let (point, pommel, wide, cross) = SWORD;
  let up = (pommel - point).unit_or(Vec3::Y);
  let guard = point.lerp(pommel, 0.82);
  let blade = [
    (-wide / 2.0, 0.0),
    (0.0, -0.012),
    (wide / 2.0, 0.0),
    (0.0, 0.012),
  ];

  kit.add(&prism(&blade, point, guard, Vec3::Z), stone, Shading::Flat);
  kit.add(
    &tube(
      &[
        (guard, 0.018),
        (pommel, 0.016),
        (pommel + up * 0.04, 0.03),
        (pommel + up * 0.07, 0.0),
      ],
      6,
    ),
    stone,
    Shading::Soft,
  );
  kit.beam(
    guard - Vec3::X * cross,
    guard + Vec3::X * cross,
    0.03,
    0.025,
    stone,
  );

  if !kit.is_close() {
    return;
  }

  // The book, the hands, the hair, the nose and the feet under the hem.
  let (size, middle) = BOOK;
  let held = Frame::IDENTITY
    .moved(Vec3::Y * (-size[1] / 2.0))
    .turned_about(Vec3::X, -0.25)
    .turned_y(0.2)
    .moved(middle + Vec3::Y * (size[1] / 2.0));

  kit.timber(size, &held, stone);

  for (wrist, _) in [SWORD_ARM[4], BOOK_ARM[4]] {
    let hand = Frame::IDENTITY
      .scaled(Vec3::new(0.05, 0.04, 0.055))
      .moved(wrist + Vec3::Z * 0.04);

    kit.rock(1.0, 2, 0.1, 5, &hand, stone);
  }

  let hair: Vec<Section> = [
    (0.0, 0.07, 0.085),
    (0.1, 0.085, 0.105),
    (0.2, 0.08, 0.103),
    (0.26, 0.03, 0.04),
  ]
  .iter()
  .map(|&(up, across, deep)| {
    Section::level(
      Vec3::new(-0.005, chin + 0.01 + up, 0.0),
      across,
      deep,
      HEAD_TURN,
    )
  })
  .collect();

  kit.add(
    &loft(&hair, kit.sides(SIDES / 2).max(5), |section, angle| {
      // Hair covers the back and sides and the crown, not the face or the brow.
      if section >= 3 {
        1.0
      } else {
        1.0 - 0.18 * angle.sin().max(0.0)
      }
    }),
    stone,
    Shading::Round,
  );

  if near {
    let face = Vec3::new(-0.005, chin + 0.115, 0.012) + Vec3::Z.turned_y(HEAD_TURN) * 0.092;
    let out = Vec3::Z.turned_y(HEAD_TURN);
    let nose = [(-0.013, 0.0), (0.013, 0.0), (0.0, 0.03)];

    kit.add(
      &prism(
        &nose,
        face - Vec3::Y * 0.03,
        face + Vec3::Y * 0.025 - out * 0.02,
        out,
      ),
      stone,
      Shading::Soft,
    );
  }

  for (east, south, turn) in [(-0.12, 0.25, -0.15), (0.14, 0.2, 0.35)] {
    let foot = Frame::IDENTITY
      .scaled(Vec3::new(0.05, 0.04, 0.11))
      .turned_y(turn)
      .moved(Vec3::new(east, 0.03, south));

    kit.rock(1.0, 2, 0.05, 6, &foot, stone);
  }
}
