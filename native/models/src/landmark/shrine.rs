//! An open-air shrine: a ring of pillars on a round dais, round a pale obelisk.

use std::f64::consts::{FRAC_PI_4, TAU};

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::{cone, frustum, quad_sheet, tube};

use super::kit::{Coursing, Kit, Section, loft};
use super::palette::{DAIS_STONE, PALE_STONE, STONE_MOTTLE};
use super::shrine_offering::offering;

/// The dais's three steps, lowest first: radius at the foot, radius at the top and the
/// height of the top above the ground, in metres. The first and last are the two discs
/// of `renderer/models/landmarks/shrine.js` (0.24 and 0.5 m high); a step between them
/// makes each rise 0.17 m, which can be walked up.
const STEPS: [(f64, f64, f64); 3] = [(4.4, 4.3, 0.17), (4.0, 3.9, 0.34), (3.6, 3.5, 0.5)];

/// How many pillars stand in the ring. Same value as in shrine.js.
const PILLARS: usize = 6;

/// Radius of the ring of pillars, in metres. Same value as in shrine.js.
const RING: f64 = 2.6;

/// Height of a pillar, base and capital included, in metres. Same value as in
/// shrine.js: about seven diameters, as a Doric column is.
const PILLAR_HEIGHT: f64 = 4.2;

/// A pillar turned on a lathe: (radius, height above the dais), in metres. A square-
/// edged base, a shaft that swells a little a third of the way up (entasis) from the
/// 0.32 m foot to the 0.28 m neck of shrine.js, a flared capital.
const PILLAR_PROFILE: [(f64, f64); 10] = [
  (0.42, 0.0),
  (0.42, 0.14),
  (0.34, 0.22),
  (0.32, 0.3),
  (0.325, 1.5),
  (0.3, 3.0),
  (0.28, 3.85),
  (0.3, 3.92),
  (0.44, 4.08),
  (0.44, PILLAR_HEIGHT),
];

/// Which points of [`PILLAR_PROFILE`] are the foot and the neck of the shaft.
const SHAFT_FOOT: usize = 3;

/// See [`SHAFT_FOOT`].
const SHAFT_NECK: usize = 6;

/// Radius a pillar blocks a walker with, in metres: its base.
const PILLAR_FOOT: f64 = 0.42;

/// How many sides a pillar has up close.
const PILLAR_SIDES: usize = 20;

/// The ring beam the pillars carry, in section: inner radius, outer radius and height,
/// in metres. shrine.js has a 0.34 m band at radius 2.95 and a torus on it; this is the
/// one beam they stood for, centred on the pillars.
const BEAM: (f64, f64, f64) = (2.25, 2.95, 0.4);

/// How many sides the dais and the ring beam have up close.
const ROUND_SIDES: usize = 48;

/// Side of the obelisk's plinth, in metres.
const PLINTH_SIDE: f64 = 1.1;

/// Height of the obelisk's plinth, in metres.
const PLINTH_HEIGHT: f64 = 0.45;

/// Half the diagonal of the obelisk's shaft at its foot and at its shoulder, in metres.
/// shrine.js has a four-sided cone of radius 0.5 at the foot.
const SHAFT: (f64, f64) = (0.5, 0.3);

/// Height of the obelisk's shaft, in metres. With the plinth and the point the obelisk
/// tops out at 6 m, where the four-sided cone of shrine.js does.
const SHAFT_HEIGHT: f64 = 4.5;

/// Height of the obelisk's point, in metres.
const POINT_HEIGHT: f64 = 0.55;

/// Sides of the obelisk.
const OBELISK_SIDES: usize = 4;

/// Colour of the obelisk. Same value as in shrine.js.
const OBELISK: [u8; 3] = [0xf1, 0xe9, 0xc9];

/// Colour of the lowest step. Same value as the lower disc in shrine.js.
const LOW_STEP: [u8; 3] = [0xa9, 0xa5, 0x99];

/// Depth of each step's ring of stones, in metres: a tread and the bed of the step
/// above.
const TREAD: f64 = 0.6;

/// How many flutes a pillar's shaft has, and how deep each is cut, as a share of the
/// shaft's radius: twenty, as the Doric order has.
const FLUTES: usize = 20;

/// See [`FLUTES`].
const FLUTE: f64 = 0.06;

/// How many sides a pillar has for each of the first pass's twenty, so that each flute
/// is cut by four.
const FLUTE_SIDES: usize = 4;

/// Sides of the dais and of the ring over the pillars on the horizon, before the
/// level's own halvings: seven and five there.
const HORIZON_SIDES: (usize, usize) = (56, 40);

/// How much wider than a pillar's foot the card that stands for it on the horizon is:
/// it is seen aslant.
const HORIZON_CARD: f64 = 1.1;

/// Seed of the stones. Any fixed number serves.
const SEED: u32 = 3_101;

/// Builds the shrine. The way in is from the south, between two pillars.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let pale = Paint::new(PALE_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let top = STEPS[STEPS.len() - 1].2;
  let mut below = 0.0;

  if kit.is_horizon() {
    return horizon(kit, &pale, top);
  }

  for (at, (foot, crown, height)) in STEPS.into_iter().enumerate() {
    let color = if at == 0 { LOW_STEP } else { DAIS_STONE };
    let stone = Paint::new(color, Surface::Masonry).mottled(STONE_MOTTLE);
    let middle = (foot + crown) / 2.0 - TREAD / 2.0;

    // Each step: a ring of stones round the body of the dais.
    kit.coursed(
      &Coursing {
        length: TAU * middle,
        base: below,
        height: height - below,
        thickness: TREAD,
        course: height - below,
        stone: 0.9,
        loops: true,
        segments: ROUND_SIDES,
      },
      Coursing::round(middle),
      &stone,
      SEED + u32::try_from(at).unwrap_or(0),
    );
    kit.add(
      &kit.turned(
        &[
          (middle - TREAD / 2.0 + 0.04, 0.0),
          (middle - TREAD / 2.0 + 0.04, height - 0.005),
        ],
        ROUND_SIDES,
      ),
      &stone.toned(0.94),
      Shading::Soft,
    );
    below = height;
  }

  for at in 0..PILLARS {
    // Half a step round from due south, so the south lies between two pillars.
    let turn = TAU * (real(at) + 0.5) / real(PILLARS);
    let foot = Vec3::Z.turned_y(turn) * RING + Vec3::Y * top;

    kit.collide(Collider::round(
      foot.x,
      foot.z,
      PILLAR_FOOT,
      top + PILLAR_HEIGHT,
    ));

    if kit.is_close() {
      // A fluted shaft between a turned base and capital.
      let sections: Vec<Section> = PILLAR_PROFILE
        .iter()
        .map(|&(radius, up)| Section::level(foot + Vec3::Y * up, radius, radius, 0.0))
        .collect();
      let fluted = kit.is_near();

      kit.add(
        &loft(
          &sections,
          kit.sides(PILLAR_SIDES * FLUTE_SIDES).max(8),
          |section, angle| {
            if fluted && (SHAFT_FOOT..=SHAFT_NECK).contains(&section) {
              1.0 - FLUTE * (real(FLUTES) * angle / 2.0).sin().abs()
            } else {
              1.0
            }
          },
        ),
        &pale,
        Shading::Soft,
      );
    } else {
      kit.drum(
        (PILLAR_PROFILE[SHAFT_FOOT].0, PILLAR_PROFILE[SHAFT_NECK].0),
        PILLAR_HEIGHT,
        foot,
        PILLAR_SIDES,
        &pale,
      );
    }
  }

  // The architrave: a ring of twelve stones, two to a bay, under a moulded cornice.
  let (inner, outer, height) = BEAM;
  let under = top + PILLAR_HEIGHT;
  let middle = (inner + outer) / 2.0;

  kit.coursed(
    &Coursing {
      length: TAU * middle,
      base: under,
      height,
      thickness: outer - inner,
      course: height,
      stone: TAU * middle / real(PILLARS * 2),
      loops: true,
      segments: ROUND_SIDES,
    },
    Coursing::round(middle),
    &pale,
    SEED + 7,
  );

  let crown = under + height;
  let cornice = [
    (outer, crown),
    (outer + 0.06, crown + 0.05),
    (outer + 0.1, crown + 0.07),
    (outer + 0.1, crown + 0.13),
    (inner - 0.04, crown + 0.13),
    (inner, crown),
    (outer, crown),
  ];

  kit.add(&kit.turned(&cornice, ROUND_SIDES), &pale, Shading::Soft);

  let stone = Paint::new(OBELISK, Surface::Stone);
  // A four-sided frustum has its corners on the axes; a quarter of a quarter turn
  // squares its faces to them.
  let squared = |height: f64| Frame::IDENTITY.turned_y(FRAC_PI_4).moved(Vec3::Y * height);

  kit.hewn_at(
    [PLINTH_SIDE, PLINTH_HEIGHT, PLINTH_SIDE],
    Vec3::Y * top,
    (0.1, 0.006),
    &pale,
    SEED + 8,
  );
  kit.add(
    &frustum(SHAFT.0, SHAFT.1, SHAFT_HEIGHT, OBELISK_SIDES).placed(&squared(top + PLINTH_HEIGHT)),
    &stone,
    Shading::Flat,
  );
  kit.add(
    &cone(SHAFT.1, POINT_HEIGHT, OBELISK_SIDES)
      .placed(&squared(top + PLINTH_HEIGHT + SHAFT_HEIGHT)),
    &stone,
    Shading::Flat,
  );
  kit.collide(Collider::rect(
    0.0,
    0.0,
    PLINTH_SIDE / 2.0,
    PLINTH_SIDE / 2.0,
    top + SHAFT_HEIGHT,
  ));

  if kit.is_close() {
    offering(
      &mut kit,
      Vec3::new(0.0, top + PLINTH_HEIGHT, PLINTH_SIDE / 2.0),
      top,
      PLINTH_SIDE,
    );
  }

  kit.finish()
}

/// The shrine as it is drawn on the horizon: the dais as one low drum, the ring of
/// stones over the pillars as another, each pillar as an upright card turned so that
/// it is never seen edge-on from a compass point, and the obelisk as a spike.
fn horizon(mut kit: Kit, pale: &Paint, top: f64) -> Model {
  let under = top + PILLAR_HEIGHT;
  let dais = Paint::new(DAIS_STONE, Surface::Masonry);

  // The dais as one drum as wide as its lowest step: its side stands for the steps'
  // risers and its top for their treads, each turned to the light as they are. A cone
  // from the lowest step's foot to the top would face the sky half way and be lit as
  // no step is.
  kit.add(
    &kit.turned(&[(STEPS[0].0, 0.0), (STEPS[0].0, top)], HORIZON_SIDES.0),
    &dais,
    Shading::Soft,
  );
  kit.add(
    &kit.turned(
      &[(BEAM.1, under), (BEAM.1, under + BEAM.2)],
      HORIZON_SIDES.1,
    ),
    pale,
    Shading::Soft,
  );

  for at in 0..PILLARS {
    let turn = TAU * (real(at) + 0.5) / real(PILLARS);
    let foot = Vec3::Z.turned_y(turn) * RING + Vec3::Y * top;
    // Every other card is turned to the other diagonal: a round pillar shows a lit
    // and a shaded half from every side, and a card turned one way is lit from both
    // the south and the east, one turned the other way from neither.
    let diagonal = if at % 2 == 0 { FRAC_PI_4 } else { -FRAC_PI_4 };
    let half = Vec3::X.turned_y(diagonal) * (PILLAR_FOOT * HORIZON_CARD);

    kit.sheet(
      &quad_sheet(foot - half, half * 2.0, Vec3::Y * PILLAR_HEIGHT),
      pale,
    );
    kit.collide(Collider::round(
      foot.x,
      foot.z,
      PILLAR_FOOT,
      top + PILLAR_HEIGHT,
    ));
  }

  kit.add(
    &tube(
      &[
        (Vec3::Y * top, SHAFT.0),
        (
          Vec3::Y * (top + PLINTH_HEIGHT + SHAFT_HEIGHT + POINT_HEIGHT),
          0.0,
        ),
      ],
      3,
    ),
    pale,
    Shading::Flat,
  );
  kit.collide(Collider::rect(
    0.0,
    0.0,
    PLINTH_SIDE / 2.0,
    PLINTH_SIDE / 2.0,
    top + SHAFT_HEIGHT,
  ));
  kit.finish()
}
