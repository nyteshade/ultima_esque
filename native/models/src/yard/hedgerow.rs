//! A field's hedgerow: hawthorn, blackthorn and hazel laid along a bank and left to
//! grow, a billowing mass of leaves with an uneven top, wider here and narrower there;
//! some stretches with a thin gap, a tall hawthorn or a tree standing out of the line.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{index, nearest, real, whole};

use crate::landmark::kit::{Chance, Kit, THIN_SIDES};
use crate::landmark::palette::DARK_TIMBER;

use super::billow::Billow;
use super::hedge_growth::HedgeGrowth;
use super::hedgerow_layout::{GAP_HALF, hedge_billows, summed_billows};
use super::hedgerow_ridge::horizon_ridge;
use super::hedgerow_tree::{Standout, grow_standout};

/// How far from the middle of a stretch what stands out of it may be, as a share of
/// the stretch's length: clear of the ends, where the next stretch begins.
const STANDOUT_REACH: f64 = 0.3;

/// How far apart the stems in a gap stand, in metres, and their radius at the foot:
/// laid hawthorn stems a hand apart.
const STEMS: (f64, f64) = (0.16, 0.025);

/// How high a stem in a gap rises, in metres, and how far its top leans each way along
/// and across the hedge: the pleachers were laid at a slant.
const STEM_RISE: (f64, f64, f64) = (0.9, 0.25, 0.15);

/// How far across the hedge the stems in a gap stand, as a share of its thickness.
const STEM_SPREAD: f64 = 0.3;

/// How much thinner a stem is at its top than at its foot.
const STEM_TAPER: f64 = 0.5;

/// How many cross-sections the ridge that stands for a stretch on the horizon is drawn
/// through: six (56 triangles), enough to show a gap and the rise and fall of the top;
/// four (36) where a tree's or a hawthorn's crown (20) stands out of it, to keep within
/// the 64 a thing on the horizon is given.
const RIDGE_STATIONS: (usize, usize) = (6, 4);

/// How far apart the billows the far level sums the hedge into stand, in metres.
const SUMMED: f64 = 0.8;

/// How many leaves cover each square metre of a billow's outside, up close: each 9 by
/// 6 cm leaf (a sprig of several) covers 27 cm², and they overlap a little.
const LEAVES_PER_SQUARE_METRE: f64 = 300.0;

/// The most leaves one shrub of the hedge is given up close.
const MOST_LEAVES: usize = 12_000;

/// Length and width of one leaf card, in metres: a sprig of hawthorn or hazel seen as
/// one blade.
const LEAF: (f64, f64) = (0.09, 0.06);

/// The longest a leaf is drawn from across a field, in metres.
const LARGEST_LEAF: f64 = 0.18;

/// How much of the wind the leaves take, 0–1: an uncut hedge tosses more than a
/// clipped one's 0.25.
const LEAF_WIND: f64 = 0.4;

/// How much darker the foot of the hedge is than its top, 0–1. Same as the clipped
/// hedge's `SHADE`.
const SHADE: f64 = 0.35;

/// How much darker the twigs and shade inside the billows are than the leaves.
const INNER_TONE: f64 = 0.65;

/// The leaves of the hedge's shrubs: hawthorn's fresh green, blackthorn's darker and
/// bluer leaf, hazel's paler one, and the leaf of a hedgerow tree (field maple, ash).
/// The hawthorn's is the clipped hedge's new growth.
const SHRUBS: [[u8; 3]; 4] = [
  [0x4f, 0x7d, 0x3c],
  [0x3c, 0x62, 0x37],
  [0x68, 0x8e, 0x46],
  [0x5b, 0x8c, 0x3f],
];

/// Which of [`SHRUBS`] a billow of the hedge itself may be: the first three.
const HEDGE_SHRUBS: usize = 3;

/// What stands out of each of the [`HedgeGrowth::STRETCHES`] stretches, lowest first:
/// a tree, two tall hawthorns and two gaps in twelve, scattered by the rule's heights.
const STANDOUTS: [Standout; 12] = [
  Standout::None,
  Standout::None,
  Standout::Gap,
  Standout::None,
  Standout::Tree,
  Standout::None,
  Standout::Hawthorn,
  Standout::None,
  Standout::Gap,
  Standout::None,
  Standout::None,
  Standout::Hawthorn,
];

/// Seed of a stretch's billows, leaves and stems; each stretch adds its own number.
const SEED: u32 = 0x6865_6467;

/// The plain name of stretch `stretch` of a field's hedgerow, by what stands out of
/// it.
pub(super) fn hedgerow_name(stretch: u8) -> &'static str {
  match STANDOUTS.get(usize::from(stretch)) {
    Some(Standout::Gap) => "hedgerow-gap",
    Some(Standout::Hawthorn) => "hedgerow-hawthorn",
    Some(Standout::Tree) => "hedgerow-tree",
    _ => "hedgerow",
  }
}

/// Builds stretch `stretch` of a field's hedgerow, `width` metres along x and `depth`
/// thick along z. It blocks a walker all along, gap and all: a gap is a thin place,
/// not a way through; the rule's gateways are those.
pub(super) fn build(width: f64, depth: f64, stretch: u8, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let seed = SEED + u32::from(stretch);
  let height = HedgeGrowth::height_of(stretch);
  let standout = STANDOUTS
    .get(usize::from(stretch))
    .copied()
    .unwrap_or(Standout::None);
  let mut chance = Chance::new(seed, 0);
  let place = chance.about(width * STANDOUT_REACH);
  let gap = (standout == Standout::Gap).then_some(place);
  let mut billows = hedge_billows((width, depth, height), gap, HEDGE_SHRUBS, &mut chance);

  kit.collide(Collider::rect(0.0, 0.0, width / 2.0, depth / 2.0, height));

  let crown = grow_standout(&mut kit, standout, place, depth, &mut chance);

  if kit.is_horizon() {
    // From beyond half a kilometre the hedge is one ridge along the far level's
    // billows, with their rising and falling top.
    let stations = if crown.is_empty() {
      RIDGE_STATIONS.0
    } else {
      RIDGE_STATIONS.1
    };

    kit.add(
      &horizon_ridge(&summed_billows(&billows, depth, SUMMED), depth, stations),
      &body(0),
      Shading::Flat,
    );
    billows.clear();
  } else if !kit.is_close() {
    billows = summed_billows(&billows, depth, SUMMED);
  }

  billows.extend(crown);

  for billow in &billows {
    billow.add(&mut kit, &body(billow.shrub));
  }

  if kit.is_close() {
    if let Some(place) = gap {
      gap_stems(&mut kit, place, depth, &mut chance);
    }

    hedge_leaves(&mut kit, &billows, seed);
  }

  kit.finish()
}

/// The paint of the twigs and shade inside a billow of `shrub`.
fn body(shrub: usize) -> Paint {
  Paint::new(
    SHRUBS.get(shrub).copied().unwrap_or(SHRUBS[0]),
    Surface::Leaf,
  )
  .shaded(SHADE)
  .toned(INNER_TONE)
}

/// The bare stems that show in a gap at `place` metres along.
fn gap_stems(kit: &mut Kit, place: f64, depth: f64, chance: &mut Chance) {
  let wood = Paint::new(DARK_TIMBER, Surface::Bark);
  let count = whole(GAP_HALF * 2.0 / STEMS.0);
  let (rise, along, across) = STEM_RISE;

  for stem in 0..count {
    let x = place - GAP_HALF + STEMS.0 * (real(stem) + 0.5) + chance.about(STEMS.0 / 3.0);
    let z = chance.about(depth * STEM_SPREAD);
    let lean = Vec3::new(chance.about(along), 0.0, chance.about(across));

    kit.rod(
      (Vec3::new(x, 0.0, z), STEMS.1),
      (Vec3::new(x, rise, z) + lean, STEMS.1 * STEM_TAPER),
      THIN_SIDES,
      &wood,
    );
  }
}

/// The leaves over every billow, shrub by shrub, in proportion to each billow's
/// outside.
fn hedge_leaves(kit: &mut Kit, billows: &[Billow], seed: u32) {
  for (shrub, color) in SHRUBS.iter().enumerate() {
    let own: Vec<&Billow> = billows
      .iter()
      .filter(|billow| billow.shrub == shrub)
      .collect();
    let areas: Vec<f64> = own.iter().map(|billow| billow.area()).collect();
    let total: f64 = areas.iter().sum();
    let Some(first) = own.first().copied() else {
      continue;
    };
    let leaf = Paint::new(*color, Surface::Leaf)
      .shaded(SHADE)
      .blown(Wind::Even(LEAF_WIND));

    kit.leaves_up_to(
      nearest(total * LEAVES_PER_SQUARE_METRE).min(MOST_LEAVES),
      LEAF,
      LARGEST_LEAF,
      |chance| {
        let mut pick = chance.unit() * total;
        let mut chosen = first;

        for (billow, area) in own.iter().zip(&areas) {
          chosen = billow;

          if pick < *area {
            break;
          }

          pick -= area;
        }

        chosen.leaf_place(chance)
      },
      &leaf,
      seed + index(shrub),
    );
  }
}
