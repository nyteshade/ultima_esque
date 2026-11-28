//! The ground each yard thing, tree and monument takes, as figures.
//!
//! A layout must not depend on any model's mesh: a level of detail redrawn must not
//! move or drop anything in a settlement. So the ground a thing takes is written down
//! here, and the tests at the foot of this file hold each figure to the model it
//! stands for (near enough that neither a thing's box nor its neighbour's is taken
//! wrongly, loosely enough that a model reshaped by a hand's breadth does not fail).

use crate::landmark::Monument;
use crate::prop::PropSpecies;
use crate::yard::{HedgeGrowth, YardItem, stray};

/// The box a thing fits in seen from above, before it is turned or placed: its least
/// and greatest x and its least and greatest z, in metres from its own origin.
pub(super) type GroundBox = (f64, f64, f64, f64);

/// A box of `half_x` and `half_z` each way about the origin.
const fn about(half_x: f64, half_z: f64) -> GroundBox {
  (-half_x, half_x, -half_z, half_z)
}

/// Height of one step of a wall stair and its going, in metres. Same values as `RISE`
/// and `GOING` in `yard/wall_stair.rs`.
const STAIR_STEP: (f64, f64) = (0.19, 0.28);

/// How much deeper a wall stair is than its own width, in metres: its parapet. Same
/// value as in `yard/wall_stair.rs`.
const STAIR_PARAPET: f64 = 0.3;

/// How far a ladder's foot stands out from what it leans on, as a share of its
/// height: the 0.54 m of a 4 m ladder.
const LADDER_LEAN: f64 = 0.135;

/// The box a yard thing fits in. Each figure is the model's own, to the centimetre,
/// at the time it was written; those of things with a length follow the length.
pub(super) fn yard_box(item: &YardItem) -> GroundBox {
  match *item {
    YardItem::Well => (-1.25, 1.27, -1.0, 1.0),
    YardItem::Fountain => about(2.86, 2.86),
    YardItem::Stall { .. } => (-2.22, 2.25, -1.05, 1.06),
    YardItem::Cart => (-1.13, 1.13, -1.2, 3.2),
    YardItem::Lamp => about(0.3, 0.23),
    YardItem::Fence { length } => (-length / 2.0, length / 2.0, -0.08, 0.09),
    YardItem::Hedge {
      width,
      depth,
      growth: HedgeGrowth::Clipped,
    } => about(width / 2.0 + 0.03, depth / 2.0 + 0.03),
    // A field's hedgerow strays past the length and thickness the rule asks for: its
    // billows wander either side of the line, run on into the next stretch, and a
    // hawthorn's or a tree's crown stands out of it.
    YardItem::Hedge {
      width,
      depth,
      growth: HedgeGrowth::Grown { stretch, .. },
    } => {
      let (west, east, north, south) = stray(stretch);

      (
        -width / 2.0 - west,
        width / 2.0 + east,
        -depth / 2.0 - north,
        depth / 2.0 + south,
      )
    }
    YardItem::Paving { width, depth, .. }
    | YardItem::Plot { width, depth }
    | YardItem::Pond { width, depth }
    | YardItem::TroddenEarth { width, depth } => about(width / 2.0, depth / 2.0),
    YardItem::Washing { length } => (-length / 2.0, length / 2.0, -0.1, 0.06),
    YardItem::Woodpile => about(1.2, 0.25),
    YardItem::Seat { .. } => about(1.0, 0.22),
    YardItem::Statue => about(0.82, 0.8),
    YardItem::Trough => about(0.66, 0.28),
    YardItem::HorseTrough => (-1.21, 1.21, -0.36, 0.63),
    YardItem::MountingBlock => about(0.36, 0.56),
    YardItem::HitchingRail => about(1.29, 0.1),
    YardItem::HandCart => (-0.65, 0.65, -1.4, 0.65),
    YardItem::Wheelbarrow => about(0.32, 0.86),
    YardItem::BoundaryWall { length } => about(length / 2.0, 0.3),
    YardItem::Flagpole { .. } => (-0.31, 1.84, -0.31, 0.3),
    YardItem::CabbageBed | YardItem::LeekBed => about(2.31, 0.76),
    YardItem::BeanRows => about(2.25, 0.75),
    YardItem::Hurdle { length } => (-length / 2.0, length / 2.0, -0.04, 0.08),
    YardItem::Paling { length } => (-length / 2.0, length / 2.0, -0.12, 0.04),
    YardItem::FieldGate => about(1.73, 0.1),
    YardItem::ChoppingBlock => (-0.83, 0.91, -0.81, 0.71),
    YardItem::Sawhorse => about(0.75, 0.38),
    YardItem::Ladder { height } => about(0.25, height * LADDER_LEAN),
    YardItem::LychGate => about(1.5, 1.34),
    YardItem::Stocks => (-1.03, 1.03, -0.69, 0.09),
    YardItem::NoticeBoard => about(0.82, 0.26),
    YardItem::HangingSign { .. } => (-0.04, 0.04, -0.01, 1.1),
    YardItem::Barrels => (-0.61, 1.4, -0.49, 0.73),
    YardItem::Crates => (-1.02, 0.88, -0.55, 1.21),
    YardItem::Sacks => (-0.94, 0.93, -0.49, 1.18),
    YardItem::StoneShot => about(0.88, 0.88),
    YardItem::HayRick => about(2.62, 2.69),
    YardItem::HayRack => about(1.05, 0.46),
    YardItem::DungHeap => (-1.71, 1.9, -1.31, 1.38),
    YardItem::MarketCross => about(1.77, 1.77),
    YardItem::Pump => (-0.65, 0.65, -1.07, 0.96),
    YardItem::Cistern => about(1.79, 1.79),
    YardItem::Kennel { length } => about(length / 2.0, 0.23),
    YardItem::WallStair { height, width } => about(
      (height / STAIR_STEP.0).ceil() * STAIR_STEP.1 / 2.0,
      (width + STAIR_PARAPET) / 2.0,
    ),
    YardItem::Beehive => about(0.26, 0.26),
    YardItem::HenCoop => (-0.9, 0.9, -0.62, 1.34),
    YardItem::PigSty => (-1.55, 1.55, -2.06, 1.91),
    YardItem::Dovecote => about(0.79, 0.79),
    YardItem::Grindstone => (-0.58, 0.58, -0.26, 0.41),
    YardItem::TreeGuard => about(0.59, 0.59),
    YardItem::TreeBench => about(1.13, 1.02),
    YardItem::Cresset => about(0.2, 0.2),
    YardItem::Quintain => about(1.44, 0.56),
    YardItem::ArcheryButt => (-0.78, 0.78, -1.01, 0.25),
    YardItem::Pell => (-0.11, 0.4, -0.11, 0.21),
  }
}

/// The box a monument fits in. Only the pier and the boat stand in a settlement; the
/// others stand alone on the land, and are given the ground of the largest of them.
pub(super) fn monument_box(monument: &Monument) -> GroundBox {
  match monument {
    Monument::Pier => (-1.21, 1.24, -2.0, 16.16),
    Monument::RowingBoat => (-0.67, 0.67, -2.01, 2.02),
    _ => about(LONE_MONUMENT, LONE_MONUMENT),
  }
}

/// Half the side of the ground a monument that stands alone is given, in metres: the
/// shrine's, the largest of them, is 4.4 m from its middle to its rim, and a cave
/// mouth's outcrop 5.7.
const LONE_MONUMENT: f64 = 6.0;

/// How far the furthest bough of a tree or the edge of any other prop reaches from
/// its trunk, in metres, over all its individuals: the oak 12.8, the apple 7.7, the
/// firs 3.7 and 4.8, the snow fir 2.4, the palm 9.4, the acacia 8.9, a haycock 1.9.
/// Anything else that might be planted is given the widest crown there is, the
/// jungle tree's.
pub(super) fn reach(species: PropSpecies) -> f64 {
  match species {
    PropSpecies::BroadleafA => 12.8,
    PropSpecies::BroadleafB => 7.7,
    PropSpecies::ConiferA => 3.7,
    PropSpecies::ConiferB => 4.8,
    PropSpecies::ConiferSnowA => 2.4,
    PropSpecies::PalmA => 9.4,
    PropSpecies::AcaciaA => 8.9,
    PropSpecies::HaystackA => 1.9,
    _ => WIDEST_CROWN,
  }
}

/// The reach of the widest crown there is, in metres: the jungle tree's 21 m across.
const WIDEST_CROWN: f64 = 15.0;

#[cfg(test)]
mod tests {
  use super::{GroundBox, monument_box, reach, yard_box};
  use crate::detail::{Detail, Lod, Modelled};
  use crate::landmark::Monument;
  use crate::prop::{PROP_VARIANTS, Prop, PropSpecies};
  use crate::yard::YardItem;

  /// How far a model may stand out of the box written down for it, in metres: a
  /// hand's breadth and a half, less than the least gap a layout leaves that matters
  /// (the half metre between a wall and paving).
  const OUT_BY: f64 = 0.15;

  /// How much larger than its model a written box may be, in metres each way: more
  /// would waste ground a yard needs.
  const SPARE: f64 = 0.6;

  /// How much further inside its written box the worn, lobed edge of a pond or of a
  /// patch of earth may lie, as a share of the box's size: such a thing is given the
  /// whole of the rectangle it is asked for.
  const LOBED: f64 = 0.12;

  /// Fails unless `written` holds `model`'s box to within the two tolerances, `spare`
  /// being the second.
  fn assert_holds(name: &str, written: GroundBox, model: &crate::model::Model, spare: f64) {
    let bounds = model.bounds().expect("a model with something in it");
    let sides = [
      (bounds.min[0] - written.0, "west"),
      (written.1 - bounds.max[0], "east"),
      (bounds.min[2] - written.2, "north"),
      (written.3 - bounds.max[2], "south"),
    ];

    for (inside, side) in sides {
      assert!(
        (-OUT_BY..=spare).contains(&inside),
        "{name}: its {side} edge is {inside:.2} m inside the box written for it"
      );
    }
  }

  #[test]
  fn every_written_box_is_its_models() {
    let near = Detail::stock(Lod::Middle);
    let lengths = [
      YardItem::Fence { length: 3.3 },
      YardItem::Paling { length: 5.1 },
      YardItem::Hurdle { length: 17.0 },
      YardItem::BoundaryWall { length: 10.9 },
      YardItem::Kennel { length: 5.2 },
      YardItem::Washing { length: 2.6 },
      YardItem::Hedge {
        width: 23.0,
        depth: 1.0,
        growth: crate::yard::HedgeGrowth::Clipped,
      },
      YardItem::Plot {
        width: 3.1,
        depth: 4.4,
      },
      YardItem::Pond {
        width: 8.0,
        depth: 5.0,
      },
      YardItem::TroddenEarth {
        width: 7.5,
        depth: 2.5,
      },
      YardItem::WallStair {
        height: 8.0,
        width: 1.1,
      },
      YardItem::WallStair {
        height: 13.0,
        width: 1.1,
      },
      YardItem::Ladder { height: 6.0 },
    ];

    for item in YardItem::SAMPLES.iter().chain(&lengths) {
      let written = yard_box(item);
      let spare = match item {
        YardItem::Pond { .. } | YardItem::TroddenEarth { .. } => {
          SPARE + LOBED * (written.1 - written.0).max(written.3 - written.2)
        }
        _ => SPARE,
      };

      assert_holds(&format!("{item:?}"), written, &item.model(near), spare);
    }

    for monument in [Monument::Pier, Monument::RowingBoat] {
      assert_holds(
        monument.name(),
        monument_box(&monument),
        &monument.model(near),
        SPARE,
      );
    }
  }

  #[test]
  fn every_written_reach_is_its_trees() {
    for species in [
      PropSpecies::BroadleafA,
      PropSpecies::BroadleafB,
      PropSpecies::ConiferA,
      PropSpecies::ConiferB,
      PropSpecies::ConiferSnowA,
      PropSpecies::PalmA,
      PropSpecies::AcaciaA,
      PropSpecies::HaystackA,
    ] {
      let most = (0..PROP_VARIANTS)
        .filter_map(|variant| {
          Prop { species, variant }
            .model(Detail::stock(Lod::Far))
            .bounds()
        })
        .map(|bounds| {
          bounds.min[0]
            .abs()
            .max(bounds.max[0].abs())
            .hypot(bounds.min[2].abs().max(bounds.max[2].abs()))
        })
        .fold(0.0, f64::max);

      // A crown is drawn a little differently at each level: a tenth is allowed.
      assert!(
        most <= reach(species) * 1.1 && most >= reach(species) * 0.75,
        "{}: its furthest bough reaches {most:.2} m, written {:.2}",
        species.model_id(),
        reach(species)
      );
    }
  }
}
