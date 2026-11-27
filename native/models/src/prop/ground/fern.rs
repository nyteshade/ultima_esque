//! A fern: `fern_a`.

use std::f64::consts::TAU;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::{nearest, real};
use crate::prop::{Prop, PropSize};
use crate::shape::{lump, tube};

use super::arc::Arc;
use super::blade::crossed;
use super::dice::Dice;
use super::fern_frond::{LOBES, frond_card, leaflets};
use super::parts::Parts;
use super::thinning::{Thinning, rung};

/// The size of the fern: a male fern (Dryopteris filix-mas), the common woodland fern
/// that grows as a shuttlecock of fronds from one crown. Its fronds are 0.6–1.5 m long
/// and stand 0.5–1.2 m; 0.9 m at the catalog's 0.7–1.4 gives 0.63–1.26 m. (The browser
/// version's fronds reached 1.3 m out but rose only 0.7 m.)
pub(super) const SIZE: PropSize = PropSize {
  reference_height: 0.9,
  real_range: (0.5, 2.0),
  catalog_scale: (0.7, 1.4),
};

/// The two greens of the fronds, used in turn. Same values as in
/// `renderer/models/props/fern.js`.
const GREENS: [[u8; 3]; 2] = [[0x4f, 0x90, 0x38], [0x3f, 0x7a, 0x2e]];

/// Colour of a frond's midrib: the straw green of a fern's rachis.
const MIDRIB: [u8; 3] = [0x7c, 0x86, 0x3c];

/// Colour of the crown the fronds leave and of the scales on a young frond: the brown
/// papery scales of a male fern. Same value as the crown in fern.js, warmed.
const SCALES: [u8; 3] = [0x5c, 0x40, 0x22];

/// How many fronds a crown carries at the stock quality: a grown male fern has 8–15.
const FRONDS: usize = 12;

/// Pairs of leaflets on a frond up close: a male fern has 20–35.
const PAIRS: usize = 30;

/// Stations of bare stalk below a frond's first leaflets up close.
const STALK_STATIONS: usize = 6;

/// Length of a frond, in metres before the plant is fitted to its height.
const FROND_LENGTH: f64 = 1.1;

/// The shortest frond, as a share of the longest.
const SHORTEST_FROND: f64 = 0.75;

/// How far from upright a frond leaves the crown, in radians, least and most: the
/// shuttlecock stands steeply, 20–35° from upright.
const LEAN: (f64, f64) = (0.25, 0.5);

/// How much further a frond has turned by its tip, in radians, least and most: it
/// arches over until its tip is level or hangs.
const BEND: (f64, f64) = (0.7, 1.0);

/// Radius of the crown the fronds leave, in metres: a male fern's rootstock is a stubby
/// 8–12 cm across.
const CROWN_RADIUS: f64 = 0.055;

/// Thickness of a frond's midrib, in metres: 4 mm.
const MIDRIB_WIDTH: f64 = 0.004;

/// How many young fronds stand curled in the middle of the crown.
const CROZIERS: usize = 3;

/// Height of a young frond, in metres, least and most.
const CROZIER_HEIGHT: (f64, f64) = (0.12, 0.24);

/// Radius of the curl at the top of a young frond, in metres.
const CURL_RADIUS: f64 = 0.028;

/// How far the curl winds, in turns: a crozier is rolled a turn and a half.
const CURL_TURNS: f64 = 1.5;

/// Thickness of a young frond at its foot, in metres, as a radius.
const CROZIER_RADIUS: f64 = 0.009;

/// Steps a young frond is cut into along its length up close, and sides round it.
const CROZIER_CUT: (usize, usize) = (14, 5);

/// The share of a young frond's length that is its straight stalk; the rest is curl.
const CROZIER_STALK: f64 = 0.45;

/// How much one fern's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.08;

/// How much one frond's brightness differs from another's, as a share either way.
const TONE_SPREAD: f64 = 0.1;

/// Sets a fern's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 307;

/// A fern: a shuttlecock of arching fronds round a scaly crown, each a midrib with
/// paired lobed leaflets, and young fronds still curled in the middle.
pub(super) fn fern(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = SIZE.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let thinning = Thinning::of(detail, PAIRS + STALK_STATIONS, false);
  let fronds = thinning.grown(FRONDS);
  let start = dice.angle();
  // From far off a frond is one sheet; one frond in four on the horizon.
  let carded = matches!(detail.lod, Lod::Far | Lod::Horizon);
  let kept = FROND_EVERY.get(rung(detail)).copied().unwrap_or(1);

  for (at, green) in (0..fronds).zip(GREENS.iter().cycle()) {
    let turn = start + TAU * (real(at) + dice.unit()) / real(fronds);
    let out = Vec3::Z.turned_y(turn);
    let length = FROND_LENGTH * dice.between(SHORTEST_FROND, 1.0);
    let arc = Arc {
      root: out * CROWN_RADIUS,
      out,
      length,
      lean: dice.between(LEAN.0, LEAN.1),
      bend: dice.between(BEND.0, BEND.1),
    };
    let paint =
      Paint::new(*green, Surface::Leaf).toned(dice.between(1.0 - TONE_SPREAD, 1.0 + TONE_SPREAD));
    let fine = arc.points(PAIRS + STALK_STATIONS);

    if !at.is_multiple_of(kept) {
      continue;
    }

    if carded {
      let widen = real(fronds) / real(fronds.div_ceil(kept));

      // The sheet is cut where the level's steps fall and where its outline turns.
      let mut coarse = thinning.stations(&arc);

      coarse.extend(
        CARD_TURNS
          .iter()
          .filter_map(|share| fine.get(nearest(share * real(fine.len() - 1)))),
      );
      coarse.sort_by(|a, b| a.share.total_cmp(&b.share));
      coarse.dedup_by(|a, b| a.share == b.share);
      parts.sheet(frond_card(&fine, &coarse, length, widen), paint, true);

      continue;
    }

    let every = LEAFLET_EVERY.get(rung(detail)).copied().unwrap_or(1);
    // Half the lobes on the rung past near, where a lobe of a centimetre is a pixel.
    let lobes = if detail.lod == Lod::Near {
      nearest(real(detail.bands(LOBES)) / detail.coarser.sqrt()).max(1)
    } else {
      0
    };

    parts.sheet(leaflets(&fine, length, lobes, every), paint, true);
    parts.sheet(
      crossed(&thinning.stations(&arc), MIDRIB_WIDTH),
      Paint::new(MIDRIB, Surface::Leaf),
      true,
    );
  }

  let scales = Paint::new(SCALES, Surface::Bark);

  if detail.shows(CURL_RADIUS * 2.0) {
    for _ in 0..CROZIERS {
      let tall = dice.between(CROZIER_HEIGHT.0, CROZIER_HEIGHT.1);
      let out = Vec3::Z.turned_y(dice.angle());
      let foot = out * (CROWN_RADIUS * dice.unit());
      let steps = detail.bands(CROZIER_CUT.0).max(3);
      let path: Vec<(Vec3, f64)> = (0..=steps)
        .map(|step| {
          let share = real(step) / real(steps);
          let thick = CROZIER_RADIUS * (1.0 - share * CROZIER_TAPER);

          if share <= CROZIER_STALK {
            return (foot + Vec3::Y * (tall * share / CROZIER_STALK), thick);
          }

          // The curl winds inward from the top of the stalk, tightening as it goes.
          let wound = (share - CROZIER_STALK) / (1.0 - CROZIER_STALK);
          let angle = TAU * CURL_TURNS * wound;
          let radius = CURL_RADIUS * (1.0 - wound * CURL_TIGHTENS);
          let middle = foot + Vec3::Y * tall + out * CURL_RADIUS;

          (
            middle - out * (radius * angle.cos()) + Vec3::Y * (radius * angle.sin()),
            thick,
          )
        })
        .collect();

      parts.solid(
        tube(&path, detail.sides(CROZIER_CUT.1)),
        scales.along(Vec3::Y),
        Shading::Soft,
        false,
      );
    }
  }

  // The crown: a scaly stump, sunk a little so no daylight shows under it on a slope.
  // Its scales lie up it, as the old frond bases they are rise from the rootstock.
  parts.solid(
    lump(
      CROWN_RADIUS * CROWN_SWELL,
      detail.cuts(CROWN_CUTS),
      CROWN_LUMPS,
      prop.seed(),
    ),
    scales.along(Vec3::Y),
    Shading::Round,
    false,
  );

  parts.grown_to(height)
}

/// Where along a frond its outline turns, as shares of its length: where the leaflets
/// begin (the end of the bare stalk, [`STALK_SHARE`]) and where they are longest (0.4 of
/// the leafy part on from there).
const CARD_TURNS: [f64; 2] = [0.18, 0.51];

/// One frond in how many is kept on each of the seven rungs of detail: all of them
/// until each is a single sheet, then every second and, on the horizon, every fourth,
/// each as many times as wide.
const FROND_EVERY: [usize; 7] = [1, 1, 1, 1, 1, 2, 4];

/// One pair of leaflets in how many is kept on each of the seven rungs, each as many
/// times as wide: a leaflet 2 cm wide is a pixel and a half at 30 m. From far off the
/// frond is one sheet and this is not used.
const LEAFLET_EVERY: [usize; 7] = [1, 1, 2, 4, 1, 1, 1];

/// How much thinner a young frond is at its curled end than at its foot, as a share.
const CROZIER_TAPER: f64 = 0.5;

/// How much the curl of a young frond tightens from its outside to its middle, as a
/// share of its radius.
const CURL_TIGHTENS: f64 = 0.7;

/// The crown's lump, as a multiple of the radius the fronds leave it at.
const CROWN_SWELL: f64 = 1.15;

/// How many times the crown's ball is cut up close: 80 triangles for a fist of scales.
const CROWN_CUTS: u32 = 1;

/// How lumpy the crown is, as a share of its radius: old frond bases stand out of it.
const CROWN_LUMPS: f64 = 0.3;
