//! Building a clump of toadstools at one level of detail.

use std::f64::consts::{FRAC_PI_2, TAU};

use world::rng::Mulberry32;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::real;
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;
use crate::prop::tree::chance::{GOLDEN_ANGLE, any_bearing, between, spoke};
use crate::prop::tree::fit::fit_height;
use crate::prop::tree::sizes::TOADSTOOL_HEIGHT;
use crate::shape::{lathe, lump, ribbon};

use super::fly_agaric::FLY_AGARIC;
use super::kind::Toadstool;
use super::parasol::PARASOL;

/// Where each toadstool of the clump stands and how big its cap is beside the largest,
/// as (x, z, share), with x and z in multiples of the largest cap's radius. They stand
/// a cap or two apart, as a troop from one mycelium does.
const CLUMP: [(f64, f64, f64); 5] = [
  (0.0, 0.0, 1.0),
  (2.1, 1.0, 0.72),
  (-1.4, 1.9, 0.82),
  (0.7, -2.0, 0.6),
  (-2.2, -0.9, 0.45),
];

/// A toadstool smaller than this share of the largest is still a button: its cap has
/// not opened and is as tall as it is wide.
const BUTTON_BELOW: f64 = 0.55;

/// How much one toadstool's size differs from the next, either way.
const SIZE_VARIETY: f64 = 0.15;

/// How far a toadstool leans, in radians at most: they grow to the light between the
/// grass.
const LEAN: f64 = 0.2;

/// Sides and bands of a cap up close.
const CAP_CUT: (usize, usize) = (28, 8);

/// Sides of a stem up close.
const STEM_SIDES: usize = 14;

/// Thickness of a cap's flesh at its rim, in multiples of its radius.
const RIM_THICKNESS: f64 = 0.06;

/// How far the cap's underside rises from the rim to the stem, in multiples of its
/// radius: the hollow the gills hang in.
const UNDERSIDE_RISE: f64 = 0.16;

/// Depth of a gill, in multiples of the cap's radius: a centimetre under a 15 cm cap.
const GILL_DEPTH: f64 = 0.13;

/// How much darker the underside of a cap and its gills are than their top.
const GILL_SHADE: f64 = 0.35;

/// How far down the dome from its top the warts spread, as a share of the way to the
/// rim.
const WART_SPREAD: f64 = 0.88;

/// The cap's outline as a profile for a lathe: up the underside from the stem to the
/// rim, round the rim and over the dome to the middle. `open` is 1 for a cap fully
/// spread and less for a button, whose dome is as high as its radius.
fn cap_profile(kind: &Toadstool, radius: f64, open: f64, bands: usize) -> Vec<(f64, f64)> {
  let dome = (kind.dome * open + (1.0 - open)) * radius;
  let mut profile = vec![
    (kind.stem_radius * radius, UNDERSIDE_RISE * radius),
    (radius * (1.0 - RIM_THICKNESS), 0.0),
    (radius, RIM_THICKNESS * radius),
  ];

  for band in 1..=bands {
    // A quarter of an ellipse from the rim to the top, with the boss raised at its
    // middle on an open cap.
    let angle = FRAC_PI_2 * real(band) / real(bands);
    let out = angle.cos();
    let boss = kind.umbo * open * radius * (1.0 - out / BOSS_WIDTH).max(0.0).powi(2);

    profile.push((
      radius * out,
      RIM_THICKNESS * radius + dome * angle.sin() + boss,
    ));
  }

  profile
}

/// How wide the boss at the middle of a cap is, as a share of the cap's radius.
const BOSS_WIDTH: f64 = 0.3;

/// The stem's outline as a profile for a lathe: from under the ground through the
/// bulb and up to inside the cap.
fn stem_profile(kind: &Toadstool, radius: f64, height: f64) -> Vec<(f64, f64)> {
  let (stem, bulb) = (kind.stem_radius * radius, kind.bulb * radius);

  vec![
    (bulb * 0.7, -bulb),
    (bulb, 0.0),
    (bulb * 0.85, bulb * 0.8),
    (stem * 1.1, bulb * 1.8),
    (stem, height * 0.6),
    (stem * 0.9, height + UNDERSIDE_RISE * radius),
  ]
}

/// A clump of toadstools, or `None` for a prop that is not one.
pub(in crate::prop::tree) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  let kind = match prop.species {
    PropSpecies::ToadstoolA => FLY_AGARIC,
    PropSpecies::ToadstoolB => PARASOL,
    _ => return None,
  };
  let mut rng = Mulberry32::new(prop.seed());
  let mut model = Model::new();
  let pale = Paint::new(kind.pale, Surface::Plain).shaded(GILL_SHADE);
  let cap_paint = Paint::new(kind.cap, Surface::Plain).shaded(GILL_SHADE);
  let wart_paint = Paint::new(kind.wart_color, Surface::Plain);
  let turn = between(&mut rng, 0.0, TAU);

  for (at, &(x, z, share)) in CLUMP.iter().enumerate() {
    let share = share * between(&mut rng, 1.0 - SIZE_VARIETY, 1.0 + SIZE_VARIETY);
    let radius = kind.cap_radius * if at == 0 { 1.0 } else { share };
    let lean = Vec3::Y.turned_about(any_bearing(&mut rng), between(&mut rng, 0.0, LEAN));

    // The largest of the clump is always there, so the clump never vanishes.
    if at > 0 && !detail.shows(radius * 2.0) {
      continue;
    }

    let open = if at > 0 && share < BUTTON_BELOW {
      0.0
    } else {
      1.0
    };
    // A button's cap sits lower on a shorter stem.
    let height = kind.stem_height * radius * (0.6 + 0.4 * open);
    let foot = Vec3::new(x, 0.0, z).turned_y(turn) * kind.cap_radius;
    let stands = Frame::along(lean, foot);
    let rim = Frame::at(Vec3::Y * height).then(&stands);
    let (sides, bands) = (detail.sides(CAP_CUT.0), detail.bands(CAP_CUT.1));

    model.solid.add(
      &lathe(
        &stem_profile(&kind, radius, height),
        detail.sides(STEM_SIDES),
      )
      .placed(&stands),
      &pale,
      Shading::Soft,
    );
    model.solid.add(
      &lathe(&cap_profile(&kind, radius, open, bands), sides).placed(&rim),
      &cap_paint,
      Shading::Soft,
    );

    let stem = kind.stem_radius * radius;

    if open > 0.0 && detail.shows(stem) {
      // The ring the veil left: a skirt hanging from the stem.
      let (up, out) = kind.ring;
      let skirt = lathe(
        &[
          (stem * 0.9, -out * radius * 0.5),
          (stem + out * radius * 0.9, -out * radius * 1.1),
          (stem + out * radius, -out * radius * 0.95),
          (stem * 0.9, 0.0),
        ],
        detail.sides(STEM_SIDES),
      )
      .placed(&Frame::at(Vec3::Y * (height * up)).then(&stands));

      model.solid.add(&skirt, &pale, Shading::Soft);
    }

    if detail.shows(GILL_DEPTH * radius) {
      // The gills: thin plates hanging under the cap from the stem to the rim.
      let gills = detail.count(kind.gills).max(8);

      for gill in 0..gills {
        let out = spoke(Vec3::Y, TAU * real(gill) / real(gills));
        let half = Vec3::Y * (GILL_DEPTH * radius / 2.0);
        let inner = out * (stem * 1.2) + Vec3::Y * (UNDERSIDE_RISE * radius) - half;
        let outer =
          out * (radius * (1.0 - RIM_THICKNESS * 2.0)) + Vec3::Y * (RIM_THICKNESS * radius * 0.5);

        model.sheets.add(
          &ribbon(&[(inner, half), (outer, half * 0.4)]).placed(&rim),
          &pale,
          Shading::Flat,
        );
      }
    }

    if !detail.shows(GILL_DEPTH * radius) {
      // Too far off for gills: the pale of them as one shallow cone under the cap, so
      // that the cap's underside keeps its colour.
      let under = lathe(
        &[
          (stem * 1.2, (UNDERSIDE_RISE - GILL_DEPTH) * radius),
          (
            radius * (1.0 - RIM_THICKNESS * 2.0),
            -GILL_DEPTH * radius * 0.4,
          ),
          (
            radius * (1.0 - RIM_THICKNESS * 2.0),
            RIM_THICKNESS * radius * 0.5,
          ),
          (stem * 1.2, UNDERSIDE_RISE * radius),
        ],
        sides,
      )
      .placed(&rim);

      model.solid.add(&under, &pale, Shading::Soft);
    }

    let (wart, proud) = kind.wart;

    if detail.shows(wart * radius * 2.0) {
      let dome = (kind.dome * open + (1.0 - open)) * radius;

      let warts = detail.count(kind.warts).max(1);

      for mark in 0..warts {
        // Spread over the dome by the golden angle: each a little farther from the
        // top than the last, so none lines up with another.
        let down = FRAC_PI_2 * (1.0 - WART_SPREAD * ((real(mark) + 0.5) / real(warts)).sqrt());
        let out = spoke(Vec3::Y, GOLDEN_ANGLE * real(mark));
        let on_dome =
          out * (radius * down.cos()) + Vec3::Y * (RIM_THICKNESS * radius + dome * down.sin());
        let size = wart * radius * between(&mut rng, 0.6, 1.2);
        let frame = Frame::IDENTITY
          .scaled(Vec3::new(size, size * proud, size))
          .moved(on_dome)
          .then(&rim);
        let seed = prop
          .seed()
          .wrapping_add(u32::try_from(at * warts + mark).unwrap_or(0));

        model.solid.add(
          &lump(1.0, 0, 0.3, seed).placed(&frame),
          &wart_paint,
          Shading::Round,
        );
      }
    }
  }

  fit_height(&mut model, TOADSTOOL_HEIGHT);

  Some(model)
}
