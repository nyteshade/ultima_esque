//! Laying out a settlement a thing at a time, each only where there is room for it.

use world::rng::{Mulberry32, hash_ints};

use crate::building::{BuildingKind, BuildingPlan, BuildingStyle};
use crate::number::{hashable, real, whole};
use crate::prop::{PROP_VARIANTS, Prop, PropSpecies};
use crate::yard::YardItem;

use super::apron::Apron;
use super::boundary::Fencing;
use super::claim::{Claim, Standing};
use super::curtain_wall::CurtainWall;
use super::outline::Outline;
use super::patch::Patch;
use super::site::{Site, SitePart, SiteThing};
use super::site_kind::SiteKind;
use super::yard_ground;

/// The least gap between two buildings in a settlement, in metres: a way between them
/// wide enough for a walker (0.84 m) with a little to spare. Same value as
/// `WAY_BETWEEN` in the game's `site_fitter.rs`.
pub(super) const WAY_BETWEEN: f64 = 1.0;

/// How far a building's walls keep off a street's paving, in metres: half
/// [`WAY_BETWEEN`], the same rule as the game's `site_fitter.rs`, which refuses a
/// building whose outline grown by that much reaches a paved way.
pub(super) const OFF_STREET: f64 = WAY_BETWEEN / 2.0;

/// How far two outlines may overlap before it counts, in metres.
const TOUCHING: f64 = 1e-3;

/// Lays a settlement out. Each thing is given the ground it covers (a building's from
/// its plan alone, so no level of detail of any building's mesh can move or drop one); a building also
/// keeps the ground before each of its doors. A thing is only kept where its ground is
/// inside the settlement and clear of everything it must be clear of, so a laid-out
/// settlement has no two things in each other and no blocked door.
///
/// The rules, each the same as or stricter than the game's when it fits a layout to
/// real ground:
/// - two buildings' walls stand at least [`WAY_BETWEEN`] apart, which also keeps their
///   roofs apart (the widest eaves here, thatch, overhang 0.45 m), but for the houses
///   of a row, which share their side walls exactly; a building's walls stand
///   [`WAY_BETWEEN`] off a wall round the place;
/// - a building's walls keep [`OFF_STREET`] off paving and off ground kept clear;
/// - nothing but paving lies on the ground before a door;
/// - a yard thing stands clear of every building's walls, of every other yard thing
///   and of the wall, and off the streets unless it belongs on one.
pub(super) struct SiteBuilder {
  /// The settlement so far.
  pub(super) site: Site,
  /// The outline over its walls of every building standing, and whether it is a house
  /// built to share its side walls with its neighbours.
  pub(super) footings: Vec<(Outline, bool)>,
  /// The ground under everything else that is solid.
  solids: Vec<Patch>,
  /// The streets and squares, and ground kept clear as a way.
  streets: Vec<Patch>,
  /// The ground before every door.
  aprons: Vec<Apron>,
  /// The ground under the walls round the place.
  pub(super) walls: Vec<Patch>,
  /// Worn ground: paved as a street is, but stood on by what a yard holds.
  pub(super) worn: Vec<Patch>,
  /// The world's generator, for what varies from one settlement to the next.
  rng: Mulberry32,
  /// The settlement's own seed, from which each building's is made.
  seed: u32,
  /// How many buildings have been drawn up so far, stood or not.
  drawn: u32,
  /// What the settlement fences its plots with.
  pub(super) fencing: Fencing,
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
      footings: Vec::new(),
      solids: Vec::new(),
      streets: Vec::new(),
      aprons: Vec::new(),
      walls: Vec::new(),
      worn: Vec::new(),
      rng: Mulberry32::new(seed),
      seed,
      drawn: 0,
      fencing: Fencing::Rails,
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

  /// True with a chance of `share`, 0–1.
  pub(super) fn chance(&mut self, share: f64) -> bool {
    self.roll() < share
  }

  /// One of `choices`, each as likely as the next. `fallback` if there are none.
  pub(super) fn pick<T: Copy>(&mut self, choices: &[T], fallback: T) -> T {
    let at = whole(self.roll() * real(choices.len()));

    choices.get(at).copied().unwrap_or(fallback)
  }

  /// A seed for the next building: the settlement's own, mixed with how many
  /// buildings have been drawn up so far.
  pub(super) fn building_seed(&mut self) -> u32 {
    self.drawn = self.drawn.wrapping_add(1);

    hash_ints(&[hashable(self.seed), hashable(self.drawn)])
  }

  /// The whole of the settlement's ground.
  fn bounds(&self) -> Patch {
    Patch::about(0.0, 0.0, self.site.width / 2.0, self.site.depth / 2.0)
  }

  /// True when a building's walls stand on any of `patch`.
  fn stands_on(&self, patch: &Patch) -> bool {
    self
      .footings
      .iter()
      .any(|(other, _)| Outline::Rect(*patch).apart(other) < -TOUCHING)
  }

  /// True when any of `patch` is ground kept clear before a door.
  fn before_a_door(&self, patch: &Patch) -> bool {
    self
      .aprons
      .iter()
      .any(|apron| apron.overlaps(patch, TOUCHING))
  }

  /// True when a claim may stand: see the rules on [`SiteBuilder`].
  fn fits(&self, claim: &Claim) -> bool {
    let ground = &claim.ground;
    let hits = |patches: &[Patch], patch: &Patch| {
      patches.iter().any(|other| patch.overlaps(other, TOUCHING))
    };

    if claim.standing == Standing::Paving {
      return true;
    }

    if !ground.within(&self.bounds()) {
      return false;
    }

    match claim.standing {
      Standing::Paving => true,
      Standing::Building => {
        let apart = ground.grown(WAY_BETWEEN);
        // Two houses of a row may share a wall exactly; anything nearer than a way
        // between and not touching is a slit nobody can clean or pass.
        let stands_off = self.footings.iter().all(|(other, adjoins)| {
          let gap = claim.outline.apart(other);

          (claim.adjoins && *adjoins && gap.abs() <= TOUCHING) || gap >= WAY_BETWEEN - TOUCHING
        });
        stands_off
          && !hits(&self.walls, &apart)
          && !hits(&self.streets, &ground.grown(OFF_STREET))
          && !hits(&self.worn, &ground.grown(OFF_STREET))
          && !hits(&self.solids, ground)
          && !self.before_a_door(ground)
          && claim.aprons.iter().all(|apron| {
            let taken =
              |patches: &[Patch]| patches.iter().any(|other| apron.overlaps(other, TOUCHING));

            !taken(&self.solids)
              && !taken(&self.walls)
              && !self.footings.iter().any(|(other, _)| match other {
                Outline::Rect(patch) => apron.overlaps(patch, TOUCHING),
                Outline::Round { x, z, radius } => {
                  apron.overlaps(&Patch::about(*x, *z, *radius, *radius), TOUCHING)
                }
              })
          })
      }
      Standing::StreetThing | Standing::YardThing => {
        !self.stands_on(ground)
          && !hits(&self.walls, ground)
          && !hits(&self.solids, ground)
          && !self.before_a_door(ground)
          && (claim.standing == Standing::StreetThing || !hits(&self.streets, ground))
      }
    }
  }

  /// Records a claim's ground as taken and its thing as part of the settlement.
  fn keep(&mut self, claim: Claim, thing: SiteThing, x: f64, z: f64, turn: f64) {
    match claim.standing {
      Standing::Building => {
        self.footings.push((claim.outline, claim.adjoins));
        self.aprons.extend(claim.aprons);
      }
      Standing::Paving => self.streets.push(claim.ground),
      Standing::StreetThing | Standing::YardThing => self.solids.push(claim.ground),
    }

    self.site.parts.push(SitePart { thing, x, z, turn });
  }

  /// Stands a thing at (`x`, `z`), turned by `turn`, if there is room for it by the
  /// rules on [`SiteBuilder`]. Paving is always laid. Returns whether the thing was
  /// kept.
  pub(super) fn stand(&mut self, thing: SiteThing, x: f64, z: f64, turn: f64) -> bool {
    let Some(claim) = Claim::of(&thing, x, z, turn) else {
      return false;
    };

    if !self.fits(&claim) {
      return false;
    }

    self.keep(claim, thing, x, z, turn);
    true
  }

  /// Stands a thing where it must go whatever is there: a gatehouse in its gateway, a
  /// tower on the line of the wall. Its ground is kept clear like any other's.
  pub(super) fn fixed(&mut self, thing: SiteThing, x: f64, z: f64, turn: f64) {
    if let Some(claim) = Claim::of(&thing, x, z, turn) {
      self.keep(claim, thing, x, z, turn);
    }
  }

  /// Keeps a rectangle of ground clear as a way, as a street is kept, without paving
  /// it: the lane inside a wall, a cart's way into a yard.
  pub(super) fn keep_clear(&mut self, way: Patch) {
    self.streets.push(way);
  }

  /// Paves a rectangle of ground.
  pub(super) fn pave(&mut self, ground: &Patch, color: [u8; 3]) {
    let (x, z) = ground.middle();

    self.stand(
      SiteThing::Yard(YardItem::Paving {
        width: ground.width(),
        depth: ground.depth(),
        color,
      }),
      x,
      z,
      0.0,
    );
  }

  /// A furnished building of `kind` in `style`, not yet stood anywhere.
  pub(super) fn plan(&mut self, kind: BuildingKind, style: &BuildingStyle) -> SiteThing {
    let seed = self.building_seed();

    SiteThing::Building(Box::new(BuildingPlan::of(kind, seed, style)))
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
    let plan = self.plan(kind, style);

    self.stand(plan, x, z, turn)
  }

  /// Stands a yard thing.
  pub(super) fn yard(&mut self, item: YardItem, x: f64, z: f64, turn: f64) -> bool {
    self.stand(SiteThing::Yard(item), x, z, turn)
  }

  /// Stands a tree of `species`, one of its individuals chosen by the settlement's
  /// generator, if its trunk has room and no bough of it would hang out over the
  /// settlement's edge: the world makes room for a settlement's own extent and no
  /// more.
  pub(super) fn tree(&mut self, species: PropSpecies, x: f64, z: f64) -> bool {
    let variant = whole(self.roll() * f64::from(PROP_VARIANTS));
    let prop = Prop {
      species,
      variant: u32::try_from(variant).unwrap_or(0) % PROP_VARIANTS,
    };
    let turn = self.roll() * std::f64::consts::TAU;
    // However it is turned, the tree is inside the circle its furthest bough sweeps.
    let reach = yard_ground::reach(species);

    if !Patch::about(x, z, reach, reach).within(&self.bounds()) {
      return false;
    }

    self.stand(SiteThing::Prop(prop), x, z, turn)
  }

  /// Builds a wall round the settlement's middle. Nothing stands in it afterwards.
  pub(super) fn wall(&mut self, wall: CurtainWall) {
    self.walls.extend(wall.colliders().iter().map(Patch::under));
    self.site.parts.push(SitePart {
      thing: SiteThing::Wall(wall),
      x: 0.0,
      z: 0.0,
      turn: 0.0,
    });
  }

  /// The laid-out settlement, its buildings first. The game stands a layout's things
  /// on real ground in the layout's order and holds each building clear of everything
  /// already standing, so every building goes before the yard things round it.
  pub(super) fn finish(mut self) -> Site {
    self
      .site
      .parts
      .sort_by_key(|part| !matches!(part.thing, SiteThing::Building(_)));
    self.site
  }
}
