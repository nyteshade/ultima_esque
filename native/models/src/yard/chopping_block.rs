//! A chopping block with an axe struck into it and split logs lying round.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::{cylinder, lathe, prism};

use crate::landmark::kit::{Chance, Kit, ROUND_SIDES};
use crate::landmark::palette::{IRON, TIMBER};

use super::split_log::split_log;

/// Radius and height of the block, in metres: a round of a big elm or oak butt, knee
/// high, so the axe meets the billet level at the bottom of its swing.
const BLOCK: (f64, f64) = (0.3, 0.45);

/// Colour of the block's bark. Same value as the logs in
/// `renderer/interiors/yard/woodpile.js`.
const BARK: [u8; 3] = [0x5a, 0x45, 0x30];

/// Colour of the block's scarred top.
const TOP: [u8; 3] = [0xb8, 0x96, 0x68];

/// Length of the axe's helve, in metres: a 28 in felling axe.
const HELVE: f64 = 0.72;

/// Radius of the helve, in metres.
const HELVE_RADIUS: f64 = 0.017;

/// The axe's head: its length from poll to edge, its depth along the helve at the
/// edge, and its thickness at the poll, in metres. A 3.5 lb head.
const HEAD: (f64, f64, f64) = (0.17, 0.11, 0.032);

/// How far the helve leans from upright, in radians: struck in at a slant.
const LEAN: f64 = 0.6;

/// The split logs lying round the block: metres east and south, the turn in radians,
/// and the radius of the log each was quartered from.
const SPLITS: [(f64, f64, f64, f64); 6] = [
  (0.55, 0.25, 0.4, 0.1),
  (0.7, -0.1, 1.9, 0.09),
  (-0.5, 0.4, 2.6, 0.11),
  (-0.65, -0.2, 0.9, 0.1),
  (0.2, 0.65, 1.3, 0.09),
  (-0.15, -0.6, 2.2, 0.1),
];

/// Length of a split log, in metres: an 18 in billet.
const BILLET: f64 = 0.45;

/// Seed of the logs' colours. Any fixed number serves.
const SEED: u32 = 7_602;

/// Builds the chopping block.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let sides = kit.sides(ROUND_SIDES * 2);
  let (radius, height) = BLOCK;
  let mut chance = Chance::new(SEED, 0);

  kit.collide(Collider::round(0.0, 0.0, radius, height));
  kit.add(
    &lathe(
      &[
        (radius * 1.08, 0.0),
        (radius, height * 0.2),
        (radius * 0.97, height - 0.01),
      ],
      sides,
    ),
    // A round of a trunk: its grain runs up it.
    &Paint::new(BARK, Surface::Bark).mottled(0.1).along(Vec3::Y),
    Shading::Soft,
  );
  kit.add(
    &cylinder(radius * 0.95, 0.012, sides).moved(Vec3::Y * (height - 0.012)),
    &Paint::new(TOP, Surface::Wood).mottled(0.08).along(Vec3::Y),
    Shading::Soft,
  );

  if kit.is_horizon() {
    return kit.finish();
  }

  for (east, south, turn, log) in SPLITS {
    // Each lies on one split face, bark up.
    let frame = Frame::IDENTITY
      .turned_about(Vec3::Z, -std::f64::consts::FRAC_PI_4)
      .turned_about(Vec3::Z, std::f64::consts::FRAC_PI_4)
      .turned_y(turn)
      .moved(Vec3::new(east, 0.0, south));

    split_log(&mut kit, log, BILLET, &frame, chance.tone(0.15));
  }

  // The axe: its edge in the block, its helve leaning to the east.
  let bite = Vec3::new(0.05, height - 0.02, 0.0);
  let along = Vec3::new(LEAN.sin(), LEAN.cos(), 0.0);
  let eye = bite + Vec3::new(-LEAN.cos(), LEAN.sin(), 0.0) * (HEAD.0 * 0.75);

  kit.rod(
    (eye - along * 0.03, HELVE_RADIUS),
    (eye + along * HELVE, HELVE_RADIUS * 1.2),
    ROUND_SIDES,
    &Paint::new(TIMBER, Surface::Wood),
  );

  if kit.shows(HEAD.0) {
    // A wedge from the poll to the edge, carried through the head's thickness.
    let (long, deep, thick) = HEAD;
    let frame = Frame {
      x: Vec3::new(LEAN.cos(), -LEAN.sin(), 0.0),
      y: along,
      z: Vec3::Z,
      origin: eye,
    };
    let section = [
      (-long * 0.25, -thick),
      (long * 0.75, -deep / 2.0),
      (long * 0.75, deep / 2.0),
      (-long * 0.25, thick),
    ];

    kit.place(
      prism(
        &section,
        Vec3::Z * (-thick / 2.0),
        Vec3::Z * (thick / 2.0),
        Vec3::Y,
      ),
      &frame,
      &Paint::new(IRON, Surface::Metal),
      Shading::Flat,
    );
  }

  kit.finish()
}
