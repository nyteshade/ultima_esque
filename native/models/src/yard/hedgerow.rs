//! A field's hedgerow: hawthorn, blackthorn and hazel laid along a bank and left to
//! grow, a billowing mass of leaves with an uneven top, wider here and narrower there;
//! some stretches with a thin gap, a tall hawthorn or a tree standing out of the line.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{index, nearest, real, whole};

use crate::landmark::kit::{Chance, Kit, THIN_SIDES};
use crate::landmark::palette::DARK_TIMBER;

use super::billow::Billow;
use super::hedge_growth::HedgeGrowth;
use super::hedgerow_layout::{GAP_HALF, hedge_billows, summed_billows, summed_billows_up};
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

/// How far apart the billows the far level sums the hedge into stand, in metres.
const SUMMED: f64 = 0.8;

/// How far apart the billows the horizon level sums the hedge into stand, in metres:
/// three or four along a stretch, each standing for several of the far level's, so
/// that the stand-in is a handful of rounded masses and not one ridge.
const HORIZON_SUMMED: f64 = 3.4;

/// How far a horizon billow reaches up from its middle, as a share of its top: flatter
/// than a far level's, so that the stand-in shows the hedge's outline and not a row of
/// bright domes.
const HORIZON_UP: f64 = 0.55;

/// How far a horizon billow reaches along the hedge, as a share of the spacing between
/// them: further than a far level's, so that three of them cover the stretch end to end
/// as the far level's many do.
const HORIZON_LONG: f64 = 0.55;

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

/// How far each stretch of a field's hedgerow strays past the length and thickness it
/// was asked for, in metres, in the order of [`HedgeGrowth::STRETCHES`]: west, east,
/// north and south. The billows wander either side of the line and run on into the next
/// stretch, and a hawthorn's or a tree's crown stands out of it. Each figure is the most
/// that stretch strays on that side, measured over every level of detail and over
/// lengths of 5 to 40 m; the test at the foot of `site/yard_ground.rs` holds the ground
/// written for a hedge to them.
const STRAYS: [(f64, f64, f64, f64); HedgeGrowth::STRETCHES as usize] = [
  (0.92, 1.14, 0.28, 0.34),
  (1.13, 1.04, 0.37, 0.21),
  (0.61, 0.97, 0.29, 0.22),
  (0.79, 1.03, 0.33, 0.28),
  (0.98, 1.02, 1.38, 2.25),
  (1.15, 0.83, 0.31, 0.31),
  (0.93, 1.07, 1.06, 0.84),
  (0.76, 1.04, 0.34, 0.19),
  (0.88, 0.88, 0.30, 0.28),
  (0.90, 0.95, 0.30, 0.27),
  (0.97, 1.08, 0.30, 0.25),
  (0.82, 0.96, 0.74, 0.89),
];

/// How far stretch `stretch` of a field's hedgerow strays past the length and thickness
/// it was asked for, in metres: west, east, north and south.
pub(crate) fn stray(stretch: u8) -> (f64, f64, f64, f64) {
  STRAYS
    .get(usize::from(stretch))
    .copied()
    .unwrap_or(STRAYS[0])
}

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
    // From beyond half a kilometre the hedge is a few billows, each standing for
    // several of the far level's: the same rounded masses, fewer and larger, so that
    // the stand-in is lit as the hedge it stands for is.
    // A stretch with a hawthorn or a tree in it gives the crown a billow of its own, so
    // the hedge itself is summed into fewer: the stand-in is given 64 triangles.
    let spacing = if crown.is_empty() {
      HORIZON_SUMMED
    } else {
      HORIZON_SUMMED * 2.0
    };

    billows = summed_billows_up(&billows, depth, spacing, HORIZON_UP, HORIZON_LONG);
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
