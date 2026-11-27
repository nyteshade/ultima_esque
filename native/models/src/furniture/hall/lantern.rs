//! The great lamp of a lighthouse.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::number::real;
use crate::shape::lathe;

use super::super::kit::Kit;
use super::super::palette::{gold, iron};
use super::super::piece::Piece;
use super::super::piece_extent::{LANTERN_HEIGHT, LANTERN_RADIUS};

/// Colour of the lamp's light: the warm white of an oil flame behind glass.
const LIGHT: [u8; 3] = [0xff, 0xf2, 0xc0];

/// Strength of the lamp's light, in the browser version's point-light units: three
/// hearths, which fills the lamp room; the beam that crosses the sea is the renderer's.
const LIGHT_POWER: f64 = 40.0;

/// Colour of the lens glass: faintly green, as thick crown glass is.
const GLASS: [u8; 3] = [0xcf, 0xe6, 0xdc];

/// Height of the pedestal the lens stands on, in metres: it lifts the lens's middle to
/// about the eye.
const PEDESTAL: f64 = 1.0;

/// Radius of the lens drum, in metres: a third-order lens is a metre across; this is a
/// little under, to leave room for its brass frame.
const LENS_RADIUS: f64 = 0.42;

/// Height of the lens drum, in metres.
const LENS_HEIGHT: f64 = 0.7;

/// How many prism rings the lens is stepped into up close, above and below its middle
/// belt.
const RINGS: usize = 5;

/// How far each prism ring's edge stands out from the drum, in metres.
const RING_STEP: f64 = 0.03;

/// How many panels the lens has round it: sixteen flat faces, as a built-up lens has.
const PANELS: usize = 16;

/// How many brass bars hold the panels.
const BARS: usize = 8;

/// Radius of a brass bar, in metres.
const BAR: f64 = 0.012;

/// Sides of a bar up close.
const BAR_SIDES: usize = 5;

/// Height of the brass rings above and below the lens, in metres.
const BAND: f64 = 0.05;

/// Radius of the burner's flame inside the lens, in metres.
const BURNER: f64 = 0.08;

/// A lighthouse lamp: an iron pedestal, a drum of stepped glass prisms held in brass
/// bars between two brass rings, a burner alight inside and a vented cap with a knob.
pub(in crate::furniture) fn lantern(kit: &mut Kit, piece: &Piece) {
  let lens_foot = PEDESTAL + BAND;
  let lens_top = lens_foot + LENS_HEIGHT;

  kit.light(
    LIGHT,
    LIGHT_POWER,
    Vec3::Y * (lens_foot + LENS_HEIGHT / 2.0),
  );

  if kit.is_stand_in() {
    kit.stand_in(piece, &iron());

    return;
  }

  kit.turned_to(
    &iron(),
    &PEDESTAL_OUTLINE,
    (LANTERN_RADIUS, PEDESTAL),
    PANELS,
    Vec3::ZERO,
  );

  for foot in [PEDESTAL, lens_top] {
    kit.turned(
      &gold(),
      &[(LENS_RADIUS + BAR, foot), (LENS_RADIUS + BAR, foot + BAND)],
      PANELS,
      Vec3::ZERO,
    );
  }

  // The lens: a belt in the middle and stepped prism rings above and below, each a
  // sawtooth in the drum's outline.
  let rings = kit.detail.bands(RINGS);
  let belt = LENS_HEIGHT * BELT_SHARE;
  let step = (LENS_HEIGHT - belt) / 2.0 / real(rings);
  let inner = LENS_RADIUS - RING_STEP;
  let mut profile = Vec::new();

  for ring in 0..rings {
    let low = lens_foot + step * real(ring);

    profile.extend([(inner, low), (LENS_RADIUS, low + step)]);
  }

  profile.extend([(LENS_RADIUS, lens_foot + (LENS_HEIGHT - belt) / 2.0 + belt)]);

  for ring in 0..rings {
    let low = lens_top - step * real(rings - ring);

    profile.extend([(inner, low + step)]);

    if ring + 1 < rings {
      profile.push((LENS_RADIUS, low + step));
    }
  }

  kit.solid(
    lathe(&profile, kit.round_sides(PANELS, LENS_RADIUS)),
    &Paint::new(GLASS, Surface::Glass),
    Shading::Flat,
  );

  if kit.shows(BAR * 2.0) {
    for bar in 0..BARS {
      let angle = TAU * (real(bar) + 0.5) / real(BARS);
      let out = Vec3::new(angle.cos(), 0.0, angle.sin()) * (LENS_RADIUS + BAR / 2.0);

      kit.rod(
        &gold(),
        out + Vec3::Y * lens_foot,
        out + Vec3::Y * lens_top,
        (BAR, BAR),
        BAR_SIDES,
      );
    }
  }

  let cap_foot = lens_top + BAND;
  let knob = LANTERN_HEIGHT - cap_foot;
  kit.turned_to(
    &iron(),
    &CAP_OUTLINE,
    (LENS_RADIUS + BAR, knob),
    PANELS,
    Vec3::Y * cap_foot,
  );
  // The burner shows through the eye of whoever looks down the vent, and gives the
  // glass something to glow from: a flame standing on the pedestal, inside the drum.
  kit.flame(
    Vec3::Y * (PEDESTAL + BAND),
    BURNER,
    LENS_HEIGHT * BURNER_SHARE,
  );
}

/// The share of the lens's height taken by its plain middle belt.
const BELT_SHARE: f64 = 0.3;

/// The pedestal's outline as (share of the lamp's radius, share of the pedestal's
/// height): a broad foot, a waisted column and a table for the lens.
const PEDESTAL_OUTLINE: [(f64, f64); 5] = [
  (1.0, 0.0),
  (1.0, 0.08),
  (0.5, 0.2),
  (0.42, 0.85),
  (0.9, 1.0),
];

/// The cap's outline as (share of its radius, share of its height): a low cone, a neck
/// and a knob.
const CAP_OUTLINE: [(f64, f64); 5] = [(1.0, 0.0), (0.3, 0.55), (0.12, 0.6), (0.2, 0.8), (0.0, 1.0)];

/// Height of the burner's flame, as a share of the lens's height: its tip at the
/// lens's middle, where the prisms are aimed.
const BURNER_SHARE: f64 = 0.5;
