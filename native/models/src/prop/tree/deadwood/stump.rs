//! The stump of a felled tree.

use std::f64::consts::TAU;

use world::rng::Mulberry32;

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;
use crate::prop::tree::broadleaf::{BARK_MOTTLE, BARK_SHADE};
use crate::prop::tree::chance::between;
use crate::prop::tree::fit::fit_height;
use crate::prop::tree::limb::Limb;
use crate::prop::tree::palette::{LOG_BARK, MOSS};
use crate::prop::tree::sizes::STUMP_HEIGHT;
use crate::prop::tree::timber::{Bark, Foot, Skin, add_bole, add_skin, full_ball};
use crate::shape::lump;

use super::cut_face::{CutFace, Felling, add_cut_face};

/// Radius of the stump under its bark, in metres: a tree 0.6 m through, the size worth
/// felling for timber. Same value as the girth the game's collision gives a stump
/// (`GIRTH` in `native/rules/src/collision/prop_colliders.rs`).
pub(super) const RADIUS: f64 = 0.3;

/// The bark of the felled tree: an oak's, as the living oak's is.
pub(super) const BARK: Bark = Bark {
  ridge_spacing: 0.045,
  furrow_depth: 0.02,
  ridged_from: 0.07,
};

/// The stump's foot: the root flare is all that is left of the tree and is wider than
/// a standing oak's looks, since nothing stands above it.
const FOOT: Foot = Foot {
  swell: 0.25,
  lobe_reach: 0.6,
  lobes: 6,
  sharpness: 1.6,
  height: 0.25,
  turn: 0.0,
};

/// How far the surface roots run, as a multiple of the stump's radius.
const ROOT_RUN: f64 = 3.0;

/// The radius of the wood inside the bark, as a share of the stump's: an oak's bark is
/// 2 cm thick on a trunk this size.
pub(super) const WOOD_SHARE: f64 = 0.93;

/// How the tree was felled, as it shows on the stump: a notch a third of the way
/// through with a level floor, the back cut 4 cm above that floor, and between them
/// the hinge's fibres pulled up to 4 cm as the tree went over.
const FELLED: Felling = Felling {
  hinge_at: 0.33,
  hinge_half: 0.1,
  tear: 0.04,
  step: 0.04,
  slope: 0.0,
};

/// Cushions of moss on and round the stump.
const MOSS_CUSHIONS: usize = 4;

/// Radius of a cushion of moss, in metres, and its height as a share of its width.
const MOSS_SIZE: (f64, f64) = (0.14, 0.35);

/// How finely a cushion of moss is cut up close: 320 triangles.
const MOSS_CUTS: u32 = 2;

/// A stump, or `None` for a prop that is not one.
pub(in crate::prop::tree) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  if prop.species != PropSpecies::StumpA {
    return None;
  }

  let mut rng = Mulberry32::new(prop.seed());
  let mut model = Model::new();
  let bark = Paint::new(LOG_BARK, Surface::Bark)
    .mottled(BARK_MOTTLE)
    .shaded(BARK_SHADE);
  let fell = between(&mut rng, 0.0, TAU);
  let across = Vec3::new(fell.cos(), 0.0, fell.sin());
  // The bark stands to just under the back cut; the cut wood rises inside it.
  let cut = STUMP_HEIGHT - FELLED.tear;
  let trunk = [Limb {
    path: vec![
      (Vec3::ZERO, RADIUS),
      (Vec3::Y * (cut - FELLED.step), RADIUS),
    ],
    order: 0,
  }];

  if detail.lod == Lod::Horizon {
    add_bole(&mut model.solid, &trunk, STUMP_HEIGHT, &bark);
  } else {
    add_skin(
      &mut model.solid,
      &trunk,
      &Skin {
        bark: &BARK,
        foot: &Foot {
          turn: between(&mut rng, 0.0, TAU),
          ..FOOT
        },
        root_run: ROOT_RUN,
        paint: &bark,
        broken: None,
      },
      detail,
      |_| false,
    );
    add_cut_face(
      &mut model.solid,
      &CutFace {
        center: Vec3::Y * cut,
        facing: Vec3::Y,
        across,
        radius: RADIUS * WOOD_SHARE,
        hollow: 0.0,
        rim: LOG_BARK,
      },
      detail,
      |toward, along| FELLED.stands(toward, along, RADIUS * WOOD_SHARE),
    );
  }

  if detail.shows(MOSS_SIZE.0 * 2.0) {
    let moss = Paint::new(MOSS, Surface::Plain)
      .shaded(BARK_SHADE)
      .mottled(BARK_MOTTLE);

    for cushion in 0..MOSS_CUSHIONS {
      // Moss grows where the stump stays damp: low on its flank, between the roots.
      let bearing = between(&mut rng, 0.0, TAU);
      let out = Vec3::new(bearing.cos(), 0.0, bearing.sin());
      let height = between(&mut rng, 0.02, cut * 0.6);
      let size = MOSS_SIZE.0 * between(&mut rng, 0.6, 1.0);
      let frame = Frame::IDENTITY
        .scaled(Vec3::new(1.0, 1.0, MOSS_SIZE.1))
        .then(&Frame {
          x: Vec3::Y.cross(out) * size,
          y: Vec3::Y * size,
          z: out * size,
          origin: out * (RADIUS * (1.0 + FOOT.swell * (-height / FOOT.height).exp()))
            + Vec3::Y * height,
        });
      let seed = prop
        .seed()
        .wrapping_add(u32::try_from(cushion).unwrap_or(0));

      model.solid.add(
        &lump(
          full_ball(detail.cuts(MOSS_CUTS)),
          detail.cuts(MOSS_CUTS),
          0.3,
          seed,
        )
        .placed(&frame),
        &moss,
        Shading::Round,
      );
    }
  }

  model
    .colliders
    .push(Collider::round(0.0, 0.0, RADIUS, STUMP_HEIGHT));
  fit_height(&mut model, STUMP_HEIGHT);

  Some(model)
}
