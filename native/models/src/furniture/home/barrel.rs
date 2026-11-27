//! A barrel: staves, heads, hoops and a bung.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::math::{Frame, Vec3};
use crate::mesh::Shading;
use crate::number::real;
use crate::shape::lathe;

use super::super::form::{faced_out, pad};
use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, mixed, wood};
use super::super::piece::Piece;
use super::super::piece_extent::{BARREL_HEIGHT, BARREL_RADIUS};

/// How many staves a barrel has: a 225-litre barrique is raised from 28 to 32.
const STAVES: usize = 30;

/// The joint between two staves as it shows on the outside, in metres: the staves'
/// edges are a little rounded, so each joint is a shallow groove 3 mm wide.
const STAVE_JOINT: f64 = 0.003;

/// How proud of the bilge a bung or a hoop may stand, in metres, kept inside the room
/// the barrel is given.
const PROUD: f64 = 0.012;

/// Radius of the barrel at its widest, in metres: the room it is given less what stands
/// proud of it.
const BILGE: f64 = BARREL_RADIUS - PROUD;

/// Radius of the barrel at its two ends, as a share of the bilge: a barrique's head is
/// about five sixths of its bilge (0.56 m against 0.69 m).
const HEAD_SHARE: f64 = 0.84;

/// How far the heads are set in from the ends of the staves, in metres: the chime, an
/// inch and a quarter on a barrique.
const CHIME: f64 = 0.03;

/// Thickness of a stave, in metres: an inch of oak.
const STAVE: f64 = 0.025;

/// Thickness of a head's boards, in metres.
const HEAD: f64 = 0.02;

/// How many bands the bulge is cut into from end to end, up close.
const BANDS: usize = 10;

/// Where the six hoops sit, as shares of the barrel's height: a head hoop, a quarter
/// hoop and a bilge hoop at each end, as a cooper drives them.
const HOOPS: [f64; 6] = [0.035, 0.16, 0.3, 0.7, 0.84, 0.965];

/// How many hoops each end of the barrel has: head, quarter and bilge.
const HOOPS_AN_END: usize = 3;

/// The share of a barrel's side its hoops cover: six bands of twice
/// [`HOOP_HALF_WIDTH`] in [`BARREL_HEIGHT`], a quarter.
const HOOPED_SHARE: f64 = 6.0 * 2.0 * HOOP_HALF_WIDTH / BARREL_HEIGHT;

/// Half the width of a hoop, in metres: an inch-and-a-half iron band.
const HOOP_HALF_WIDTH: f64 = 0.019;

/// Thickness of a hoop, in metres: an eighth of an inch, drawn at twice that so the
/// band's edge takes the light.
const HOOP_THICKNESS: f64 = 0.006;

/// Radius of the bung, in metres: a two-inch hole stopped with a wooden plug.
const BUNG_RADIUS: f64 = 0.025;

/// Sides of the bung up close.
const BUNG_SIDES: usize = 10;

/// How much narrower the bung is at its outer end than where it is driven in.
const BUNG_TAPER: f64 = 0.8;

/// How much the colour of one stave differs from the next, as a share: boards from
/// different trees weather to different browns.
const STAVE_TONES: f64 = 0.12;

/// How much darker the heads are than the staves: they sit in the chime's shadow and
/// take the spill.
const HEAD_TONE: f64 = 0.8;

/// The barrel's radius at a share of its height: widest in the middle, drawing in to the
/// heads along a parabola, as a cooper's staves do.
fn radius_at(share: f64) -> f64 {
  let from_middle = share * 2.0 - 1.0;

  BILGE * (1.0 - (1.0 - HEAD_SHARE) * from_middle * from_middle)
}

/// A barrel standing on end, [`BARREL_HEIGHT`] tall.
pub(in crate::furniture) fn barrel(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    // Staves and hoops as the one colour they mix to.
    kit.stand_in(piece, &mixed(&wood(), &iron(), HOOPED_SHARE));

    return;
  }

  cask(kit);
}

/// The barrel itself, standing on y = 0 about the origin with its bung to the south:
/// separate bulging staves where their joints can be seen (one turned body otherwise),
/// two set-in heads, six iron hoops and a bung.
pub(in crate::furniture) fn cask(kit: &mut Kit) {
  let bands = kit.detail.bands(BANDS);

  if kit.shows(STAVE_JOINT) {
    let pitch = TAU / real(STAVES);

    for stave in 0..STAVES {
      let from = pitch * real(stave);
      let joint = STAVE_JOINT / BILGE;
      // A stave's face at a share across it and up it, `inset` metres under the
      // barrel's surface.
      let face = |inset: f64| {
        move |u: f64, v: f64| {
          let angle = from + joint / 2.0 + (pitch - joint) * u;
          let radius = radius_at(v) - inset;

          Vec3::new(
            radius * angle.cos(),
            BARREL_HEIGHT * v,
            radius * angle.sin(),
          )
        }
      };
      let tone = 1.0 + STAVE_TONES * (real(stave * STAVE_STRIDE % STAVES) / real(STAVES) - 0.5);

      kit.solid(
        pad(1, bands, face(0.0), face(STAVE)),
        &kit.grained(&wood().toned(tone), Vec3::Y),
        Shading::Flat,
      );
    }

    let head = radius_at(0.0) - STAVE / 2.0;

    for at in [CHIME, BARREL_HEIGHT - CHIME - HEAD] {
      kit.turned(
        &wood().toned(HEAD_TONE),
        &[(head, 0.0), (head, HEAD)],
        STAVES,
        Vec3::Y * at,
      );
    }
  } else {
    let body = wood();
    let head = radius_at(0.0) - STAVE;
    let mut profile = vec![(0.0, CHIME), (head, CHIME), (head, 0.0)];

    profile.extend((0..=bands).map(|band| {
      let share = real(band) / real(bands);

      (radius_at(share), BARREL_HEIGHT * share)
    }));
    profile.extend([
      (head, BARREL_HEIGHT),
      (head, BARREL_HEIGHT - CHIME),
      (0.0, BARREL_HEIGHT - CHIME),
    ]);
    kit.solid(
      lathe(&profile, kit.fair_sides(STAVES)),
      &kit.grained(&body, Vec3::Y),
      Shading::Soft,
    );
    // The head keeps its darker tone: a hair proud of the recess it lies in.
    kit.turned(
      &wood().toned(HEAD_TONE),
      &[(head, 0.0), (head, STAVE_JOINT)],
      STAVES,
      Vec3::Y * (BARREL_HEIGHT - CHIME),
    );
  }

  // Six hoops while one can be told from the next; farther off the three at each end
  // run together into one band as wide as the three, so the cask keeps its share of
  // iron and its colour.
  let hoops: Vec<(f64, f64)> = if kit.shows(HOOP_HALF_WIDTH * 2.0) {
    HOOPS
      .iter()
      .map(|&share| (share, HOOP_HALF_WIDTH))
      .collect()
  } else {
    HOOPS
      .as_chunks::<HOOPS_AN_END>()
      .0
      .iter()
      .map(|end| {
        (
          end.iter().sum::<f64>() / real(HOOPS_AN_END),
          HOOP_HALF_WIDTH * real(HOOPS_AN_END),
        )
      })
      .collect()
  };

  for (share, half_width) in hoops {
    let (low, high) = (
      BARREL_HEIGHT * share - half_width,
      BARREL_HEIGHT * share + half_width,
    );
    let (under, over) = (
      radius_at(low / BARREL_HEIGHT),
      radius_at(high / BARREL_HEIGHT),
    );
    let band = lathe(
      &[
        (under + HOOP_THICKNESS, low),
        (over + HOOP_THICKNESS, high),
        (over - HOOP_THICKNESS, high),
        (under - HOOP_THICKNESS, low),
        (under + HOOP_THICKNESS, low),
      ],
      kit.fair_sides(STAVES),
    );

    kit.solid(faced_out(band), &iron(), Shading::Soft);
  }

  if kit.shows(BUNG_RADIUS * 2.0) {
    let stood = Frame::IDENTITY
      .turned_about(Vec3::X, FRAC_PI_2)
      .moved(Vec3::new(0.0, BARREL_HEIGHT / 2.0, BILGE - STAVE));
    let bung = lathe(
      &[
        (BUNG_RADIUS, 0.0),
        (BUNG_RADIUS * BUNG_TAPER, PROUD + STAVE),
      ],
      kit.round_sides(BUNG_SIDES, BUNG_RADIUS),
    )
    .placed(&stood);

    // A bung is turned, its grain along its axis.
    kit.solid(
      bung,
      &kit.grained(&dark_wood(), stood.direction(Vec3::Y)),
      Shading::Soft,
    );
  }
}

/// The step from one stave to the next in the order their colours are dealt: a number
/// with no factor in common with [`STAVES`], so neighbours differ and no pattern shows.
const STAVE_STRIDE: usize = 7;
