//! Building a coconut palm at one level of detail.

use std::f64::consts::TAU;

use rules::color::{lerp, srgb_to_linear};
use world::rng::Mulberry32;

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{nearest, real};
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;
use crate::prop::tree::broadleaf::{BARK_MOTTLE, BARK_SHADE};
use crate::prop::tree::chance::{GOLDEN_ANGLE, any_bearing, between, spoke};
use crate::prop::tree::fit::fit_height;
use crate::prop::tree::palette::{
  COCONUT, PALM_BARK, PALM_FIBRE, PALM_FROND, PALM_FROND_DARK, PALM_FROND_DEAD,
};
use crate::prop::tree::sizes::PALM_HEIGHT;
use crate::prop::tree::timber::{Foot, SUNK, Spot, add_stem, full_width};
use crate::shape::{lathe, lump};

use super::frond::Frond;

/// Height of the top of the trunk, as a share of the palm's height: above it stand the
/// youngest fronds.
const TRUNK_SHARE: f64 = 0.84;

/// Radius of a coconut palm's trunk, in metres: 30 cm through, and hardly less at the
/// top than at breast height, since a palm does not thicken with age.
const TRUNK_RADIUS: f64 = 0.15;

/// The swollen foot of the trunk, the bole: twice the trunk's width at the ground,
/// gone by knee height, and round (a palm has no main roots to gather it into lobes).
const BOLE: Foot = Foot {
  swell: 0.9,
  lobe_reach: 0.0,
  lobes: 1,
  sharpness: 1.0,
  height: 0.3,
  turn: 0.0,
};

/// How far the top of the trunk stands from over its foot, as a share of its height,
/// least and most: coconut palms lean out toward the light and the sea.
const LEAN: (f64, f64) = (0.06, 0.22);

/// Distance between two leaf scars on the trunk, in metres. A coconut palm drops 12 to
/// 14 fronds a year and grows 1 to 1.5 m in that time: a ring every 10 cm.
const RING_SPACING: f64 = 0.1;

/// How far the trunk stands out at a leaf scar's lip, as a share of its radius: a
/// centimetre on a 15 cm trunk.
const RING_SWELL: f64 = 0.07;

/// Sides of the trunk up close.
const TRUNK_SIDES: usize = 16;

/// Joints of the trunk from the middle distance on, where its rings are too fine to
/// show.
const TRUNK_JOINTS: usize = 24;

/// Fronds in the crown, fewest and most: a healthy coconut palm carries 25 to 35.
const FRONDS: (f64, f64) = (24.0, 32.0);

/// Dead fronds hanging against the trunk under the crown.
const DEAD_FRONDS: usize = 3;

/// Length of a frond, in metres, shortest and longest: 4.5 to 6 m.
const FROND_LENGTH: (f64, f64) = (4.5, 5.6);

/// How far above level the youngest frond leaves the crown and how far below it the
/// oldest green one does, in degrees.
const FROND_PITCH: (f64, f64) = (82.0, -35.0);

/// How far a frond bends down along its length, in degrees at its tip, for the
/// youngest and the oldest: the arc that is a palm's whole outline.
const FROND_BEND: (f64, f64) = (25.0, 75.0);

/// The pitch of a dead frond, in degrees: it has folded down against the trunk.
const DEAD_PITCH: f64 = -80.0;

/// Sides of a frond's rachis up close.
const RACHIS_SIDES: usize = 5;

/// Radius and height of the wrap of fibre and old leaf bases at the top of the trunk,
/// in metres: half as wide again as the trunk and a metre deep.
const WRAP: (f64, f64) = (0.24, 1.0);

/// Coconuts under the crown.
const COCONUTS: usize = 12;

/// Half the length and half the width of a coconut in its husk, in metres: 30 cm long
/// and 22 through.
const COCONUT_SIZE: (f64, f64) = (0.15, 0.11);

/// How finely a coconut is cut up close: 320 triangles.
const COCONUT_CUTS: u32 = 2;

/// Fronds drawn on the horizon: the spear, one hanging, and eight round the crown.
const HORIZON_FRONDS: usize = 10;

/// The ages of the fronds of that ring, in turn round the crown: a rising one and a
/// falling one either side of the age whose tip reaches farthest (just past the middle
/// of a frond's life), so that the few fronds drawn cover from the side what they
/// cover from above, and alike from every quarter.
const RING_AGES: [f64; 2] = [0.33, 0.78];

/// How far down the wrap at the top of the trunk the oldest living frond leaves, as a
/// share of the wrap's depth; dead ones hang from its foot.
const LIVE_DEPTH: f64 = 0.6;

/// How late in its life a frond yellows (the power its age is raised to: six keeps all
/// but the oldest fifth green) and how far toward dead straw the oldest has gone.
const YELLOWING: i32 = 6;

/// See [`YELLOWING`].
const YELLOWED: f64 = 0.5;

/// Where along the trunk, as a share of its length, the line the fibre wrap's grain
/// follows begins: the last twentieth of the trunk, below the crown, whose direction
/// is the trunk's there.
const WRAP_TANGENT: f64 = 0.95;

/// A coconut palm, or `None` for a prop that is not one.
pub(in crate::prop::tree) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  if prop.species != PropSpecies::PalmA {
    return None;
  }

  let mut rng = Mulberry32::new(prop.seed());
  let mut model = Model::new();
  let height = PALM_HEIGHT;
  let top = height * TRUNK_SHARE;
  let wind = Wind::Rising { foot: 0.0, top };
  let bark = Paint::new(PALM_BARK, Surface::Bark)
    .mottled(BARK_MOTTLE)
    .shaded(BARK_SHADE)
    .blown(wind);
  let lean = any_bearing(&mut rng) * (top * between(&mut rng, LEAN.0, LEAN.1));
  // A palm leans most at its foot and straightens as it climbs to the light.
  let trunk_at =
    |share: f64| lean * (1.0 - (1.0 - share) * (1.0 - share)) + Vec3::Y * (top * share);
  let ringed = detail.is_near();
  let joints = if ringed {
    nearest(top / RING_SPACING * detail.quality.sqrt()) * 2
  } else if detail.lod == Lod::Horizon {
    1
  } else {
    detail.bands(TRUNK_JOINTS).max(2)
  };
  let sides = if detail.lod == Lod::Horizon {
    3
  } else {
    detail.sides(TRUNK_SIDES)
  };
  // A trunk of few sides has its corners stood out to be as wide as the round one.
  let radius = TRUNK_RADIUS * full_width(sides);
  let mut path = vec![(trunk_at(0.0) - Vec3::Y * SUNK, radius)];

  path.extend((0..=joints).map(|joint| (trunk_at(real(joint) / real(joints)), radius)));
  add_stem(
    &mut model.solid,
    &path,
    sides,
    Vec3::X,
    |spot: &Spot| {
      // Every second station is a leaf scar's lip, standing out from the trunk.
      let ring = if ringed && spot.station.is_multiple_of(2) {
        1.0 + RING_SWELL
      } else {
        1.0
      };

      ring * BOLE.stands(spot.angle, spot.at.y)
    },
    &bark,
  );

  let crown = trunk_at(1.0);
  let count = nearest(between(&mut rng, FRONDS.0, FRONDS.1));
  let turn = between(&mut rng, 0.0, TAU);
  let greens = [PALM_FROND, PALM_FROND_DARK].map(srgb_to_linear);
  let dead = srgb_to_linear(PALM_FROND_DEAD);
  let frond = |frond: usize, age: f64, live: bool, bearing: f64, length: f64| {
    let pitch = if live {
      FROND_PITCH.0 + (FROND_PITCH.1 - FROND_PITCH.0) * age
    } else {
      DEAD_PITCH
    };

    Frond {
      // Older fronds leave lower down the crown: it is a metre of trunk deep.
      foot: crown - Vec3::Y * (WRAP.1 * age * if live { LIVE_DEPTH } else { 1.0 }),
      out: spoke(Vec3::Y, bearing),
      length,
      age,
      pitch: pitch.to_radians(),
      bend: if live {
        (FROND_BEND.0 + (FROND_BEND.1 - FROND_BEND.0) * age).to_radians()
      } else {
        0.0
      },
      color: if live {
        // The oldest fronds yellow before they die.
        lerp(greens[frond % 2], dead, age.powi(YELLOWING) * YELLOWED)
      } else {
        dead
      },
    }
  };
  let all = count + DEAD_FRONDS;
  let fronds: Vec<Frond> = if detail.lod == Lod::Horizon {
    // On the horizon a few fronds stand for all: the upright spear that is the
    // palm's top, one hanging, and a ring of young, full-grown and old ones.
    (0..HORIZON_FRONDS)
      .map(|at| {
        let age = match at {
          0 => 0.0,
          1 => 1.0,
          _ => RING_AGES[at % RING_AGES.len()],
        };
        let bearing = turn + TAU * real(at) / real(HORIZON_FRONDS - 2);

        // As long as the longest, since it is the longest that set the crown's reach.
        frond(at, age, true, bearing, FROND_LENGTH.1)
      })
      .collect()
  } else {
    (0..all)
      .map(|at| {
        let live = at < count;
        let age = if live {
          real(at) / real(count - 1)
        } else {
          1.0
        };
        let length = between(&mut rng, FROND_LENGTH.0, FROND_LENGTH.1);

        frond(at, age, live, turn + GOLDEN_ANGLE * real(at), length)
      })
      .collect()
  };
  // The few are widened until they have the leaf of all: a frond's leaf goes as its
  // length.
  let widened = real(all) * (FROND_LENGTH.0 + FROND_LENGTH.1)
    / 2.0
    / fronds
      .iter()
      .map(|frond| frond.length)
      .sum::<f64>()
      .max(f64::MIN_POSITIVE);

  for frond in &fronds {
    frond.add_leaflets(&mut model.sheets, detail, height, widened);

    if detail.lod <= Lod::Middle {
      let rachis = Paint::linear(frond.color, Surface::Leaf).blown(wind);

      add_stem(
        &mut model.solid,
        &frond.stem(detail),
        detail.sides(RACHIS_SIDES),
        Vec3::Y,
        |_| 1.0,
        &rachis,
      );
    }
  }

  if detail.lod <= Lod::Far {
    // The wrap of fibre at the top of the trunk, and the coconuts under the crown.
    let (radius, depth) = WRAP;
    let wrap = lathe(
      &[
        (TRUNK_RADIUS, 0.0),
        (radius, depth * 0.35),
        (radius, depth * 0.8),
        (TRUNK_RADIUS * 0.5, depth * 1.15),
      ],
      detail.sides(TRUNK_SIDES),
    )
    .moved(crown - Vec3::Y * depth);

    model.solid.add(
      &wrap,
      // (Its fibres run up the trunk, as the leaf bases they are what is left of
      // sheathe it.)
      &Paint::new(PALM_FIBRE, Surface::Bark)
        .mottled(BARK_MOTTLE)
        .blown(wind)
        .along((crown - trunk_at(WRAP_TANGENT)).unit_or(Vec3::Y)),
      Shading::Soft,
    );
  }

  if detail.shows(COCONUT_SIZE.1 * 2.0) {
    let husk = Paint::new(COCONUT, Surface::Plain)
      .mottled(BARK_MOTTLE)
      .blown(wind);

    for nut in 0..COCONUTS {
      // Two bunches, each hanging against the trunk just under the crown.
      let bunch = spoke(
        Vec3::Y,
        turn + TAU * real(nut % 2) / 2.0 + between(&mut rng, -0.5, 0.5),
      );
      let hang = between(&mut rng, 0.2, 0.75);
      let at = crown - Vec3::Y * (WRAP.1 + hang * 0.8)
        + bunch * (TRUNK_RADIUS + COCONUT_SIZE.1 * (1.0 + hang));
      let frame = Frame {
        x: Vec3::X * COCONUT_SIZE.1,
        y: Vec3::Y * COCONUT_SIZE.0,
        z: Vec3::Z * COCONUT_SIZE.1,
        origin: at,
      };

      model.solid.add(
        &lump(
          1.0,
          detail.cuts(COCONUT_CUTS),
          0.12,
          prop.seed().wrapping_add(u32::try_from(nut).unwrap_or(0)),
        )
        .placed(&frame),
        &husk,
        Shading::Round,
      );
    }
  }

  model
    .colliders
    .push(Collider::round(0.0, 0.0, TRUNK_RADIUS, top));
  fit_height(&mut model, height);

  Some(model)
}
