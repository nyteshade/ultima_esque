//! The people who live and work in the buildings near the camera: each building's
//! posts and beds, as its model marks them, kept by the hours as the browser's residents
//! keep theirs (`rules::interiors::ResidentDays`).

use std::collections::BTreeMap;
use std::sync::Arc;

use models::{BuildingKind, LifeKind, LifePiece, MarkerKind, Vec3};
use render::{Living, LivingPose};
use rules::character::Stance;
use rules::interiors::furnishing::{Palette, Person};
use rules::interiors::{Air, HAIR, ResidentDays, SKIN, TUNICS};
use rules::people::ASLEEP_LEAN;
use world::rng::{Mulberry32, hash_ints};
use world::{Manifest, WorldSampler};

use super::figure_gaits::FigureGaits;
use super::life_moment::LifeMoment;
use super::look::Look;
use crate::land::{Land, LandSolids, Making, PlacedMarker, Subject, Walker};

/// How far from the camera the households are kept, in metres: the rooms a camera in
/// the street or at a window may see into.
const HOME_REACH: f64 = 60.0;

/// The hours a worker who has no bed in the building keeps at their post, 0–24.
const WORKING_HOURS: (f64, f64) = (7.0, 21.0);

/// The hours the innkeeper keeps behind the bar, 0–24: the browser's innkeeper stands
/// there all day and into the night, and is never sent to a bed (`inn` in
/// `renderer/interiors/rooms/inn.js` gives them no bed at all).
const KEEPS_THE_INN: (f64, f64) = (7.0, 23.0);

/// The hours someone who sleeps in the building and works elsewhere is home, 0–24: from
/// the evening to the morning.
const HOME_HOURS: (f64, f64) = (19.0, 7.5);

/// Half the floor a person takes up, in metres: the browser's person's girth.
const GIRTH: f64 = 0.25;

/// How far toward the foot of a bed from its marked middle a sleeper's soles are, and how
/// far above the mattress their back lies, in metres. The browser lays a sleeper 0.9 m
/// toward the foot (`BED_FOOT` of resident-days.js).
const SOLES_TO_FOOT: f64 = 0.9;
/// See [`SOLES_TO_FOOT`].
const BACK_ABOVE: f64 = 0.14;

/// How far from a bed's middle someone home and not yet in it stands, in metres.
const BESIDE_BED: f64 = 0.7;

/// Every resident's number starts here, so that their gaits are told apart.
const HOME_NUMBERS: u64 = 1 << 43;

/// One building's people.
struct Home {
  /// How each keeps the day.
  days: ResidentDays,
  /// The bed each sleeps in, as its marked middle and the way its foot lies.
  beds: Vec<Option<([f64; 3], f64)>>,
  /// What each wears.
  looks: Vec<Look>,
  /// The height each stands at when up and about, as their post or bed marks it, in
  /// metres: what the floor under them is looked for from.
  stands: Vec<f64>,
}

/// The households of the buildings near the camera.
#[derive(Default)]
pub struct Households {
  /// Each building's people, by its landmark and its place among the landmark's things.
  homes: BTreeMap<(usize, usize), Home>,
}

/// The post a building's people keep, which decides what they talk about.
fn trade_of(kind: BuildingKind) -> Option<&'static str> {
  match kind {
    BuildingKind::Inn => Some("innkeeper"),
    BuildingKind::Shop | BuildingKind::Smithy | BuildingKind::Storehouse => Some("trader"),
    BuildingKind::Barracks | BuildingKind::Gatehouse | BuildingKind::WallTower => Some("guard"),
    BuildingKind::GreatHall | BuildingKind::ThroneHall | BuildingKind::KeepTower => Some("lord"),
    BuildingKind::Chapel => Some("keeper"),
    _ => None,
  }
}

/// What someone of a household wears: the townsfolk's colours, drawn by their own
/// number, dressed for their post.
fn dress(trade: Option<&str>, seed: u32, number: u64) -> Look {
  let mut rng = Mulberry32::new(seed);
  let mut pick = |list: &'static [&'static str]| {
    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      clippy::cast_precision_loss,
      reason = "a place in a short list"
    )]
    let at = (rng.next_f64() * list.len() as f64) as usize;

    list.get(at).copied()
  };
  let palette = Palette {
    tunic: pick(&TUNICS),
    hose: pick(&TUNICS),
    hair: pick(&HAIR),
    skin: pick(&SKIN),
    cloak: pick(&TUNICS),
    hat: None,
    skirt: Some(number % 2 == 1),
    girth: None,
    height: None,
  };
  let look = Look::of_palette(&palette, false, number);

  match trade {
    Some("innkeeper" | "trader") => look.with(&[LifePiece::Apron]),
    Some("guard") => look
      .with(&[LifePiece::Helm, LifePiece::Spear, LifePiece::Cloak])
      // A helm covers the whole skull, so no hair shows under it.
      .without(&[LifePiece::Skirt])
      .without(&LifePiece::HAIR),
    Some("lord" | "keeper") => look.with(&[LifePiece::Skirt, LifePiece::Cloak]),
    _ => look,
  }
}

impl Households {
  /// No household met yet.
  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  /// Finds the buildings near the camera, lets go of those far behind, keeps everyone's
  /// day by the moment and adds each who is home to `living`. Gives where those who can
  /// be spoken to are, in metres, with their post.
  pub fn step(
    &mut self,
    world: (&Manifest, &WorldSampler<'_>),
    land: (&Arc<Land>, Option<&LandSolids>),
    moment: &LifeMoment,
    gaits: &mut FigureGaits,
    living: &mut Vec<Living>,
  ) -> Vec<([f64; 2], Option<&'static str>)> {
    let (manifest, _sampler) = world;
    let (land, solids) = land;
    let tile = manifest.tile_size_meters;
    let [cx, _, cz] = moment.camera;
    // Only the buildings the chunk builder's threads have laid out: laying one out on the
    // frame's own thread fits every building of its settlement to the ground, which took
    // seconds. The rest are peopled once a later frame finds them built.
    let markers = land
      .markers_near_by(cx / tile, cz / tile, HOME_REACH, Making::OnlyBuilt)
      .map(|found| found.items)
      .unwrap_or_default();
    let mut by_building: BTreeMap<(usize, usize), Vec<PlacedMarker>> = BTreeMap::new();

    for marker in markers {
      if matches!(marker.kind, MarkerKind::Bed | MarkerKind::Post) {
        by_building
          .entry((marker.landmark, marker.standing))
          .or_default()
          .push(marker);
      }
    }

    self.homes.retain(|key, _| by_building.contains_key(key));

    for (key, marked) in &by_building {
      self
        .homes
        .entry(*key)
        .or_insert_with(|| home_of(land, *key, marked));
    }

    let air = Air {
      fall: moment.fall,
      day: moment.day,
      hour: moment.hour,
    };
    let avatar = moment.avatar_meters(tile);
    let mut awake = Vec::new();

    for ((landmark, standing), home) in &mut self.homes {
      home.days.update(moment.dt, &air, (avatar[0], avatar[1]));

      for (number, resident) in home.days.residents().iter().enumerate() {
        if resident.away {
          continue;
        }

        let id = HOME_NUMBERS
          + u64::from(hash_ints(&[
            i32::try_from(*landmark).unwrap_or(0),
            i32::try_from(*standing).unwrap_or(0),
            i32::try_from(number).unwrap_or(0),
          ]));
        let look = home
          .looks
          .get(number)
          .copied()
          .unwrap_or_else(|| dress(None, 0, 0));
        let pose = gaits.pose(id, moment.dt, 0.0, Stance::Ground, 0.0);
        let bed = home.beds.get(number).copied().flatten();
        let (at, turn) = match (resident.lying, bed) {
          (true, Some((middle, facing))) => {
            let soles = Vec3::new(0.0, 0.0, SOLES_TO_FOOT).turned_y(facing);

            (
              [
                middle[0] + soles.x,
                middle[1] + BACK_ABOVE,
                middle[2] + soles.z,
              ],
              [facing, ASLEEP_LEAN, 0.0],
            )
          }
          _ => {
            // The floor under them, in metres above sea level, as the land's own solids
            // give it: a storey's boards, a step, or the ground itself. The hint is the
            // height their post or bed marks, which is what the floor is looked for from.
            let hint = home.stands.get(number).copied().unwrap_or(0.0);
            let height = solids
              .and_then(|solids| {
                solids
                  .floor_under(resident.x, resident.z, hint, &Walker::AVATAR)
                  .ok()
                  .flatten()
              })
              .unwrap_or(hint);

            awake.push(([resident.x, resident.z], resident.trade));

            (
              [resident.x, height, resident.z],
              [resident.facing, 0.0, 0.0],
            )
          }
        };

        living.push(Living {
          kind: LifeKind::Person,
          variant: look.variant,
          at,
          turn,
          size: look.size(),
          pose: LivingPose::Figure(pose),
          dyes: look.dyes,
          pieces: look.pieces,
        });
      }
    }

    awake
  }
}

/// The household of one building, from its marked posts and beds: a worker at each
/// post, who sleeps in a bed if there is one to spare, and a sleeper in each bed left,
/// home from the evening.
fn home_of(land: &Arc<Land>, key: (usize, usize), marked: &[PlacedMarker]) -> Home {
  let (landmark, standing) = key;
  // The site as the chunk builder's threads laid it out: laying it out here would fit
  // every building of the settlement to the ground on the frame's own thread.
  let kind = land.site_built(landmark).and_then(|site| {
    site
      .standings
      .get(standing)
      .and_then(|stood| match &stood.subject {
        Subject::Building { plan, .. } => Some(plan.kind),
        _ => None,
      })
  });
  let trade = kind.and_then(trade_of);
  let posts: Vec<&PlacedMarker> = marked
    .iter()
    .filter(|m| m.kind == MarkerKind::Post)
    .collect();
  let beds: Vec<&PlacedMarker> = marked
    .iter()
    .filter(|m| m.kind == MarkerKind::Bed)
    .collect();
  let mut people = Vec::new();
  let mut bed_of = Vec::new();
  let mut looks = Vec::new();
  let mut stands = Vec::new();

  for number in 0..posts.len().max(beds.len()) {
    let post = posts.get(number);
    let bed = beds.get(number);
    let seed = hash_ints(&[
      i32::try_from(landmark).unwrap_or(0),
      i32::try_from(standing).unwrap_or(0),
      i32::try_from(number).unwrap_or(0),
    ]);
    // The innkeeper keeps the bar all day and into the night, and is never sent to a bed:
    // the browser's innkeeper has none, and the inn's beds are its guests'.
    let keeps_the_inn = trade == Some("innkeeper") && post.is_some();
    let bed = if keeps_the_inn { None } else { bed };
    let (x, z, turn, hours) = match (post, bed) {
      (Some(post), Some(_)) => (post.at[0], post.at[2], post.facing, None),
      (Some(post), None) => (
        post.at[0],
        post.at[2],
        post.facing,
        Some(if keeps_the_inn {
          KEEPS_THE_INN
        } else {
          WORKING_HOURS
        }),
      ),
      (None, Some(bed)) => {
        let aside = Vec3::new(BESIDE_BED, 0.0, 0.0).turned_y(bed.facing);

        (
          bed.at[0] + aside.x,
          bed.at[2] + aside.z,
          bed.facing,
          Some(HOME_HOURS),
        )
      }
      (None, None) => continue,
    };

    people.push((
      Person {
        x,
        z,
        turn,
        palette: Palette::default(),
        seat: None,
        bed: bed.map(|bed| (bed.at[0], bed.at[2])),
        hours,
        trade: post.and(trade),
      },
      GIRTH,
    ));
    bed_of.push(bed.map(|bed| (bed.at, bed.facing)));
    stands.push(post.map_or_else(|| bed.map_or(0.0, |bed| bed.at[1]), |post| post.at[1]));
    looks.push(dress(post.and(trade), seed, u64::from(seed)));
  }

  Home {
    days: ResidentDays::of_people(&people),
    beds: bed_of,
    looks,
    stands,
  }
}
