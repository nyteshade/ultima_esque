//! What stands out of a hedgerow: a tall hawthorn left uncut, or a hedgerow tree grown
//! up from it, or a gap.

use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::Collider;
use crate::number::real;

use crate::landmark::kit::{Chance, Kit, ROUND_SIDES};
use crate::landmark::palette::DARK_TIMBER;

use super::billow::Billow;

/// What stands out of one stretch of hedgerow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Standout {
  /// Nothing: the hedge alone.
  None,
  /// A gap, thinned to bare stems.
  Gap,
  /// A hawthorn left uncut, standing a man's height over the hedge.
  Hawthorn,
  /// A small tree grown up out of the hedge: a field maple or an ash.
  Tree,
}

/// Which of the hedgerow's leaf colours a hawthorn and a tree are.
const HAWTHORN_SHRUB: usize = 0;

/// See [`HAWTHORN_SHRUB`].
pub(super) const TREE_SHRUB: usize = 3;

/// A tall hawthorn: its height, the radius of its stems, and the least and largest
/// radius of its billows, in metres. Hawthorn left uncut grows to 5 or 6 m; this one
/// has been cut back once, to about 3.5.
const HAWTHORN: (f64, f64, (f64, f64)) = (3.4, 0.06, (0.55, 0.75));

/// How many billows the hawthorn's crown is up close and from far off, and how many
/// stems it has.
const HAWTHORN_PARTS: (usize, usize, usize) = (6, 3, 3);

/// How far the hawthorn's stems stand apart at the foot and at the crown, in metres.
const HAWTHORN_STEMS: (f64, f64) = (0.2, 0.4);

/// A hedgerow tree: its height, its trunk's radius at the foot and at the crown, and
/// the height its crown starts at, in metres. A field maple of forty years stands 7 to
/// 10 m; one grown out of a hedge and topped for poles, about 7.
const TREE: (f64, (f64, f64), f64) = (7.0, (0.16, 0.08), 2.6);

/// How many billows the tree's crown is up close and from far off, and the least and
/// largest radius of one up close.
const TREE_CROWN: (usize, usize, (f64, f64)) = (14, 5, (0.7, 1.05));

/// How far the tree's trunk leans off upright at its top, in metres: a hedgerow tree
/// leans away from the wind and toward the open field's light.
const TREE_LEAN: f64 = 0.45;

/// How far up into its crown the trunk runs, as a share of the crown's half height.
const TRUNK_INTO_CROWN: f64 = 0.3;

/// Where the tree's two limbs leave the trunk, in metres above the crown's foot, how
/// far their ends stray up and across about the crown's edge, and how thick they are
/// at each end beside the trunk's top.
const LIMBS: (f64, (f64, f64), (f64, f64)) = (0.4, (0.4, 0.6), (0.8, 0.3));

/// How wide a crown spreads beside its largest billow: a hawthorn's and a tree's.
const SPREAD: (f64, f64) = (1.3, 1.6);

/// How far from the middle of the crown, as shares of the crown's spread across and
/// its depth up and down, its billows are scattered.
const CROWN_SCATTER: (f64, f64) = (0.65, 0.45);

/// How large the one billow a crown is drawn as on the horizon is, as a share of the
/// crown's reach: it covers what the crown's several billows cover, gaps and all.
const ONE_BILLOW: f64 = 0.9;

/// How tall a crown's billow is beside its width: the least and the most.
const BILLOW_UP: (f64, f64) = (0.75, 0.95);

/// How far a hawthorn's crown drawn as one billow reaches across, as a share of its
/// width: the crown's several billows leave gaps between them, and one billow that
/// covered their full spread would stand wider than they do seen from the side. A
/// tree's crown is a spread of leaves and not a ball, so it keeps its full width.
const ONE_BILLOW_ACROSS: f64 = 0.8;

/// Adds what stands out of the hedge at `place` metres along: its stems or trunk as
/// solids, its collider, and returns the billows of its crown for the hedge to clothe.
/// From far off the crown is fewer, larger billows of the same spread.
pub(super) fn grow_standout(
  kit: &mut Kit,
  standout: Standout,
  place: f64,
  depth: f64,
  chance: &mut Chance,
) -> Vec<Billow> {
  let wood = Paint::new(DARK_TIMBER, Surface::Bark);
  let close = kit.is_close();

  match standout {
    Standout::None | Standout::Gap => Vec::new(),
    Standout::Hawthorn => {
      let (height, stem, radius) = HAWTHORN;
      let (near, far, stems) = HAWTHORN_PARTS;
      let crown = Vec3::new(place, height - radius.1, 0.0);
      let (foot_apart, top_apart) = HAWTHORN_STEMS;

      // On the horizon the stems are far under a pixel.
      for _ in 0..if kit.is_horizon() { 0 } else { stems } {
        let foot = Vec3::new(
          place + chance.about(foot_apart),
          0.0,
          chance.about(depth * foot_apart),
        );
        let head = crown + Vec3::new(chance.about(top_apart), -radius.0, chance.about(top_apart));

        kit.rod((foot, stem), (head, stem / 2.0), ROUND_SIDES / 2, &wood);
      }

      let (count, grown) = crown_count(kit, near, far);

      crown_billows(
        crown,
        (radius.1 * SPREAD.0, radius.1),
        ((radius.0 * grown, radius.1 * grown), radius.1),
        count,
        HAWTHORN_SHRUB,
        ONE_BILLOW_ACROSS,
        chance,
      )
    }
    Standout::Tree => {
      let (height, (foot, top), crown_foot) = TREE;
      let (near, far, radius) = TREE_CROWN;
      let lean = Vec3::new(chance.about(TREE_LEAN), 0.0, chance.about(TREE_LEAN));
      let crown_half = (height - crown_foot) / 2.0;
      let crown = Vec3::new(place, crown_foot + crown_half, 0.0) + lean;
      let base = Vec3::new(place, 0.0, 0.0);

      let trunk_top = crown + Vec3::Y * (crown_half * TRUNK_INTO_CROWN);

      // The trunk blocks a walker; on the horizon it is far under a pixel.
      kit.collide(Collider::round(place, 0.0, foot, trunk_top.y));

      if !kit.is_horizon() {
        kit.rod((base, foot), (trunk_top, top), ROUND_SIDES, &wood);
      }

      if close {
        let (from, (up, across), (thick, thin)) = LIMBS;

        // Two limbs into the crown, either side.
        for side in [-1.0, 1.0] {
          let from = base + lean * 0.5 + Vec3::Y * (crown_foot + from);
          let to = crown + Vec3::new(side * radius.1, chance.about(up), chance.about(across));

          kit.rod(
            (from, top * thick),
            (to, top * thin),
            ROUND_SIDES / 2,
            &wood,
          );
        }
      }

      let (count, grown) = crown_count(kit, near, far);

      crown_billows(
        crown,
        (radius.1 * SPREAD.1, crown_half),
        ((radius.0 * grown, radius.1 * grown), radius.1),
        count,
        TREE_SHRUB,
        1.0,
        chance,
      )
    }
  }
}

/// How many billows a crown of `near` billows up close is at the level being built,
/// and how much larger each is: `far` of them from far off, and one on the horizon.
fn crown_count(kit: &Kit, near: usize, far: usize) -> (usize, f64) {
  if kit.is_close() {
    (near, 1.0)
  } else if kit.is_horizon() {
    (1, scale(near, 1))
  } else {
    (far, scale(near, far))
  }
}

/// How much larger each of `far` billows is than each of `near`, so they fill about
/// the same volume: as the cube root of their counts' ratio.
fn scale(near: usize, far: usize) -> f64 {
  (real(near) / real(far.max(1))).cbrt()
}

/// `count` billows of `shrub`, each of a radius between `radius.0` and `radius.1`,
/// scattered about `middle` over `spread` metres across and up; `largest` is the
/// radius of the largest billow of the crown up close.
fn crown_billows(
  middle: Vec3,
  spread: (f64, f64),
  (radius, largest): ((f64, f64), f64),
  count: usize,
  shrub: usize,
  one_across: f64,
  chance: &mut Chance,
) -> Vec<Billow> {
  let reach_out = spread.0 * CROWN_SCATTER.0;

  (0..count)
    .map(|at| {
      // A crown drawn as one billow is the whole crown.
      let size = if count == 1 {
        (reach_out + largest) * ONE_BILLOW
      } else {
        chance.between(radius.0, radius.1)
      };
      // The first billow is the crown's heart, the rest round it, drawn in by as much
      // as they are larger than the largest billow up close, so that the crown keeps
      // its outline at every level.
      let scatter = if at == 0 { 0.0 } else { 1.0 };
      let angle = chance.angle() + real(at);
      let out = (reach_out + largest - size).clamp(0.0, reach_out) * scatter;
      let share = out / reach_out.max(f64::MIN_POSITIVE);

      Billow {
        middle: middle
          + Vec3::new(
            angle.cos() * out,
            chance.about(spread.1 * CROWN_SCATTER.1) * share,
            angle.sin() * out,
          ),
        reach: Vec3::new(
          size,
          size * chance.between(BILLOW_UP.0, BILLOW_UP.1),
          if count == 1 { size * one_across } else { size },
        ),
        shrub,
        seed: chance.seed(),
        // A crown has no long axis: its billows are lit from the crown's own middle, up
        // and all, as a broadleaf's leaves are.
        core: middle,
        along: Vec3::ZERO,
      }
    })
    .collect()
}
