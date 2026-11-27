//! The ground each thing of a settlement stands on, for the tests of layouts: worked
//! out from the layout alone, so a sweep of hundreds of settlements builds no house.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use models::{
  BuildingKind, BuildingPlan, Collider, Detail, Footprint, Lod, Modelled, Site, SitePart,
  SiteThing, Vec3, YardItem,
};

use crate::building_plans::CLIMATES;

/// The seeds every layout is swept over: the seven of the building tests, and nine
/// more with low, middling and high bits set, since a settlement's seed comes from its
/// place on the map.
pub(crate) const SITE_SEEDS: [u32; 16] = [
  1,
  2,
  3,
  733,
  1234,
  99_991,
  2_147_483_647,
  7,
  42,
  1337,
  20_261_124,
  0x9e37_79b9,
  0xdead_beef,
  u32::MAX,
  65_536,
  3_000_000_019,
];

/// Half the side of the ground a tree's trunk takes, in metres. Same value as
/// `TRUNK_GROUND` in `src/site/claim.rs`.
const TRUNK_GROUND: f64 = 0.6;

/// The outline of a thing on the ground: a rectangle square to the settlement's axes
/// (west, east, north, south) or a circle (x, z, radius).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Ground {
  /// A rectangle.
  Rect(f64, f64, f64, f64),
  /// A circle.
  Round(f64, f64, f64),
}

impl Ground {
  /// How far apart two outlines stand, in metres; negative where they overlap.
  pub(crate) fn apart(&self, other: &Self) -> f64 {
    let off = |across: f64, along: f64| {
      if across > 0.0 && along > 0.0 {
        across.hypot(along)
      } else {
        across.max(along)
      }
    };

    match (*self, *other) {
      (Self::Rect(west, east, north, south), Self::Rect(w, e, n, s)) => {
        off((west - e).max(w - east), (north - s).max(n - south))
      }
      (Self::Rect(west, east, north, south), Self::Round(x, z, radius))
      | (Self::Round(x, z, radius), Self::Rect(west, east, north, south)) => {
        off((west - x).max(x - east), (north - z).max(z - south)) - radius
      }
      (Self::Round(x, z, radius), Self::Round(other_x, other_z, other_radius)) => {
        (x - other_x).hypot(z - other_z) - radius - other_radius
      }
    }
  }

  /// True when the point (`x`, `z`) is more than `slack` metres inside the outline.
  pub(crate) fn holds(&self, x: f64, z: f64, slack: f64) -> bool {
    self.apart(&Self::Round(x, z, 0.0)) < -slack
  }
}

/// One thing of a settlement and the ground it stands on.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Stood<'site> {
  /// What it is, for a failure's message.
  pub(crate) name: String,
  /// Its plan, if it is a building.
  pub(crate) plan: Option<&'site BuildingPlan>,
  /// Where it stands.
  pub(crate) part: &'site SitePart,
  /// Its outline: a building's over its walls, a tree's trunk, and for anything else
  /// the box its model fits in.
  pub(crate) ground: Ground,
}

impl Stood<'_> {
  /// True for a tower or a gatehouse, which is built into the wall and into its
  /// neighbours of the same work.
  pub(crate) fn is_wall_work(&self) -> bool {
    self
      .plan
      .is_some_and(|plan| matches!(plan.kind, BuildingKind::Gatehouse | BuildingKind::WallTower))
  }

  /// True for a house built to share its side walls with its neighbours.
  pub(crate) fn is_row_house(&self) -> bool {
    self
      .plan
      .is_some_and(|plan| plan.kind == BuildingKind::RowHouse)
  }
}

/// The box a model fits in seen from above, turned and placed.
fn boxed(model: &models::Model, part: &SitePart) -> Option<Ground> {
  let bounds = model.bounds()?;
  let placed = Collider::rect(
    f64::midpoint(bounds.min[0], bounds.max[0]),
    f64::midpoint(bounds.min[2], bounds.max[2]),
    (bounds.max[0] - bounds.min[0]) / 2.0,
    (bounds.max[2] - bounds.min[2]) / 2.0,
    0.0,
  )
  .placed(part.turn, Vec3::new(part.x, 0.0, part.z));
  let (half_x, half_z) = placed.half_extent();

  Some(Ground::Rect(
    placed.x - half_x,
    placed.x + half_x,
    placed.z - half_z,
    placed.z + half_z,
  ))
}

/// Keeps the box each kind of yard thing fits in, so each is built once in a sweep.
#[derive(Debug, Default)]
pub(crate) struct Boxes {
  /// The model of each thing asked for so far, by its description.
  known: BTreeMap<String, models::Model>,
}

impl Boxes {
  /// Everything solid that stands in `site`, with its ground: buildings, yard things
  /// but paving, monuments and trees.
  pub(crate) fn stood<'site>(&mut self, site: &'site Site) -> Vec<Stood<'site>> {
    // The level across a street: every part of a thing is still in it.
    let horizon = Detail::stock(Lod::Middle);

    site
      .parts
      .iter()
      .filter_map(|part| {
        let (name, plan, ground) = match &part.thing {
          SiteThing::Building(plan) => {
            let (half_x, half_z) = plan.footprint.half_extent();
            let ground = match plan.footprint {
              Footprint::Round { radius, .. } => Ground::Round(part.x, part.z, radius),
              Footprint::Rect { .. } => {
                let placed = Collider::rect(0.0, 0.0, half_x, half_z, 0.0)
                  .placed(part.turn, Vec3::new(part.x, 0.0, part.z));
                let (half_x, half_z) = placed.half_extent();

                Ground::Rect(
                  part.x - half_x,
                  part.x + half_x,
                  part.z - half_z,
                  part.z + half_z,
                )
              }
            };

            (plan.kind.name().to_owned(), Some(plan.as_ref()), ground)
          }
          // Paving and worn earth are the ground itself: things stand on them.
          SiteThing::Yard(YardItem::Paving { .. } | YardItem::TroddenEarth { .. })
          | SiteThing::Wall(_) => return None,
          SiteThing::Yard(item) => {
            let key = format!("{item:?}");
            let model = self.known.entry(key).or_insert_with(|| item.model(horizon));

            (item.name().to_owned(), None, boxed(model, part)?)
          }
          SiteThing::Monument(monument) => {
            let key = format!("{monument:?}");
            let model = self
              .known
              .entry(key)
              .or_insert_with(|| monument.model(horizon));

            (monument.name().to_owned(), None, boxed(model, part)?)
          }
          SiteThing::Prop(prop) => (
            prop.species.model_id().to_owned(),
            None,
            Ground::Rect(
              part.x - TRUNK_GROUND,
              part.x + TRUNK_GROUND,
              part.z - TRUNK_GROUND,
              part.z + TRUNK_GROUND,
            ),
          ),
        };

        Some(Stood {
          name: format!("{name} at {:.1},{:.1}", part.x, part.z),
          plan,
          part,
          ground,
        })
      })
      .collect()
  }
}

/// Every settlement the sweeps go over: each kind for each of [`SITE_SEEDS`], a town
/// and a village in every climate. They are laid out once, by whichever test asks
/// first, and shared: laying out two hundred settlements is most of a sweep's cost.
pub(crate) fn every_site() -> &'static [(String, Site)] {
  static SITES: OnceLock<Vec<(String, Site)>> = OnceLock::new();

  SITES.get_or_init(|| {
    let mut sites = Vec::new();

    for seed in SITE_SEEDS {
      for climate in CLIMATES {
        sites.push((
          format!("village seed {seed} in {}", climate.id()),
          Site::village(seed, climate),
        ));
        sites.push((
          format!("town seed {seed} in {}", climate.id()),
          Site::town(seed, climate),
        ));
      }

      sites.push((format!("keep seed {seed}"), Site::keep(seed)));
      sites.push((format!("citadel seed {seed}"), Site::citadel(seed)));
      sites.push((format!("harbour seed {seed}"), Site::harbour(seed)));
    }

    sites
  })
}

/// How many settlements [`every_site`] gives.
pub(crate) const SITES_SWEPT: usize = SITE_SEEDS.len() * (CLIMATES.len() * 2 + 3);
