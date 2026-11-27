//! A scarecrow: two sticks, a sack for a head, an old coat and hat, and straw at the
//! cuffs.

use std::f64::consts::PI;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};

use super::kit::{Kit, ROUND_SIDES, Section, loft};
use super::palette::{POST_BROWN, ROPE, SACKING, STRAW};

/// Height of the post, in metres. Same value as in `renderer/models/scarecrow.js`: a
/// man's height and a hat.
const POST_HEIGHT: f64 = 2.0;

/// Radius of the post, in metres: a hedge stake.
const POST_RADIUS: f64 = 0.04;

/// Height of the cross stick and how far it reaches each way, in metres. Same values
/// as in scarecrow.js: shoulders at 1.42 m, arms spread 1.6 m.
const ARMS: (f64, f64) = (1.42, 0.8);

/// Radius of the cross stick, in metres.
const ARMS_RADIUS: f64 = 0.025;

/// The coat: half its width at the shoulders and at the hem, how far it stands off
/// the post in front and behind at the hem, and the height of its hem, in metres. An
/// old smock, hung on the cross stick and tied at the waist.
const COAT: (f64, f64, f64, f64) = (0.3, 0.36, 0.2, 0.75);

/// How far out along each arm the sleeves reach, in metres, and a sleeve's radius.
const SLEEVE: (f64, f64) = (0.66, 0.075);

/// How deep the coat's folds are, in metres, and how many run round each side.
const FOLDS: (f64, f64) = (0.035, 3.0);

/// How ragged the hem is, in metres: torn, and never mended.
const RAGGED: f64 = 0.09;

/// How the coat's cloth is cut up close: round each side and down.
const CLOTH_CUTS: (usize, usize) = (14, 8);

/// The head, a stuffed sack: (height above the shoulders, half-width, half-depth), in
/// metres, from the tied neck up.
const HEAD: [(f64, f64, f64); 6] = [
  (0.02, 0.05, 0.05),
  (0.08, 0.11, 0.1),
  (0.18, 0.14, 0.13),
  (0.28, 0.13, 0.125),
  (0.35, 0.09, 0.09),
  (0.38, 0.03, 0.03),
];

/// The hat, turned on a lathe: (radius, height above the shoulders) in metres: a
/// felt hat gone shapeless, its brim drooping.
const HAT: [(f64, f64); 7] = [
  (0.3, 0.24),
  (0.26, 0.28),
  (0.15, 0.31),
  (0.14, 0.42),
  (0.1, 0.5),
  (0.03, 0.52),
  (0.0, 0.52),
];

/// Colour of the hat: felt gone brown-black.
const FELT: [u8; 3] = [0x3a, 0x32, 0x2a];

/// How many straws stick out of each cuff, the neck and the hem together up close,
/// and a straw's length and width in metres.
const STRAWS: (usize, f64, f64) = (260, 0.24, 0.012);

/// How much of the wind the coat takes, 0–1.
const COAT_WIND: f64 = 0.7;

/// Colour of the coat. Same value as the smock in scarecrow.js.
const SMOCK: [u8; 3] = [0x6f, 0x6a, 0x8a];

/// Seed of the straws. Any fixed number serves.
const SEED: u32 = 31;

/// Builds the scarecrow, facing south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stick = Paint::new(POST_BROWN, Surface::Bark);
  let coat = Paint::new(SMOCK, Surface::Cloth).blown(Wind::Rising {
    foot: ARMS.0,
    top: COAT.3 - (ARMS.0 - COAT.3) * (1.0 / COAT_WIND - 1.0),
  });
  let shoulders = Vec3::Y * ARMS.0;

  kit.collide(Collider::round(0.0, 0.0, POST_RADIUS * 2.0, POST_HEIGHT));

  if kit.is_horizon() {
    // The post, the arms in their sleeves, the coat and the hatted head, as four bars.
    kit.boxed(
      [POST_RADIUS * 2.0, POST_HEIGHT, POST_RADIUS * 2.0],
      Vec3::ZERO,
      &stick,
    );
    kit.boxed(
      [SLEEVE.0 * 2.0, SLEEVE.1 * 2.0, SLEEVE.1 * 2.0],
      shoulders - Vec3::Y * SLEEVE.1,
      &coat,
    );
    kit.boxed(
      [COAT.1 * 2.0, ARMS.0 - COAT.3, COAT.2],
      Vec3::Y * COAT.3,
      &coat,
    );
    kit.boxed(
      [0.3, 0.5, 0.3],
      shoulders,
      &Paint::new(FELT, Surface::Cloth),
    );

    return kit.finish();
  }
  kit.rod(
    (Vec3::ZERO, POST_RADIUS),
    (Vec3::Y * POST_HEIGHT, POST_RADIUS * 0.8),
    ROUND_SIDES,
    &stick,
  );
  kit.rod(
    (shoulders - Vec3::X * ARMS.1, ARMS_RADIUS),
    (shoulders + Vec3::X * ARMS.1, ARMS_RADIUS),
    ROUND_SIDES,
    &stick,
  );

  // The sleeves, which hold the arms' width at every distance.
  for side in [-1.0, 1.0] {
    kit.rod(
      (shoulders + Vec3::X * (side * COAT.0 * 0.6), SLEEVE.1),
      (
        shoulders + Vec3::new(side * SLEEVE.0, -0.03, 0.0),
        SLEEVE.1 * 0.85,
      ),
      ROUND_SIDES,
      &coat,
    );
  }

  // The coat: a front and a back, hung from the cross stick, fuller toward the hem.
  for face in [-1.0, 1.0] {
    kit.cloth(
      CLOTH_CUTS,
      |across, down| {
        let x = (across * 2.0 - 1.0) * (COAT.0 + (COAT.1 - COAT.0) * down);
        let belly = (PI * across).sin();
        let fold = (PI * FOLDS.1 * across * 2.0).sin() * FOLDS.0 * down;
        let torn = RAGGED * (0.5 + 0.5 * (across * 23.0 + face).sin()) * down.powi(4);

        Vec3::new(
          x,
          ARMS.0 + 0.04 - (ARMS.0 - COAT.3) * down + torn,
          face * (0.03 + (COAT.2 * down + 0.05) * belly + fold),
        )
      },
      &coat,
    );
  }

  // The head and the hat.
  let sack = Paint::new(SACKING, Surface::Cloth).mottled(0.08);
  let sections: Vec<Section> = HEAD
    .iter()
    .map(|&(up, across, deep)| Section::level(shoulders + Vec3::Y * up, across, deep, 0.0))
    .collect();

  kit.add(
    &loft(
      &sections,
      kit.sides(ROUND_SIDES * 2).max(5),
      |section, angle| {
        // The sack is gathered where it is tied.
        if section == 0 {
          1.0 + 0.2 * (7.0 * angle).cos()
        } else {
          1.0
        }
      },
    ),
    &sack,
    Shading::Round,
  );
  kit.place(
    kit.turned(&HAT, ROUND_SIDES * 2),
    &Frame::IDENTITY
      .turned_about(Vec3::X, 0.12)
      .moved(shoulders + Vec3::Y * 0.02),
    &Paint::new(FELT, Surface::Cloth),
    Shading::Soft,
  );

  if kit.is_close() {
    kit.add(
      &crate::shape::torus(0.06, 0.008, 10, 4).moved(shoulders + Vec3::Y * 0.03),
      &Paint::new(ROPE, Surface::Cloth),
      Shading::Soft,
    );
  }

  // Straw at the cuffs and under the hem, at every level but the horizon, fewer and
  // broader farther off: the pale straw is what a scarecrow is known by.
  kit.blades(
    STRAWS.0,
    (STRAWS.1, STRAWS.2),
    |chance| {
      let place = chance.below(3);
      let spot = Vec3::new(chance.about(0.04), chance.about(0.04), chance.about(0.04));

      match place {
        0 => shoulders + Vec3::new(SLEEVE.0 + 0.02, -STRAWS.1 * 0.5, 0.0) + spot,
        1 => shoulders + Vec3::new(-SLEEVE.0 - 0.02, -STRAWS.1 * 0.5, 0.0) + spot,
        _ => Vec3::new(
          chance.about(COAT.1 * 0.7),
          COAT.3 - STRAWS.1 * 0.6,
          chance.about(COAT.2 * 0.6),
        ),
      }
    },
    &Paint::new(STRAW, Surface::Thatch).blown(Wind::Even(0.4)),
    SEED,
  );
  kit.finish()
}
