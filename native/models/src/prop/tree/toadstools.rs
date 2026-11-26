//! A clump of toadstools.

use world::rng::Mulberry32;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::real;
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;
use crate::shape::{ball, lathe};

use super::chance::{GOLDEN_ANGLE, any_bearing, between, spoke};
use super::fit::fit_height;
use super::palette::{TOADSTOOL_RED, TOADSTOOL_STEM, TOADSTOOL_TAN};
use super::sizes::TOADSTOOL_HEIGHT;

/// Where each toadstool of the clump stands and how big its cap is, as (x, z, cap
/// radius) in metres. Same values as `spots` in `toadstools` in
/// `renderer/models/props/deadwood.js`.
const CLUMP: [(f64, f64, f64); 4] = [
  (0.0, 0.0, 0.09),
  (0.16, 0.08, 0.06),
  (-0.1, 0.14, 0.07),
  (0.05, -0.15, 0.05),
];

/// Height of a toadstool's cap rim above the ground, as a multiple of its cap's radius.
/// The browser version's stem is 1.8 radii; a fly agaric's is nearer one and a half.
const STEM_HEIGHT: f64 = 1.5;

/// The stem's outline, as (radius, height) in multiples of the cap's radius, from the
/// swollen foot up through the ring of the veil to under the cap.
const STEM: [(f64, f64); 6] = [
  (0.36, -0.3),
  (0.4, 0.05),
  (0.27, 0.4),
  (0.25, 1.0),
  (0.34, 1.08),
  (0.22, 1.2),
];

/// The cap's outline, as (radius, height above its rim) in multiples of its radius:
/// from the middle of its hollow underside out to the rim and over the dome.
const CAP: [(f64, f64); 7] = [
  (0.0, 0.16),
  (0.5, 0.1),
  (0.94, -0.02),
  (1.0, 0.1),
  (0.86, 0.36),
  (0.5, 0.62),
  (0.0, 0.74),
];

/// The gills' outline under the cap, in the same measure: a shallow pale cone just
/// inside the rim.
const GILLS: [(f64, f64); 3] = [(0.0, 0.2), (0.9, 0.0), (0.0, -0.06)];

/// Sides of a cap up close.
const CAP_SIDES: usize = 12;

/// Sides of a stem up close.
const STEM_SIDES: usize = 8;

/// White warts on a red cap.
const WARTS: usize = 5;

/// Radius of a wart, as a share of the cap's radius.
const WART_RADIUS: f64 = 0.12;

/// How far a toadstool leans, in radians at most.
const LEAN: f64 = 0.22;

/// How much one toadstool's size differs from the next, either way.
const SIZE_VARIETY: f64 = 0.15;

/// A clump of toadstools, or `None` for a prop that is not one.
pub(super) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  let (cap, warted) = match prop.species {
    PropSpecies::ToadstoolA => (TOADSTOOL_RED, true),
    PropSpecies::ToadstoolB => (TOADSTOOL_TAN, false),
    _ => return None,
  };
  let mut rng = Mulberry32::new(prop.seed());
  let mut model = Model::new();
  let pale = Paint::new(TOADSTOOL_STEM, Surface::Plain).shaded(GILL_SHADE);
  let cap_paint = Paint::new(cap, Surface::Plain).shaded(GILL_SHADE);
  let scaled = |outline: &[(f64, f64)], by: f64| -> Vec<(f64, f64)> {
    outline
      .iter()
      .map(|&(radius, height)| (radius * by, height * by))
      .collect()
  };

  for (at, &(x, z, radius)) in CLUMP.iter().enumerate() {
    let radius = radius * between(&mut rng, 1.0 - SIZE_VARIETY, 1.0 + SIZE_VARIETY);

    // The largest of the clump is always there, so the clump never vanishes.
    if at > 0 && !detail.shows(radius * 2.0) {
      continue;
    }

    let lean = Vec3::Y.turned_about(any_bearing(&mut rng), between(&mut rng, 0.0, LEAN));
    let stands = Frame::along(lean, Vec3::new(x, 0.0, z));
    let rim = Frame::at(Vec3::Y * (radius * STEM_HEIGHT)).then(&stands);

    model.solid.add(
      &lathe(
        &scaled(&STEM, radius * STEM_HEIGHT / STEM[STEM.len() - 1].1),
        detail.sides(STEM_SIDES),
      )
      .placed(&stands),
      &pale,
      Shading::Soft,
    );
    model.solid.add(
      &lathe(&scaled(&CAP, radius), detail.sides(CAP_SIDES)).placed(&rim),
      &cap_paint,
      Shading::Soft,
    );

    if detail.shows(radius) {
      model.solid.add(
        &lathe(&scaled(&GILLS, radius), detail.sides(CAP_SIDES)).placed(&rim),
        &pale,
        Shading::Soft,
      );
    }

    if warted && detail.shows(radius * WART_RADIUS * 2.0) {
      for wart in 0..WARTS {
        // Spread over the dome: each a little farther from the top than the last.
        let down = WART_SPREAD * (real(wart) + 0.5) / real(WARTS);
        let out = spoke(Vec3::Y, GOLDEN_ANGLE * real(wart));
        let on_dome = Vec3::new(
          out.x * down.sin() * WART_RING,
          CAP[CAP.len() - 1].1 * down.cos(),
          out.z * down.sin() * WART_RING,
        ) * radius;

        model.solid.add(
          &ball(radius * WART_RADIUS, 0).moved(on_dome).placed(&rim),
          &pale,
          Shading::Round,
        );
      }
    }
  }

  fit_height(&mut model, TOADSTOOL_HEIGHT);

  Some(model)
}

/// How much darker the underside of a cap is than its top.
const GILL_SHADE: f64 = 0.35;

/// How far down the dome from its top the warts spread, in radians.
const WART_SPREAD: f64 = 1.1;

/// How far out a wart at the dome's shoulder sits, as a share of the cap's radius: on
/// the dome's surface, which is narrower than the rim there.
const WART_RING: f64 = 0.82;
