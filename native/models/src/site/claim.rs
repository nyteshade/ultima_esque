//! The ground one thing of a settlement takes up.

use crate::building::{BuildingKind, BuildingPlan, Footprint};
use crate::math::Vec3;
use crate::mesh::Bounds;
use crate::model::Collider;
use crate::yard::YardItem;

use super::apron::Apron;
use super::outline::Outline;
use super::patch::Patch;
use super::site::SiteThing;
use super::yard_ground::{monument_box, yard_box};

/// Half the side of the ground a tree is taken to stand on, in metres: its trunk and
/// the roots round it. Same value as `TRUNK_GROUND` in the game's `subject.rs`.
pub(super) const TRUNK_GROUND: f64 = 0.6;

/// What sort of thing a claim is for, which decides what it must keep clear of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Standing {
  /// A building.
  Building,
  /// Paving: a street or a square.
  Paving,
  /// Something that belongs on a street as much as in a yard: a stall, a cart, a lamp,
  /// a well, a fountain, a trough, a seat, a statue, a signpost, a shop's sign.
  StreetThing,
  /// Anything else that stands in a yard or a garden, and a tree's trunk.
  YardThing,
}

/// The ground one thing takes where it stands.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Claim {
  /// What sort of thing it is.
  pub(super) standing: Standing,
  /// The ground under it: a building's outline over its walls, a tree's trunk, and for
  /// anything else the box its model fits in, seen from above.
  pub(super) ground: Patch,
  /// The outline itself: the same rectangle, or a round tower's circle.
  pub(super) outline: Outline,
  /// True for a house built to share its side walls with its neighbours in a row.
  pub(super) adjoins: bool,
  /// For a building, the ground before each of its outside doors.
  pub(super) aprons: Vec<Apron>,
}

impl Claim {
  /// The ground a building of `plan` takes when it stands at (`x`, `z`) turned by
  /// `turn`: worked out from the plan alone.
  fn of_building(plan: &BuildingPlan, x: f64, z: f64, turn: f64) -> Self {
    let outline = match plan.footprint {
      Footprint::Rect { width, depth } => {
        Collider::rect(0.0, 0.0, width / 2.0, depth / 2.0, plan.eaves())
      }
      Footprint::Round { radius, .. } => Collider::round(0.0, 0.0, radius, plan.eaves()),
    };
    let ground = Patch::under(&outline.placed(turn, Vec3::new(x, 0.0, z)));

    Self {
      standing: Standing::Building,
      outline: match plan.footprint {
        Footprint::Rect { .. } => Outline::Rect(ground),
        Footprint::Round { radius, .. } => Outline::Round { x, z, radius },
      },
      adjoins: plan.kind == BuildingKind::RowHouse,
      ground,
      aprons: Apron::all_of(plan, &ground, x, z, turn),
    }
  }

  /// The ground `thing` takes when it stands at (`x`, `z`) turned by `turn`.
  pub(super) fn of(thing: &SiteThing, x: f64, z: f64, turn: f64) -> Option<Self> {
    // A building's ground is its plan's and everything else's is written down in
    // `yard_ground.rs`: no mesh is built to lay a settlement out, so no level of
    // detail redrawn can move or drop anything in one.
    let (west, east, north, south) = match thing {
      SiteThing::Building(plan) => return Some(Self::of_building(plan, x, z, turn)),
      SiteThing::Yard(item) => yard_box(item),
      SiteThing::Monument(monument) => monument_box(monument),
      SiteThing::Prop(_) => (-TRUNK_GROUND, TRUNK_GROUND, -TRUNK_GROUND, TRUNK_GROUND),
      SiteThing::Wall(wall) => (
        -wall.half_width,
        wall.half_width,
        -wall.half_depth,
        wall.half_depth,
      ),
    };
    let bounds = Bounds {
      min: [west, 0.0, north],
      max: [east, 0.0, south],
    };
    let boxed = Patch::under_box(&bounds, x, z, turn);

    Some(match thing {
      SiteThing::Building(plan) => Self::of_building(plan, x, z, turn),
      SiteThing::Prop(_) => Self {
        standing: Standing::YardThing,
        ground: Patch::about(x, z, TRUNK_GROUND, TRUNK_GROUND),
        outline: Outline::Rect(Patch::about(x, z, TRUNK_GROUND, TRUNK_GROUND)),
        adjoins: false,
        aprons: Vec::new(),
      },
      SiteThing::Yard(YardItem::Paving { .. }) => Self {
        standing: Standing::Paving,
        ground: boxed,
        outline: Outline::Rect(boxed),
        adjoins: false,
        aprons: Vec::new(),
      },
      SiteThing::Yard(
        YardItem::Stall { .. }
        | YardItem::Cart
        | YardItem::Lamp
        | YardItem::Fountain
        | YardItem::Well
        | YardItem::Seat { .. }
        | YardItem::Statue
        | YardItem::Trough
        | YardItem::HorseTrough
        | YardItem::MountingBlock
        | YardItem::HitchingRail
        | YardItem::HandCart
        | YardItem::Wheelbarrow
        | YardItem::Flagpole { .. }
        | YardItem::Stocks
        | YardItem::NoticeBoard
        | YardItem::LychGate
        | YardItem::HangingSign { .. }
        | YardItem::Barrels
        | YardItem::Crates
        | YardItem::Sacks
        | YardItem::StoneShot
        | YardItem::MarketCross
        | YardItem::Pump
        | YardItem::Cistern
        | YardItem::Kennel { .. }
        | YardItem::WallStair { .. }
        | YardItem::Grindstone
        | YardItem::Cresset
        | YardItem::Quintain
        | YardItem::ArcheryButt
        | YardItem::Pell,
      )
      | SiteThing::Monument(_) => Self {
        standing: Standing::StreetThing,
        ground: boxed,
        outline: Outline::Rect(boxed),
        adjoins: false,
        aprons: Vec::new(),
      },
      SiteThing::Yard(_) | SiteThing::Wall(_) => Self {
        standing: Standing::YardThing,
        ground: boxed,
        outline: Outline::Rect(boxed),
        adjoins: false,
        aprons: Vec::new(),
      },
    })
  }
}
