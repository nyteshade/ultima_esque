//! Building a conifer at one level of detail.

use std::f64::consts::TAU;

use world::rng::Mulberry32;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{narrow, nearest, real};
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;
use crate::prop::tree::broadleaf::{BARK_MOTTLE, BARK_SHADE};
use crate::prop::tree::chance::between;
use crate::prop::tree::fit::fit_height;
use crate::prop::tree::limb::Limb;
use crate::prop::tree::palette::CONIFER_BARK;
use crate::prop::tree::timber::{Foot, Skin, add_bole, add_skin, add_stem, light_as_leaves};
use crate::shape::lathe;

use super::fir::FIR;
use super::kind::Conifer;
use super::needles::{VARIETY, add_needles, boughs};
use super::needling::needling;
use super::snow::add_snow;
use super::snow_fir::SNOW_FIR;
use super::spruce::SPRUCE;
use super::stand_in::{STAND_IN_SIDES, stand_in};

/// Two places nearer than this, in metres, are the same corner of the stand-in: a
/// millimetre, far above the rounding of the `f32` a corner is stored in.
const SAME_PLACE: f64 = 1e-3;

/// Radius of the leader at the top of the tree, in metres: a pencil.
const LEADER_RADIUS: f64 = 0.006;

/// Distance between the trunk's joints, in metres: a straight stem needs few.
const TRUNK_STEP: f64 = 1.0;

/// Radius of a bough where it leaves the trunk, as a share of its length, and the
/// least it is, in metres: a 2.3 m fir bough is 3.5 cm through at its foot.
const BOUGH_GIRTH: (f64, f64) = (0.006, 0.004);

/// Joints a bough is drawn with up close, and sides.
const BOUGH_CUT: (usize, usize) = (5, 5);

/// A conifer, or `None` for a prop that is not one.
pub(in crate::prop::tree) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  let species = match prop.species {
    PropSpecies::ConiferA => FIR,
    PropSpecies::ConiferB => SPRUCE,
    PropSpecies::ConiferSnowA => SNOW_FIR,
    _ => return None,
  };
  let mut rng = Mulberry32::new(prop.seed());
  let kind = Conifer {
    crown_radius: species.crown_radius * between(&mut rng, 1.0 - VARIETY, 1.0 + VARIETY),
    crown_foot: species.crown_foot * between(&mut rng, 1.0 - VARIETY, 1.0 + VARIETY),
    foot: Foot {
      turn: between(&mut rng, 0.0, TAU),
      ..species.foot
    },
    ..species
  };
  let boughs = boughs(&kind, &mut rng);
  let wind = Wind::Rising {
    foot: 0.0,
    top: kind.height,
  };
  let bark = Paint::new(CONIFER_BARK, Surface::Bark)
    .mottled(BARK_MOTTLE)
    .shaded(BARK_SHADE)
    .blown(wind);
  // The trunk tapers evenly from breast height to the leader's tip, as a conifer's does.
  let joints = nearest(kind.height / TRUNK_STEP).max(2);
  let trunk = Limb {
    path: (0..=joints)
      .map(|joint| {
        let share = real(joint) / real(joints);

        (
          Vec3::Y * (kind.height * share),
          if joint == joints {
            0.0
          } else {
            kind.trunk_radius + (LEADER_RADIUS - kind.trunk_radius) * share
          },
        )
      })
      .collect(),
    order: 0,
  };
  let mut model = Model::new();

  if detail.lod == Lod::Horizon {
    let (stack, [feet, heads]) = stand_in(&kind, &boughs, detail, prop.seed());
    let first = model.solid.vertices.len();

    model.solid.add(
      &lathe(&stack, STAND_IN_SIDES),
      &Paint::linear(feet, Surface::Leaf).blown(wind),
      Shading::Soft,
    );
    // A tier's head is the point of the outline with a wider one at its own height.
    // Heads are painted as the gap between whorls and lit as they lie; the rest is
    // lit straight from above, as needle cards are whichever way their bough points.
    let head = |at: Vec3| {
      stack.windows(2).any(|pair| {
        pair[0].1 == pair[1].1
          && (pair[0].1 - at.y).abs() < SAME_PLACE
          && (pair[0].0 - at.x.hypot(at.z)).abs() < SAME_PLACE
      })
    };

    for vertex in model.solid.vertices.iter_mut().skip(first) {
      let [x, y, z] = vertex.position.map(f64::from);

      if head(Vec3::new(x, y, z)) {
        vertex.color = heads.map(narrow);
      }
    }

    light_as_leaves(&mut model.solid, first, |at, own| {
      if head(at) { own } else { Vec3::Y }
    });

    add_bole(&mut model.solid, &[trunk], kind.crown_foot, &bark);
  } else {
    add_skin(
      &mut model.solid,
      &[trunk],
      &Skin {
        bark: &kind.bark,
        foot: &kind.foot,
        root_run: 0.0,
        paint: &bark,
        broken: None,
      },
      detail,
      |_| false,
    );

    let (joints, sides) = BOUGH_CUT;

    for bough in &boughs {
      let radius = (bough.length * BOUGH_GIRTH.0).max(BOUGH_GIRTH.1);

      if !detail.shows(radius * 2.0) {
        continue;
      }

      let spans = detail.bands(joints);
      let path: Vec<(Vec3, f64)> = (0..=spans)
        .map(|span| {
          let share = real(span) / real(spans);

          (bough.at(&kind, share).0, radius * (1.0 - share))
        })
        .collect();

      add_stem(
        &mut model.solid,
        &path,
        detail.sides(sides),
        Vec3::Y,
        |_| 1.0,
        &bark,
      );
    }

    let (needles, thinned) = needling(&kind, detail);

    add_needles(&mut model.sheets, &thinned, &boughs, needles, prop.seed());

    if kind.snow > 0.0 {
      add_snow(
        &mut model.solid,
        &kind,
        needles,
        &boughs,
        detail,
        prop.seed(),
      );
    }
  }

  model
    .colliders
    .push(Collider::round(0.0, 0.0, kind.trunk_radius, kind.height));
  fit_height(&mut model, kind.height);

  Some(model)
}
