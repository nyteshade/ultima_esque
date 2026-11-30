//! The townsfolk who walk a settlement's streets and the hens and sheep of a village's
//! green, each settlement peopled the first time the camera comes near it.

use std::collections::BTreeMap;
use std::sync::Arc;

use models::{LifeKind, LifePiece, SiteKind, Species, Vec3, lying_drop};
use render::{Lamp, Living, LivingPose};
use rules::character::Stance;
use rules::color::srgb_to_linear;
use rules::interiors::{FEATHERS, GROUND_PER_PERSON, TownsfolkWalks, YardFlock};
use rules::lantern::{CARRIED_AT, CARRIED_DECAY, CARRIED_POWER, CARRIED_REACH};
use rules::models::lamp_glow::FLAME;
use rules::wildlife::grazer_kind;
use world::{Manifest, WorldSampler};

use super::figure_gaits::FigureGaits;
use super::life_moment::LifeMoment;
use super::look::{Look, hex_color};
use super::wild_life::beast_bones;
use crate::land::{Land, LandSolids, Making, NearSite, SiteGrounds, Walker};

/// How far from the camera a settlement is peopled, in metres beyond its own reach: past
/// it a figure is a few pixels tall.
const TOWN_REACH: f64 = 250.0;

/// How strongly a lit lantern carried at night glows, in the accent's measure.
const LANTERN_GLOW: f64 = 4.0;

/// How wide and tall the flame in a carried lantern is, in meters: an oil lamp's wick
/// flame, as `lights::listed_lights` gives a street lamp's glass. Its light comes from a
/// ball half its widest measure across.
const LANTERN_FLAME: [f64; 2] = [0.02, 0.05];

/// One in this many townsfolk wears a cloak about the streets, by their place in the
/// rule's list, besides everyone hooded.
const CLOAKED_ONE_IN: usize = 2;

/// Every townsperson's number starts here, so that their gaits are told apart; each
/// settlement's are a thousand apart.
const TOWN_NUMBERS: u64 = 1 << 42;
/// See [`TOWN_NUMBERS`].
const PER_TOWN: u64 = 1000;

/// One settlement's people and animals, and where its grounds lie on the map.
struct Settlement {
  /// Its grounds.
  grounds: SiteGrounds,
  /// Its middle on the map, at the copy nearest where it was first peopled.
  origin: (f64, f64),
  /// Its townsfolk.
  folk: TownsfolkWalks,
  /// A village's hens and sheep; `None` elsewhere.
  flock: Option<YardFlock>,
}

/// The townsfolk and yard animals of every settlement near the camera.
#[derive(Default)]
pub struct TownLife {
  /// Each settlement, by its landmark's place in the manifest's list.
  settlements: BTreeMap<usize, Settlement>,
}

/// A place in a settlement's own frame, on the map.
fn on_map(grounds: &SiteGrounds, origin: (f64, f64), x: f64, z: f64) -> (f64, f64) {
  let turned = Vec3::new(x, 0.0, z).turned_y(grounds.turn);

  (origin.0 + turned.x, origin.1 + turned.z)
}

/// A place on the map in a settlement's own frame.
fn in_grounds(grounds: &SiteGrounds, origin: (f64, f64), x: f64, z: f64) -> (f64, f64) {
  let turned = Vec3::new(x - origin.0, 0.0, z - origin.1).turned_y(-grounds.turn);

  (turned.x, turned.z)
}

/// Whether nobody can stand at a place in a settlement's own frame: outside its grounds,
/// or where the land is solid to someone walking.
fn blocked(
  grounds: &SiteGrounds,
  origin: (f64, f64),
  solids: Option<&LandSolids>,
  ground: &impl Fn(f64, f64) -> f64,
) -> impl Fn(f64, f64) -> bool {
  move |x, z| {
    if x.abs() > grounds.half_width || z.abs() > grounds.half_depth {
      return true;
    }

    let (east, south) = on_map(grounds, origin, x, z);

    solids.is_some_and(|solids| {
      solids
        .first_hit(east, south, ground(east, south), &Walker::AVATAR)
        .ok()
        .flatten()
        .is_some()
    })
  }
}

impl TownLife {
  /// No settlement peopled yet.
  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  /// Peoples the settlements near the camera that are not yet, lets go of those far
  /// behind, moves everyone on by the moment's frame and adds each who shows to
  /// `living`, and each townsperson out in the streets to `talkers`, where they are in
  /// metres.
  pub fn step(
    &mut self,
    world: (&Manifest, &WorldSampler<'_>),
    land: (&Arc<Land>, Option<&LandSolids>),
    moment: &LifeMoment,
    gaits: &mut FigureGaits,
    random: &mut impl FnMut() -> f64,
    seen: (&mut Vec<Living>, &mut Vec<[f64; 2]>, &mut Vec<Lamp>),
  ) {
    let (living, talkers, lamps) = seen;
    let (manifest, sampler) = world;
    let (land, solids) = land;
    let tile = manifest.tile_size_meters;
    let ground = |x: f64, z: f64| sampler.height_at(x / tile, z / tile) * tile;
    let [cx, _, cz] = moment.camera;
    // Only the settlements the chunk builder's threads have laid out: laying one out on
    // the frame's own thread fits every building of it to the ground, which took seconds.
    // The rest are peopled once a later frame finds them built.
    let near: Vec<NearSite> = land
      .sites_near_by(cx, cz, TOWN_REACH, Making::OnlyBuilt)
      .map(|found| found.items)
      .unwrap_or_default();

    self
      .settlements
      .retain(|index, _| near.iter().any(|site| site.site.index == *index));

    for site in &near {
      let Some(grounds) = site
        .site
        .grounds
        .filter(|grounds| grounds.kind != SiteKind::Harbour)
      else {
        continue;
      };
      let origin = (
        site.site.origin.0 + site.shift.0,
        site.site.origin.1 + site.shift.1,
      );

      self.settlements.entry(site.site.index).or_insert_with(|| {
        let haunts = haunts_of(land, site, &grounds, origin);
        let area = grounds.half_width * grounds.half_depth * 4.0;
        // A settlement holds a few dozen people at most: the count fits.
        #[expect(
          clippy::cast_possible_truncation,
          clippy::cast_sign_loss,
          reason = "rounded and small"
        )]
        let count = (area / GROUND_PER_PERSON).round().max(1.0) as u32;
        let stop = blocked(&grounds, origin, solids, &ground);

        Settlement {
          grounds,
          origin,
          folk: TownsfolkWalks::new(count, grounds.half_width, grounds.half_depth, haunts, &stop),
          flock: (grounds.kind == SiteKind::Village)
            .then(|| YardFlock::new(grounds.half_width, grounds.half_depth)),
        }
      });
    }

    let avatar = moment.avatar_meters(tile);

    for (index, settlement) in &mut self.settlements {
      let (grounds, origin) = (settlement.grounds, settlement.origin);
      let stop = blocked(&grounds, origin, solids, &ground);
      let visitor = in_grounds(&grounds, origin, avatar[0], avatar[1]);
      let numbers = TOWN_NUMBERS + u64::try_from(*index).unwrap_or(0) * PER_TOWN;

      settlement
        .folk
        .update(moment.dt, moment.day, visitor, &stop);

      for (number, person) in settlement.folk.people().iter().enumerate() {
        if !person.out {
          continue;
        }

        let (east, south) = on_map(&grounds, origin, person.at.0, person.at.1);
        let id = numbers + u64::try_from(number).unwrap_or(0);
        let mut look = Look::of_palette(&person.look, number % CLOAKED_ONE_IN == 0, id);

        if person.lantern {
          look = look.with(&[LifePiece::Lantern]);
        }

        if person.lit {
          look = look.accent(FLAME, LANTERN_GLOW);
        }

        let floor = solids
          .and_then(|solids| {
            solids
              .floor_under(east, south, ground(east, south), &Walker::AVATAR)
              .ok()
              .flatten()
          })
          .unwrap_or(0.0);
        let pose = gaits.pose(id, moment.dt, person.speed, Stance::Ground, moment.wind);

        talkers.push([east, south]);

        // A lantern lit in the street throws its light on the paving round the one who
        // carries it, at the lantern's own place in their hand.
        if person.lit {
          let (sin, cos) = (person.turn + grounds.turn).sin_cos();
          let [right, up, forward] = CARRIED_AT;

          lamps.push(Lamp {
            at: [
              east + right * cos + forward * sin,
              ground(east, south) + floor + up,
              south + forward * cos - right * sin,
            ],
            color: srgb_to_linear(FLAME),
            power: CARRIED_POWER,
            reach: CARRIED_REACH,
            decay: CARRIED_DECAY,
            radius: LANTERN_FLAME[0].max(LANTERN_FLAME[1]) / 2.0,
            flame: [0.0; 2],
            room: None,
            facing: None,
            window: false,
          });
        }

        living.push(Living {
          kind: LifeKind::Person,
          variant: look.variant,
          at: [east, ground(east, south) + floor, south],
          turn: [person.turn + grounds.turn, 0.0, 0.0],
          size: look.size(),
          pose: LivingPose::Figure(pose),
          dyes: look.dyes,
          pieces: look.pieces,
        });
      }

      if let Some(flock) = &mut settlement.flock {
        flock.update(moment.dt, moment.day, &stop, random);
        yard_animals(flock, (&grounds, origin), &ground, living);
      }
    }
  }
}

/// Where a settlement's townsfolk have reason to go, in its own frame: its doors and the
/// posts of its stalls.
fn haunts_of(
  land: &Arc<Land>,
  site: &NearSite,
  grounds: &SiteGrounds,
  origin: (f64, f64),
) -> Vec<(f64, f64)> {
  let tile = land.world().manifest.tile_size_meters;
  let reach = grounds.half_width.hypot(grounds.half_depth);

  land
    .markers_near_by(origin.0 / tile, origin.1 / tile, reach, Making::OnlyBuilt)
    .map(|found| found.items)
    .unwrap_or_default()
    .iter()
    .filter(|marker| {
      marker.landmark == site.site.index
        && matches!(
          marker.kind,
          models::MarkerKind::Entrance | models::MarkerKind::Post
        )
    })
    .map(|marker| in_grounds(grounds, origin, marker.at[0], marker.at[2]))
    .collect()
}

/// A village's hens and sheep as they show.
fn yard_animals(
  flock: &YardFlock,
  place: (&SiteGrounds, (f64, f64)),
  ground: &impl Fn(f64, f64) -> f64,
  living: &mut Vec<Living>,
) {
  let (grounds, origin) = place;

  for (number, animal) in flock.animals().iter().enumerate() {
    if !animal.shown {
      continue;
    }

    let (east, south) = on_map(grounds, origin, animal.x, animal.z);
    let heading = animal.turn + grounds.turn;

    living.push(if animal.hen {
      let feathers = hex_color(FEATHERS[number % FEATHERS.len()]).unwrap_or([0xe6, 0xdf, 0xcf]);
      let [red, green, blue] = rules::color::srgb_to_linear(feathers);

      Living {
        kind: LifeKind::Hen,
        variant: 0,
        at: [east, ground(east, south), south],
        turn: [heading, animal.nod, 0.0],
        size: [1.0; 3],
        pose: LivingPose::Bones(Vec::new()),
        dyes: [[red, green, blue, 0.0]; 7],
        pieces: 0,
      }
    } else {
      let legs = animal.legs.unwrap_or([0.0; 4]);
      let (coat, belly) = grazer_kind(SHEEP_GROUND)
        .map_or(([0xd9, 0xd4, 0xc6], [0xef, 0xea, 0xdf]), |(_, kind)| {
          (kind.coat, kind.belly)
        });
      let wool = rules::color::srgb_to_linear(coat);
      let face = rules::color::srgb_to_linear(belly);

      Living {
        kind: LifeKind::Beast(Species::Sheep),
        variant: 0,
        at: [
          east,
          ground(east, south) - lying_drop(Species::Sheep) * animal.down,
          south,
        ],
        turn: [heading, 0.0, 0.0],
        size: [1.0; 3],
        pose: LivingPose::Bones(beast_bones(legs, animal.neck, animal.down)),
        dyes: [
          [wool[0], wool[1], wool[2], 0.0],
          [face[0], face[1], face[2], 0.0],
          [1.0; 4],
          [1.0; 4],
          [1.0; 4],
          [1.0; 4],
          [1.0; 4],
        ],
        pieces: 0,
      }
    });
  }
}

/// The ground whose grazers a village's yard sheep are, in `GRAZERS`: the browser's yard
/// sheep are the heath's (`yard-animals.js`).
const SHEEP_GROUND: &str = "scrub";
