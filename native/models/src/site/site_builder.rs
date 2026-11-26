//! Laying out a settlement a thing at a time, each only where there is room for it.

use world::rng::{Mulberry32, hash_ints};

use crate::building::{BuildingKind, BuildingPlan, BuildingStyle, DOOR_APPROACH};
use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::model::{Collider, ColliderShape};
use crate::number::{hashable, real, whole};
use crate::prop::{PROP_VARIANTS, Prop, PropSpecies};
use crate::yard::YardItem;

use super::curtain_wall::CurtainWall;
use super::site::{Site, SitePart, SiteThing};
use super::site_kind::SiteKind;

/// The clear ground kept in front of every building's door, in metres beyond the point
/// where someone stands before going in: room to walk up to it and for the door to be
/// seen.
const DOOR_GROUND: f64 = 1.5;

/// The least gap between two things in a settlement, in metres: a way between them wide
/// enough for a walker (0.84 m) with a little to spare.
const WAY_BETWEEN: f64 = 1.0;

/// How far two outlines may overlap before it counts, in metres.
const TOUCHING: f64 = 1e-3;

/// What a piece of taken ground is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ground {
  /// Under something solid: a building, a well, a tree's trunk.
  Solid,
  /// A street or a square: paved, and kept clear of buildings and trees.
  Street,
  /// Before a door: kept clear of everything solid.
  Apron,
}

/// How wide the ground kept clear before a door is, in metres: the widest gate here
/// (3 m) and a walker's width each side.
const DOOR_WIDTH_KEPT: f64 = 4.0;

/// Lays a settlement out. Each thing is given the ground its model covers; a building
/// also keeps the ground in front of its door. A thing is only kept where its ground is
/// inside the wall and clear of everything already there, so a laid-out settlement has
/// no two things in each other and no blocked door.
pub(super) struct SiteBuilder {
  /// The settlement so far.
  pub(super) site: Site,
  /// The ground each kept thing takes up, and what sort of ground it is.
  taken: Vec<(Collider, Ground)>,
  /// The world's generator, for what varies from one settlement to the next.
  rng: Mulberry32,
  /// The settlement's own seed, from which each building's is made.
  seed: u32,
  /// Thickness of the wall round the settlement, in metres: nothing stands in it.
  wall: f64,
}

impl SiteBuilder {
  /// Starts a settlement `width` by `depth` metres.
  pub(super) fn new(kind: SiteKind, width: f64, depth: f64, seed: u32) -> Self {
    Self {
      site: Site {
        kind,
        width,
        depth,
        parts: Vec::new(),
      },
      taken: Vec::new(),
      rng: Mulberry32::new(seed),
      seed,
      wall: 0.0,
    }
  }

  /// The next number from the settlement's generator, 0–1.
  pub(super) fn roll(&mut self) -> f64 {
    self.rng.next_f64()
  }

  /// A number from `-reach` to `reach`.
  pub(super) fn wander(&mut self, reach: f64) -> f64 {
    (self.roll() - 0.5) * 2.0 * reach
  }

  /// One of `choices`, each as likely as the next. `fallback` if there are none.
  pub(super) fn pick<T: Copy>(&mut self, choices: &[T], fallback: T) -> T {
    let at = whole(self.roll() * real(choices.len()));

    choices.get(at).copied().unwrap_or(fallback)
  }

  /// A seed for the next building: the settlement's own, mixed with how many things
  /// have been laid out so far.
  pub(super) fn building_seed(&self) -> u32 {
    hash_ints(&[
      hashable(self.seed),
      hashable(u32::try_from(self.site.parts.len()).unwrap_or(0)),
    ])
  }

  /// The ground a thing takes up where it stands: the box its model fits in, seen from
  /// above, turned with it and grown by half the way that must be left between two
  /// things. A tree takes up only its trunk's ground. With it, for a building, the
  /// ground in front of its door that must be kept clear.
  fn ground(thing: &SiteThing, x: f64, z: f64, turn: f64) -> Option<(Collider, Option<Collider>)> {
    let bounds = thing.model(Detail::stock(Lod::Horizon)).bounds()?;
    let (low, high) = if matches!(thing, SiteThing::Prop(_)) {
      (
        [-TRUNK_GROUND, 0.0, -TRUNK_GROUND],
        [TRUNK_GROUND, bounds.max[1], TRUNK_GROUND],
      )
    } else {
      (bounds.min, bounds.max)
    };
    let boxed = |low: [f64; 3], high: [f64; 3], margin: f64| {
      let placed = Collider::rect(
        (low[0] + high[0]) / 2.0,
        (low[2] + high[2]) / 2.0,
        (high[0] - low[0]) / 2.0,
        (high[2] - low[2]) / 2.0,
        high[1],
      )
      .placed(turn, Vec3::new(x, 0.0, z));
      let (half_x, half_z) = placed.half_extent();

      // Things stand at whole quarter turns or are round, so the box square to the axes
      // is the ground itself.
      Collider {
        shape: ColliderShape::Rect {
          half_width: half_x + margin,
          half_depth: half_z + margin,
        },
        turn: 0.0,
        ..placed
      }
    };
    let apron = matches!(thing, SiteThing::Building(_)).then(|| {
      boxed(
        [-DOOR_WIDTH_KEPT / 2.0, 0.0, high[2]],
        [
          DOOR_WIDTH_KEPT / 2.0,
          high[1],
          high[2] + DOOR_APPROACH + DOOR_GROUND,
        ],
        0.0,
      )
    });

    Some((boxed(low, high, WAY_BETWEEN / 2.0), apron))
  }

  /// True when ground is clear of everything already laid out that it must be clear
  /// of. Solid things keep off each other and off the ground before a door; all but
  /// what belongs on a street (`on_street`) keep off the streets. The ground before a
  /// door (`apron`) need only be clear of solid things: a street may run up to it.
  fn clear(&self, ground: &Collider, on_street: bool, apron: bool) -> bool {
    self.taken.iter().all(|(other, class)| {
      let matters = match class {
        Ground::Solid => true,
        Ground::Street => !on_street && !apron,
        Ground::Apron => !apron,
      };

      !matters || !ground.intrudes(other, TOUCHING)
    })
  }

  /// Stands a thing at (`x`, `z`), turned by `turn`, if there is room: inside the
  /// settlement, clear of everything solid already there and of the ground before
  /// every door, and off the streets unless it is a stall, a cart, a lamp, a well or a
  /// fountain. Paving is always laid. Returns whether the thing was kept.
  pub(super) fn stand(&mut self, thing: SiteThing, x: f64, z: f64, turn: f64) -> bool {
    let street = matches!(thing, SiteThing::Yard(YardItem::Paving { .. }));
    let on_street = matches!(
      thing,
      SiteThing::Yard(
        YardItem::Stall { .. }
          | YardItem::Cart
          | YardItem::Lamp
          | YardItem::Fountain
          | YardItem::Well
      )
    );
    let Some((ground, apron)) = Self::ground(&thing, x, z, turn) else {
      return false;
    };
    let (half_x, half_z) = ground.half_extent();
    let inside = (ground.x.abs() + half_x) < self.site.width / 2.0 - self.wall - WAY_BETWEEN / 2.0
      && (ground.z.abs() + half_z) < self.site.depth / 2.0 - self.wall - WAY_BETWEEN / 2.0;
    let fits = inside
      && self.clear(&ground, on_street, false)
      && apron
        .as_ref()
        .is_none_or(|apron| self.clear(apron, false, true));

    if !street && !fits {
      return false;
    }

    self.taken.push((
      ground,
      if street {
        Ground::Street
      } else {
        Ground::Solid
      },
    ));
    self.taken.extend(apron.map(|apron| (apron, Ground::Apron)));
    self.site.parts.push(SitePart { thing, x, z, turn });
    true
  }

  /// Stands a thing where it must go whatever is there: a gatehouse in its gateway, a
  /// tower on a corner of the wall. Its ground is kept clear like any other's.
  pub(super) fn fixed(&mut self, thing: SiteThing, x: f64, z: f64, turn: f64) {
    if let Some((ground, _)) = Self::ground(&thing, x, z, turn) {
      self.taken.push((ground, Ground::Solid));
    }

    self.site.parts.push(SitePart { thing, x, z, turn });
  }

  /// A furnished building of `kind` in `style`, for [`SiteBuilder::fixed`].
  pub(super) fn plan(&self, kind: BuildingKind, style: &BuildingStyle) -> SiteThing {
    SiteThing::Building(Box::new(BuildingPlan::of(
      kind,
      self.building_seed(),
      style,
    )))
  }

  /// Stands a furnished building of `kind` in `style`, its front turned by `turn`.
  pub(super) fn building(
    &mut self,
    kind: BuildingKind,
    style: &BuildingStyle,
    x: f64,
    z: f64,
    turn: f64,
  ) -> bool {
    let plan = BuildingPlan::of(kind, self.building_seed(), style);

    self.stand(SiteThing::Building(Box::new(plan)), x, z, turn)
  }

  /// Stands a yard thing.
  pub(super) fn yard(&mut self, item: YardItem, x: f64, z: f64, turn: f64) -> bool {
    self.stand(SiteThing::Yard(item), x, z, turn)
  }

  /// Stands a tree of `species`, one of its individuals chosen by the settlement's
  /// generator.
  pub(super) fn tree(&mut self, species: PropSpecies, x: f64, z: f64) -> bool {
    let variant = whole(self.roll() * f64::from(PROP_VARIANTS));
    let prop = Prop {
      species,
      variant: u32::try_from(variant).unwrap_or(0) % PROP_VARIANTS,
    };
    let turn = self.roll() * std::f64::consts::TAU;

    self.stand(SiteThing::Prop(prop), x, z, turn)
  }

  /// Builds the wall round the settlement.
  pub(super) fn wall(&mut self, wall: CurtainWall) {
    self.wall = wall.thickness;
    self.site.parts.push(SitePart {
      thing: SiteThing::Wall(wall),
      x: 0.0,
      z: 0.0,
      turn: 0.0,
    });
  }

  /// The laid-out settlement.
  pub(super) fn finish(self) -> Site {
    self.site
  }
}

/// Half the side of the ground a tree is taken to stand on, in metres: its trunk and
/// the roots round it.
const TRUNK_GROUND: f64 = 0.6;
