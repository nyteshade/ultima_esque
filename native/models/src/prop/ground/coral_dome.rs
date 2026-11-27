//! A dome coral: `coral_b`.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::real;
use crate::prop::{Prop, PropSize};
use crate::shape::{lathe, lump};

use super::dice::Dice;
use super::parted::parted;
use super::parts::Parts;

/// The size of the coral: a brain coral (Diploria, Colpophyllia), a boulder-shaped
/// colony whose surface is a maze of ridges and valleys. Colonies stand 0.2–1.8 m and
/// are half as wide again as they are high; 0.7 m at the catalog's 0.6–1.6 gives
/// 0.42–1.12 m. Same height as `domeCoral` in `renderer/models/props/coral.js`, near
/// enough (0.75 m).
pub(super) const SIZE: PropSize = PropSize {
  reference_height: 0.7,
  real_range: (0.2, 1.8),
  catalog_scale: (0.6, 1.6),
};

/// Colour of the living coral on its ridges. Same value as `coral_b` in
/// `renderer/models/props/index.js`.
const VIOLET: [u8; 3] = [0xb5, 0x8a, 0xd6];

/// How bright the flanks of a ridge and the floor of a valley are against the ridge's
/// crest: a brain coral's valleys are darker, often greener, than its ridges.
const FLANK_TONE: f64 = 0.8;

/// See [`FLANK_TONE`].
const VALLEY_TONE: f64 = 0.55;

/// Colour of the colony's growing rim, where the living tissue is thin over new white
/// skeleton: the ridge colour paled toward bone.
const RIM: [u8; 3] = [0xe2, 0xd3, 0xea];

/// Colour of the dead rock the colony has grown over: old reef limestone.
const ROCK: [u8; 3] = [0x8f, 0x8a, 0x7c];

/// Radius of the mound, as a multiple of its height: a brain coral is a flattened
/// hemisphere, 1.5–2 times as wide as high.
const RADIUS_SHARE: f64 = 0.85;

/// Distance from one ridge to the next, in metres: 7.5 cm. The grooved brain coral's
/// are 1–2 cm and the boulder brain coral's up to 3 cm; this is drawn three to four
/// times life, so that the skin's points (2 cm apart, see [`GRID`]) fall three or four
/// to each ridge and valley: at 5 cm they fell two or three and the maze broke into
/// square knobs. Ridges at life size would take twenty times the triangles to show.
const RIDGE_PITCH: f64 = 0.075;

/// How far a ridge stands above the floor of the valley beside it, in metres: about a
/// third of the pitch, as deep as the real valleys are for their width.
const RELIEF: f64 = 0.025;

/// How many waves the maze of ridges is summed from. A few plane waves of one length and
/// chance directions add up to ridges of even width that run a way, bend and fork,
/// which is the pattern of a brain coral; many more and the ridges break into knobs.
const WAVES: usize = 5;

/// How sharply the sum of the waves is squared off into ridge and valley: higher makes
/// flat-topped ridges with steep sides.
const RIDGE_GAIN: f64 = 1.6;

/// The share of the squared-off wave above which a face is a ridge's crest, and below
/// whose negative it is a valley's floor.
const CREST: f64 = 0.35;

/// Height of the rim, as a share of the mound's height: below it the ridges fade out
/// and the colour pales.
const RIM_SHARE: f64 = 0.1;

/// Sides round the mound and bands from rim to top up close: points 2 cm apart at the
/// rim, three or four to each ridge and valley.
const GRID: (usize, usize) = (200, 56);

/// How bright a ridge's crest is on the smooth skin of the middle distance: less than
/// the 1 it is up close, where each ridge also shades the valley beside it.
const MAZE_CREST: f64 = 0.86;

/// Sides and bands of the mound where its maze is kept as colour, as it would have up
/// close: the middle distance builds half of each, 96 by 24, corners 4.5 cm apart at
/// the rim, about two to each ridge and each valley.
const MAZE_GRID: (usize, usize) = (192, 48);

/// Sides and bands of the mound where it is one colour, as it would have up close:
/// from far off a quarter of each is built, on the horizon an eighth.
const PLAIN_GRID: (usize, usize) = (64, 16);

/// How many swellings the mound has, and how far each pushes it out of round, as a
/// share of its radius: a big colony is lobed, not a true dome.
const LOBES: (usize, f64) = (5, 0.24);

/// How far the mound's foot goes below the ground, in metres.
const SUNK: f64 = 0.05;

/// The rock under the colony: its radius as a multiple of the mound's, its height as a
/// share of the mound's, and how lumpy it is.
const BASE: (f64, f64, f64) = (1.12, 0.22, 0.25);

/// How many times the rock's ball is cut up close.
const BASE_CUTS: u32 = 2;

/// How much darker the underside is than the top.
const UNDERSIDE: f64 = 0.35;

/// How much one coral's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.08;

/// Sets a dome coral's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 907;

/// The maze of ridges at a point: positive on a ridge, negative in a valley, squared off
/// between -1 and 1. `waves` are the plane waves it is summed from, each its direction
/// times its turns per metre, and its phase.
fn maze_at(waves: &[(Vec3, f64)], point: Vec3) -> f64 {
  let sum: f64 = waves
    .iter()
    .map(|&(wave, phase)| (wave.dot(point) + phase).cos())
    .sum();

  (sum / real(waves.len().max(1)).sqrt() * RIDGE_GAIN).clamp(-1.0, 1.0)
}

/// A brain coral: a lobed mound on a rock, its surface a maze of ridges and valleys
/// raised in the skin up close and painted on it from farther off, paler at the rim.
pub(super) fn coral_dome(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = SIZE.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let radius = height * RADIUS_SHARE;
  let waves: Vec<(Vec3, f64)> = (0..WAVES)
    .map(|_| (dice.direction() * (TAU / RIDGE_PITCH), dice.angle()))
    .collect();
  let lobes: Vec<(Vec3, f64)> = (0..LOBES.0)
    .map(|_| {
      (
        Vec3::Z.turned_y(dice.angle()),
        dice.between(-LOBES.1, LOBES.1),
      )
    })
    .collect();
  let maze = |point: Vec3| maze_at(&waves, point);
  let fade = |point: Vec3| ((point.y / height - RIM_SHARE) / RIM_SHARE).clamp(0.0, 1.0);
  let (raised, painted, (sides, bands)) = match detail.lod {
    Lod::Near => (true, true, (detail.sides(GRID.0), detail.bands(GRID.1))),
    Lod::Middle => (
      false,
      false,
      (detail.sides(MAZE_GRID.0), detail.bands(MAZE_GRID.1)),
    ),
    Lod::Far | Lod::Horizon => (
      false,
      false,
      (detail.sides(PLAIN_GRID.0), detail.bands(PLAIN_GRID.1)),
    ),
  };
  let mut profile = vec![(radius, -SUNK)];

  // Short of the horizon the profile also turns where the rim ends, so that every
  // level paints the same band of it pale, however coarse its other bands.
  let rim_top = (RIM_SHARE * 2.0).asin();
  let mut angles: Vec<f64> = (0..=bands)
    .map(|band| FRAC_PI_2 * real(band) / real(bands))
    .collect();

  if detail.lod != Lod::Horizon && !angles.iter().any(|angle| (angle - rim_top).abs() < ON_RIM) {
    angles.push(rim_top);
    angles.sort_by(f64::total_cmp);
  }

  profile.extend(
    angles
      .iter()
      .map(|angle| (radius * angle.cos(), height * angle.sin())),
  );

  let mound = lathe(&profile, sides).bent(|point| {
    let level = Vec3::new(point.x, 0.0, point.z).unit_or(Vec3::X);
    let swell: f64 = lobes
      .iter()
      .map(|&(toward, push)| push * level.dot(toward).max(0.0).powi(LOBE_FOCUS))
      .sum();
    // The lobes are fullest at the rim and die away to nothing at the top.
    let lobed = point + level * (radius * swell * (1.0 - point.y.max(0.0) / height));

    if !raised {
      return lobed;
    }

    let outward = Vec3::new(
      lobed.x / radius,
      lobed.y.max(0.0) / height,
      lobed.z / radius,
    )
    .unit_or(Vec3::Y);

    lobed + outward * (RELIEF * maze(point) * fade(point))
  });
  let living = Paint::new(VIOLET, Surface::Stone).shaded(UNDERSIDE);
  let paints = [
    living,
    living.toned(FLANK_TONE),
    living.toned(VALLEY_TONE),
    Paint::new(RIM, Surface::Stone).shaded(UNDERSIDE),
  ];

  if painted {
    let pieces = parted(&mound, paints.len(), |_, [a, b, c]| {
      let middle = (a + b + c) * (1.0 / 3.0);
      let ridge = maze(middle);

      if fade(middle) < 1.0 {
        3
      } else if ridge > CREST {
        0
      } else if ridge > -CREST {
        1
      } else {
        2
      }
    });

    for (piece, paint) in pieces.into_iter().zip(paints) {
      parts.solid(piece, paint, Shading::Round, false);
    }
  } else {
    // Farther off the ridges are not raised; the pale rim is told apart up to the
    // horizon, where it is under a pixel.
    let rimmed = detail.lod != Lod::Horizon;
    let pieces = parted(&mound, 2, |_, [a, b, c]| {
      usize::from(rimmed && fade((a + b + c) * (1.0 / 3.0)) < 1.0)
    });

    let [body, rim] = <[_; 2]>::try_from(pieces).unwrap_or_default();

    if detail.lod == Lod::Middle {
      // At the middle distance the maze is still a few pixels to a ridge: it is kept
      // as light and dark from corner to corner of a skin too coarse to raise it on.
      let waves = waves.clone();

      parts.toned_solid(body, living, Shading::Round, move |point| {
        VALLEY_TONE + (MAZE_CREST - VALLEY_TONE) * (maze_at(&waves, point) + 1.0) / 2.0
      });
    } else {
      parts.solid(
        body,
        living.toned(FLANK_TONE).mottled(BLUR_MOTTLE),
        Shading::Round,
        false,
      );
    }

    parts.solid(rim, paints[3], Shading::Round, false);
  }

  // On the horizon the rock is lost under the mound; nearer, it is never cut so coarse
  // that its outline draws in from the lumpy one seen up close.
  if detail.lod != Lod::Horizon {
    let rock = lump(1.0, detail.cuts(BASE_CUTS).max(1), BASE.2, prop.seed()).placed(
      &Frame::IDENTITY.scaled(Vec3::new(radius * BASE.0, height * BASE.1, radius * BASE.0)),
    );

    parts.solid(
      rock,
      Paint::new(ROCK, Surface::Stone).shaded(UNDERSIDE),
      Shading::Round,
      false,
    );
  }

  parts.grown_to(height)
}

/// How tightly a lobe is held to its own side of the mound: the power its direction's
/// agreement with a point's is raised to.
const LOBE_FOCUS: i32 = 2;

/// How near a band's edge must already lie to where the rim ends, in radians of the
/// profile, for no edge to be added there: a hundredth of a degree.
const ON_RIM: f64 = 1.7e-4;

/// How far the blurred colour of the mound wanders from point to point, as a share:
/// what is left of the ridges' light and dark.
const BLUR_MOTTLE: f64 = 0.12;
