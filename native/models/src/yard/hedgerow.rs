//! A field's hedgerow: hawthorn, blackthorn and hazel laid along a bank and left to
//! grow, a billowing mass of leaves with an uneven top, wider here and narrower there;
//! some stretches with a thin gap, a tall hawthorn or a tree standing out of the line.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{index, narrow, nearest, real, whole};

use crate::landmark::kit::{Chance, Kit, THIN_SIDES};
use crate::landmark::palette::{DARK_TIMBER, HEDGE_LEAF, HEDGE_LEAF_DARK, HEDGE_LEAF_PALE};
use crate::prop::tree::palette::OAK_LEAF;

use super::billow::Billow;
use super::hedge_growth::HedgeGrowth;
use super::hedgerow_layout::{GAP_HALF, hedge_billows, summed_billows};
use super::hedgerow_ridge::horizon_billows;
use super::hedgerow_tree::{Standout, TREE_SHRUB, grow_standout};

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

/// How far apart the billows the far level sums the hedge into stand, in metres: one
/// billow for each metre of hedge, so that the stand-in's top is as uneven as the hedge's
/// own and covers as much of it seen from above.
const SUMMED: f64 = 1.0;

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

/// How much darker the foot of the hedge is than its top, 0–1: a little more than the
/// clipped hedge's 0.35, so that a grown hedge's sides read as sides and not as its top
/// seen edge on.
const SHADE: f64 = 0.40;

/// How much darker the twigs and shade inside the billows are than the leaves.
const INNER_TONE: f64 = 1.0;

/// The leaves of the hedge's shrubs: hawthorn's green, blackthorn's darker and bluer
/// leaf, hazel's paler one, and the leaf of a hedgerow tree (field maple, ash), which is
/// the broadleaf trees' own leaf. The first is the hedge's base leaf, an eighth darker
/// than the trees' so that a hedge reads a little darker than the trees round it.
const SHRUBS: [[u8; 3]; 4] = [HEDGE_LEAF, HEDGE_LEAF_DARK, HEDGE_LEAF_PALE, OAK_LEAF];

/// Which of [`SHRUBS`] a billow of the hedge itself may be: the first three.
const HEDGE_SHRUBS: usize = 3;

/// How bright a hedgerow tree's crown is beside its leaf colour: what a broadleaf
/// crown's leaves come to together, its lowest at 0.62 and its inside at 0.55 of full
/// light. A crown is not lit as one flat leaf is.
const TREE_TONE: f64 = 0.70;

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

/// The plain name of stretch `stretch` of a field's hedgerow standing `height` steps of
/// [`HEIGHT_STEP`] metres tall, by what stands out of it and how tall it is: the model
/// book keeps one model per name, so the five heights are five models and not one per
/// stretch.
///
/// [`HEIGHT_STEP`]: super::hedge_growth::HEIGHT_STEP
pub(super) fn hedgerow_name(stretch: u8, height: u8) -> &'static str {
  let step = usize::from(height).clamp(
    usize::from(HedgeGrowth::LOWEST),
    usize::from(HedgeGrowth::HIGHEST),
  ) - usize::from(HedgeGrowth::LOWEST);
  let kind = match STANDOUTS.get(usize::from(stretch)) {
    Some(Standout::Gap) => 1,
    Some(Standout::Hawthorn) => 2,
    Some(Standout::Tree) => 3,
    _ => 0,
  };

  NAMES
    .get(step)
    .and_then(|of_height| of_height.get(kind))
    .copied()
    .unwrap_or("hedgerow")
}

/// The names of a field's hedgerow, by height step (1.5 m first) and then by what stands
/// out of it: nothing, a gap, a tall hawthorn, a tree.
const NAMES: [[&str; 4]; HedgeGrowth::HEIGHTS] = [
  [
    "hedgerow-1.5",
    "hedgerow-gap-1.5",
    "hedgerow-hawthorn-1.5",
    "hedgerow-tree-1.5",
  ],
  [
    "hedgerow-1.75",
    "hedgerow-gap-1.75",
    "hedgerow-hawthorn-1.75",
    "hedgerow-tree-1.75",
  ],
  [
    "hedgerow-2",
    "hedgerow-gap-2",
    "hedgerow-hawthorn-2",
    "hedgerow-tree-2",
  ],
  [
    "hedgerow-2.25",
    "hedgerow-gap-2.25",
    "hedgerow-hawthorn-2.25",
    "hedgerow-tree-2.25",
  ],
  [
    "hedgerow-2.5",
    "hedgerow-gap-2.5",
    "hedgerow-hawthorn-2.5",
    "hedgerow-tree-2.5",
  ],
];

/// Builds stretch `stretch` of a field's hedgerow, `width` metres along x and `depth`
/// thick along z, standing `height` steps of [`HEIGHT_STEP`] metres tall. It blocks a
/// walker all along, gap and all: a gap is a thin place, not a way through; the rule's
/// gateways are those.
///
/// [`HEIGHT_STEP`]: super::hedge_growth::HEIGHT_STEP
pub(super) fn build(width: f64, depth: f64, stretch: u8, height: u8, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let seed = SEED + u32::from(stretch);
  let height = HedgeGrowth::height_of(height);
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
    // From beyond half a kilometre the hedge is a few rounded masses standing for the
    // far level's many billows: the same shape, fewer and larger, so that the stand-in
    // is lit as the hedge it stands for is.
    billows = horizon_billows(&billows, depth, !crown.is_empty());
  } else if !kit.is_close() {
    billows = summed_billows(&billows, depth, SUMMED);
  }

  billows.extend(crown);

  // Up close the billow is the dark body under the leaves; from far off it is all that
  // is drawn, so it is painted the leaves' own colour.
  let tone = if kit.is_close() { INNER_TONE } else { 1.0 };

  for billow in &billows {
    billow.add(&mut kit, &body(billow.shrub, tone));
  }

  if kit.is_close() {
    if let Some(place) = gap {
      gap_stems(&mut kit, place, depth, &mut chance);
    }

    hedge_leaves(&mut kit, &billows, seed);
  }

  kit.finish()
}

/// How much a corner of a far stand-in counts toward the colour it is given, whatever
/// way it faces: a tenth, so that corners turned away still show between the others.
/// Same value as `SHOWS_FACING` in `prop/tree/broadleaf/build.rs`.
const SHOWS_FACING: f64 = 0.1;

/// How near a finer corner's way must be to a stand-in corner's way to be counted as
/// facing it: the cosine of twenty degrees, the cone the broadleaf's horizon stand-in
/// is painted over.
const FACING_WITHIN: f64 = 0.94;

/// Repaints `coarse`, a hedge's far stand-in, corner by corner from `finer`, the rung
/// before it: each corner takes the mean colour of the finer corners that face its way,
/// weighed by how much of each faces that way. A hedge's stand-in is a few large
/// billows where the finer level has many small ones, so its own faces are turned more
/// squarely to the sky than the crowd they stand for; painted this way it is lit as the
/// hedge it replaces is, from above and from the side alike.
pub(super) fn painted_like_leaves(coarse: &mut Model, finer: &Model) {
  let mut leaves: Vec<(Vec3, [f64; 3])> = Vec::new();

  for mesh in [&finer.solid, &finer.sheets] {
    for vertex in &mesh.vertices {
      let [x, y, z] = vertex.normal.map(f64::from);

      leaves.push((
        Vec3::new(x, y, z).unit_or(Vec3::Y),
        vertex.color.map(f64::from),
      ));
    }
  }

  if leaves.is_empty() {
    return;
  }

  for mesh in [&mut coarse.solid, &mut coarse.sheets] {
    for vertex in &mut mesh.vertices {
      let [x, y, z] = vertex.normal.map(f64::from);
      let toward = Vec3::new(x, y, z).unit_or(Vec3::Y);
      let (mut shown, mut weight) = ([0.0; 3], 0.0);

      for (way, color) in &leaves {
        if way.dot(toward) < FACING_WITHIN {
          continue;
        }

        let faces = way.dot(toward).max(0.0) + SHOWS_FACING;

        for (channel, total) in shown.iter_mut().enumerate() {
          *total += color[channel] * faces;
        }

        weight += faces;
      }

      if weight > 0.0 {
        vertex.color = shown.map(|channel| narrow(channel / weight));
      }
    }
  }
}

/// The paint of the twigs and shade inside a billow of `shrub`, `tone` times the leaf's
/// colour. Up close the billow is the dark body under the leaves; from far off it is all
/// that is drawn, so it is painted the leaves' own colour, which is what a hedge seen
/// across a field shows.
fn body(shrub: usize, tone: f64) -> Paint {
  Paint::new(
    SHRUBS.get(shrub).copied().unwrap_or(SHRUBS[0]),
    Surface::Leaf,
  )
  .shaded(SHADE)
  .toned(tone * shrub_tone(shrub))
}

/// How bright a billow of `shrub` is beside its leaf colour: a hedgerow tree's crown is
/// shaded as a crown is, the hedge's own shrubs are not.
fn shrub_tone(shrub: usize) -> f64 {
  if shrub == TREE_SHRUB { TREE_TONE } else { 1.0 }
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
      .toned(shrub_tone(shrub))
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
