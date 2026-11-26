//! The tree stump.

use std::f64::consts::TAU;

use world::rng::Mulberry32;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;
use crate::shape::{Station, sweep, tube};

use super::broadleaf::{BARK_MOTTLE, BARK_SHADE};
use super::chance::{between, spoke};
use super::cut_face::add_cut_face;
use super::fit::fit_height;
use super::palette::LOG_BARK;
use super::sizes::STUMP_HEIGHT;
use super::wood::{BOUGH_SIDES, SUNK, TRUNK_SIDES, rough_bark, trunk_outline};

/// Radius of the stump, in metres. Same value as `stump_a` in
/// `renderer/models/props/index.js`; the game's collision takes a stump as 0.3
/// (`GIRTH` in `native/rules/src/collision/prop_colliders.rs`).
const RADIUS: f64 = 0.36;

/// The stump's radius up its height, as (share of its height, share of [`RADIUS`]): it
/// flares at the ground and narrows to the cut. The foot and the top are the `1.15`
/// and `0.85` of `stump` in `renderer/models/props/deadwood.js`.
const TAPER: [(f64, f64); 4] = [(0.0, 1.3), (0.25, 1.0), (0.65, 0.88), (1.0, 0.85)];

/// Roots that show round the stump.
const ROOTS: usize = 5;

/// How far a root reaches from the stump's middle, in metres.
const ROOT_REACH: f64 = 0.85;

/// Radius of a root where it leaves the stump, in metres.
const ROOT_RADIUS: f64 = 0.09;

/// Height at which a root leaves the stump, as a share of the stump's height.
const ROOT_SPRING: f64 = 0.3;

/// A stump, or `None` for a prop that is not one.
pub(super) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  if prop.species != PropSpecies::StumpA {
    return None;
  }

  let mut rng = Mulberry32::new(prop.seed());
  let mut model = Model::new();
  let bark = Paint::new(LOG_BARK, Surface::Bark)
    .mottled(BARK_MOTTLE)
    .shaded(BARK_SHADE);
  let turn = between(&mut rng, 0.0, TAU);
  let mut stations = vec![Station {
    at: -Vec3::Y * SUNK,
    scale: RADIUS * TAPER[0].1,
  }];

  stations.extend(TAPER.iter().map(|&(share, girth)| Station {
    at: Vec3::Y * (STUMP_HEIGHT * share),
    scale: RADIUS * girth,
  }));

  let body = sweep(
    &trunk_outline(detail.sides(TRUNK_SIDES), turn),
    &stations,
    Vec3::Z,
    false,
  );
  let top_radius = RADIUS * TAPER[TAPER.len() - 1].1;

  model
    .solid
    .add(&rough_bark(body, Vec3::ZERO, Vec3::Y), &bark, Shading::Soft);
  add_cut_face(
    &mut model.solid,
    Vec3::Y * STUMP_HEIGHT,
    Vec3::Y,
    top_radius,
    detail,
  );

  if detail.shows(ROOT_RADIUS) {
    for root in 0..ROOTS {
      let out = spoke(
        Vec3::Y,
        turn + TAU * real(root) / real(ROOTS) + between(&mut rng, -ROOT_STRAY, ROOT_STRAY),
      );
      let reach = ROOT_REACH * between(&mut rng, 1.0 - ROOT_STRAY, 1.0 + ROOT_STRAY);
      let path = [
        (
          out * (RADIUS * ROOT_START) + Vec3::Y * (STUMP_HEIGHT * ROOT_SPRING),
          ROOT_RADIUS,
        ),
        (
          out * (reach * ROOT_KNEE) + Vec3::Y * (ROOT_RADIUS * ROOT_START),
          ROOT_RADIUS * ROOT_KNEE_GIRTH,
        ),
        (out * reach - Vec3::Y * SUNK, 0.0),
      ];

      model.solid.add(
        &tube(&path, detail.sides(BOUGH_SIDES)),
        &bark,
        Shading::Soft,
      );
    }
  }

  model
    .colliders
    .push(Collider::round(0.0, 0.0, RADIUS, STUMP_HEIGHT));
  fit_height(&mut model, STUMP_HEIGHT);

  Some(model)
}

/// How much one root's bearing (in radians) and reach (as a share) differ from the
/// next, either way.
const ROOT_STRAY: f64 = 0.25;

/// Where a root starts, as a share of the stump's radius from its middle: inside the
/// bark, so no gap shows.
const ROOT_START: f64 = 0.5;

/// Where a root reaches the ground, as a share of its reach.
const ROOT_KNEE: f64 = 0.6;

/// A root's radius where it reaches the ground, as a share of its radius at the stump.
const ROOT_KNEE_GIRTH: f64 = 0.7;
