//! What sets one broadleaf apart from its neighbours of the same kind seen from above:
//! the shade of its leaves. (Its crown's width, lumps and lean already differ from tree
//! to tree as it is grown; its stand-in for the horizon is fitted to that crown, and
//! leaning or widening the grown tree afterward broke the fit.)

use world::rng::Mulberry32;

use crate::prop::tree::leaf_tint::LeafTint;

use super::habit::{Habit, Leaves};

/// Mixed into a tree's seed for these draws, so that they come from a generator of
/// their own and every choice that grows the tree stays as it was. Any fixed number
/// serves.
const VARIETY_SALT: u32 = 0x7661_7279;

/// The habit of the kind `habit` with its leaves tinted for the individual grown from
/// `seed`.
pub(super) fn varied(habit: &Habit, seed: u32) -> Habit {
  let tint = LeafTint::drawn(&mut Mulberry32::new(seed ^ VARIETY_SALT));

  Habit {
    leaves: Leaves {
      color: tint.of(habit.leaves.color),
      young: tint.of(habit.leaves.young),
      ..habit.leaves
    },
    ..*habit
  }
}
