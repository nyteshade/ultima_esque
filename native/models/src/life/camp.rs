//! A traveller's camp for the night: the fire's logs in a ring of stones, a ridge tent
//! and a bedroll. The flame is a living thing of its own (`LifeKind::Flame`), which the
//! game stretches as the fire burns.

use crate::detail::{Detail, Modelled};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::real;
use crate::shape::{frustum, lump, prism};

use super::sculpt::limb;

/// A camp, with its fire at the origin and its tent behind and to the side, as
/// `lightCampfire` in campfire.js lays it out: the tent's middle at (1.9, -1.3) turned a
/// quarter of a right angle, the bedroll at (-1.3, -0.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Camp;

/// The three logs crossed on the fire: half their length, radius, height of their middle
/// and the turn of each. Same as the browser's three logs of 0.8 m at 0, 1.05 and 2.1.
const LOG: (f64, f64, f64) = (0.4, 0.065, 0.07);
/// See [`LOG`].
const LOG_TURNS: [f64; 3] = [0.0, 1.05, 2.1];

/// The ring of stones round the fire: how many, the ring's radius and each stone's.
const STONES: (usize, f64, f64) = (9, 0.46, 0.1);
/// How far a stone stands out of round, and its seed.
const STONE_LUMP: (f64, u32) = (0.25, 0x6361_6d70);

/// The bed of ash under the fire: its radius and depth.
const ASH: (f64, f64) = (0.36, 0.02);

/// The tent: its end as (side, up), its length, where its middle is and its turn. The
/// browser's tent is a four-sided cone 1.05 m out and 1.25 m tall, stretched to 1.5 long.
const TENT_END: [(f64, f64); 3] = [(-0.95, 0.0), (0.95, 0.0), (0.0, 1.2)];
/// See [`TENT_END`].
const TENT_LENGTH: f64 = 2.2;
/// See [`TENT_END`].
const TENT_AT: Vec3 = Vec3::new(1.9, 0.0, -1.3);
/// See [`TENT_END`].
const TENT_TURN: f64 = std::f64::consts::FRAC_PI_4;
/// The poles at each end of the ridge, standing a little proud of it, and their radius.
const POLE: (f64, f64) = (1.32, 0.025);

/// The bedroll: its middle, half its length, its radius and its turn.
const BEDROLL: (Vec3, f64, f64, f64) = (Vec3::new(-1.3, 0.13, -0.9), 0.38, 0.13, 0.5);

/// Charred wood, oiled tent cloth, a blanket's wool, stone and ash. The wood and cloth
/// are the browser camp's, `#3a2a1c` and `#9a8a66`; the bedroll `#6a4a3a`.
const CHARRED: [u8; 3] = [0x3a, 0x2a, 0x1c];
/// See [`CHARRED`].
const TENT_CLOTH: [u8; 3] = [0x9a, 0x8a, 0x66];
/// See [`CHARRED`].
const BLANKET: [u8; 3] = [0x6a, 0x4a, 0x3a];
/// See [`CHARRED`].
const FIELD_STONE: [u8; 3] = [0x7a, 0x76, 0x6e];
/// See [`CHARRED`].
const ASHES: [u8; 3] = [0x4a, 0x46, 0x42];

impl Modelled for Camp {
  fn model(&self, detail: Detail) -> Model {
    let mut model = Model::new();
    let (half, radius, height) = LOG;
    let wood = Paint::new(CHARRED, Surface::Bark);

    for turn in LOG_TURNS {
      let along = Vec3::new(turn.cos(), 0.0, turn.sin()) * half;
      let middle = Vec3::new(0.0, height, 0.0);

      model.solid.add(
        &limb(
          &detail,
          &[(middle - along, radius), (middle + along, radius * 0.85)],
          8,
        ),
        &wood,
        Shading::Round,
      );
    }

    let (count, ring, size) = STONES;
    let (lumpiness, seed) = STONE_LUMP;
    let stone = Paint::new(FIELD_STONE, Surface::Stone).mottled(0.15);

    for at in 0..count {
      let turn = std::f64::consts::TAU * real(at) / real(count);

      model.solid.add(
        &lump(
          size,
          detail.cuts(2),
          lumpiness,
          seed + u32::try_from(at).unwrap_or(0),
        )
        .moved(Vec3::new(turn.cos() * ring, size * 0.4, turn.sin() * ring)),
        &stone,
        Shading::Round,
      );
    }

    model.solid.add(
      &frustum(ASH.0, ASH.0 * 0.9, ASH.1, detail.sides(16)),
      &Paint::new(ASHES, Surface::Earth),
      Shading::Soft,
    );

    let place = Frame::IDENTITY.turned_y(TENT_TURN).moved(TENT_AT);
    let half_length = TENT_LENGTH / 2.0;
    let cloth = Paint::new(TENT_CLOTH, Surface::Cloth).shaded(0.2);

    model.solid.add(
      &prism(
        &TENT_END,
        Vec3::new(0.0, 0.0, -half_length),
        Vec3::new(0.0, 0.0, half_length),
        Vec3::Y,
      )
      .placed(&place),
      &cloth,
      Shading::Flat,
    );

    for end in [-half_length, half_length] {
      model.solid.add(
        &limb(
          &detail,
          &[
            (Vec3::new(0.0, 0.0, end * 1.02), POLE.1),
            (Vec3::new(0.0, POLE.0, end * 1.02), POLE.1),
          ],
          6,
        )
        .placed(&place),
        &wood,
        Shading::Round,
      );
    }

    let (at, half_roll, roll_radius, roll_turn) = BEDROLL;
    let along = Vec3::new(roll_turn.sin(), 0.0, roll_turn.cos()) * half_roll;

    model.solid.add(
      &limb(
        &detail,
        &[(at - along, roll_radius), (at + along, roll_radius)],
        12,
      ),
      &Paint::new(BLANKET, Surface::Cloth),
      Shading::Round,
    );

    model
  }
}
