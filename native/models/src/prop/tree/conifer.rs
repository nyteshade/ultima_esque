//! The conifers: fir, spruce and snow-laden fir.

use rules::color::{lerp, srgb_to_linear};
use world::rng::Mulberry32;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{nearest, real};
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;

use super::broadleaf::{BARK_MOTTLE, BARK_SHADE};
use super::chance::{GOLDEN_ANGLE, between, spoke};
use super::conifer_tiers::{BARE_SHARE, SNOW_COVER, TOP_SHORTENING, far_tiers};
use super::fit::fit_height;
use super::leaf::Leaf;
use super::limb::Limb;
use super::needles::{FROND_WIDTH, SPRAY_REACH, needles};
use super::palette::{CONIFER_BARK, FIR_NEEDLES, SNOW, SNOW_FIR_NEEDLES, SPRUCE_NEEDLES};
use super::sizes::{FIR_HEIGHT, SNOW_FIR_HEIGHT, SPRUCE_HEIGHT};
use super::wood::{Roots, add_wood};

/// Boughs in the lowest whorl, and in the highest. The browser version has 8 falling
/// to 4; a fir's whorls are fuller than that.
const WHORL: (f64, f64) = (10.0, 5.0);

/// How far the lowest boughs hang below level and how far the highest stand above it,
/// in degrees. A fir's old boughs sag under their own weight; its young ones reach up.
const BOUGH_PITCH: (f64, f64) = (-22.0, 32.0);

/// How much a bough's tip turns up from the line of its foot, as a share of its reach:
/// the J of a spruce bough.
const TIP_UPTURN: f64 = 0.16;

/// Spans a bough is drawn in.
const BOUGH_SPANS: usize = 4;

/// Radius of a bough at its foot, as a share of its reach: a 2 m bough is 4 cm through.
const BOUGH_GIRTH: f64 = 0.02;

/// How much one whorl's reach, and one bough's, differs from the next, either way.
const REACH_VARIETY: f64 = 0.1;

/// Radius of a conifer's trunk at breast height, in metres: a 13 m fir is half a metre
/// through. The game's collision takes every tree as 0.32 (`GIRTH` in
/// `native/rules/src/collision/prop_colliders.rs`), a hand wider than this.
const TRUNK_RADIUS: f64 = 0.25;

/// One kind of conifer.
pub(super) struct Kind {
  /// Height of the tree, in metres.
  pub(super) height: f64,
  /// Reach of the lowest boughs, in metres.
  pub(super) width: f64,
  /// How many whorls of boughs it has.
  pub(super) tiers: usize,
  /// Its needle colours, lowest tier first, used in turn.
  pub(super) needles: [[u8; 3]; 3],
  /// True for boughs under snow.
  pub(super) snowy: bool,
}

/// A conifer, or `None` for a prop that is not one.
pub(super) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  let kind = match prop.species {
    PropSpecies::ConiferA => Kind {
      height: FIR_HEIGHT,
      width: 3.4,
      tiers: 17,
      needles: FIR_NEEDLES,
      snowy: false,
    },
    PropSpecies::ConiferB => Kind {
      height: SPRUCE_HEIGHT,
      width: 3.6,
      tiers: 21,
      needles: SPRUCE_NEEDLES,
      snowy: false,
    },
    PropSpecies::ConiferSnowA => Kind {
      height: SNOW_FIR_HEIGHT,
      width: 3.0,
      tiers: 16,
      needles: SNOW_FIR_NEEDLES,
      snowy: true,
    },
    _ => return None,
  };
  let mut rng = Mulberry32::new(prop.seed());
  let mut model = Model::new();
  let wind = Wind::Rising {
    foot: 0.0,
    top: kind.height,
  };
  let bark = Paint::new(CONIFER_BARK, Surface::Bark)
    .mottled(BARK_MOTTLE)
    .shaded(BARK_SHADE)
    .blown(wind);
  let lean =
    spoke(Vec3::Y, between(&mut rng, 0.0, std::f64::consts::TAU)) * (kind.height * TRUNK_LEAN);
  let trunk_at = |share: f64| lean * (share * share) + Vec3::Y * (kind.height * share);
  let mut limbs = vec![Limb {
    path: (0..=TRUNK_SPANS)
      .map(|span| {
        let share = real(span) / real(TRUNK_SPANS);

        (
          trunk_at(share * TRUNK_TOP),
          TRUNK_RADIUS * (1.0 - share) + LEADER_RADIUS * share,
        )
      })
      .collect(),
    order: 0,
  }];
  let turn = between(&mut rng, 0.0, std::f64::consts::TAU);
  let bare = kind.height * BARE_SHARE;

  if matches!(detail.lod, Lod::Near | Lod::Middle) {
    for tier in 0..kind.tiers {
      let rise = real(tier) / real(kind.tiers);
      let reach = kind.width
        * (1.0 - rise * TOP_SHORTENING)
        * between(&mut rng, 1.0 - REACH_VARIETY, 1.0 + REACH_VARIETY);
      let boughs = nearest(WHORL.0 + (WHORL.1 - WHORL.0) * rise);
      let pitch = (BOUGH_PITCH.0 + (BOUGH_PITCH.1 - BOUGH_PITCH.0) * rise).to_radians();
      let green = srgb_to_linear(kind.needles[tier % kind.needles.len()]);
      let top_side = if kind.snowy && tier % 2 == 1 {
        lerp(green, srgb_to_linear(SNOW), SNOW_COVER)
      } else {
        green
      };
      let foot = trunk_at((bare + (kind.height - bare) * rise * TRUNK_TOP) / kind.height);

      for bough in 0..boughs {
        let out = spoke(
          Vec3::Y,
          turn + GOLDEN_ANGLE * real(tier) + std::f64::consts::TAU * real(bough) / real(boughs),
        );
        let own_reach = reach * between(&mut rng, 1.0 - REACH_VARIETY, 1.0 + REACH_VARIETY);
        let limb = Limb {
          path: (0..=BOUGH_SPANS)
            .map(|span| {
              let share = real(span) / real(BOUGH_SPANS);
              let lift = pitch.sin() * share + TIP_UPTURN * share * share;

              (
                foot + (out * (pitch.cos() * share) + Vec3::Y * lift) * own_reach,
                own_reach * BOUGH_GIRTH * (1.0 - share),
              )
            })
            .collect(),
          order: BOUGH_ORDER,
        };

        needles(&mut model, &limb, out, own_reach, (top_side, green), detail);
        limbs.push(limb);
      }
    }

    // The leader: a last spray standing straight up from the top.
    Leaf {
      base: trunk_at(TRUNK_TOP),
      along: Vec3::Y,
      face: Vec3::X,
      length: kind.height * (1.0 - TRUNK_TOP) + kind.width * SPRAY_REACH * (1.0 - TOP_SHORTENING),
      width: kind.width * (1.0 - TOP_SHORTENING) * FROND_WIDTH,
      fold: 0.0,
      normal: Vec3::Y,
      color: srgb_to_linear(kind.needles[kind.needles.len() - 1]),
      wind: 1.0,
    }
    .add_to(&mut model.sheets);
  } else {
    far_tiers(&mut model, &kind, trunk_at(1.0), detail);
  }

  let deepest = if detail.is_near() { BOUGH_ORDER } else { 0 };

  add_wood(
    &mut model.solid,
    &limbs,
    deepest,
    &ROOTS,
    detail,
    &bark,
    turn,
  );
  model
    .colliders
    .push(Collider::round(0.0, 0.0, TRUNK_RADIUS, kind.height));
  fit_height(&mut model, kind.height);

  Some(model)
}

/// The order of limb a conifer's boughs are drawn as: twigs, four-sided and in half
/// their spans, since each is a few centimetres through and all but hidden in needles.
const BOUGH_ORDER: u32 = 3;

/// How far a conifer's top leans from over its foot, as a share of its height: they
/// grow straight.
const TRUNK_LEAN: f64 = 0.015;

/// Spans the trunk is drawn in.
const TRUNK_SPANS: usize = 12;

/// The share of the tree's height the woody trunk reaches; above it is the year's
/// leader. Same value as the `0.96` in conifer.js.
const TRUNK_TOP: f64 = 0.96;

/// Radius of the trunk at its top, in metres: the leader's foot.
const LEADER_RADIUS: f64 = 0.02;

/// The roots that show at a conifer's foot: firs root shallow and wide, but little of
/// it shows, and that low.
const ROOTS: Roots = Roots {
  count: 4,
  reach: 3.0,
  spring: 0.3,
};
