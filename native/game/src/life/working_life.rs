//! The people at their work out of doors near the avatar: farmhands hoeing a village's
//! fields, the miller before the mill, the lighthouse keeper at the tower's door and the
//! angler at the end of a pier, with the gulls on the pier's posts.

use std::collections::BTreeMap;
use std::sync::Arc;

use models::{LifeKind, LifePiece, Monument, Vec3};
use render::{Living, LivingPose};
use rules::character::{FigurePose, Stance};
use rules::chunk_fixture_sites::{MILLER_LOOK, MILLER_TURN};
use rules::farmhand_work::{farmhand_heading, farmhand_look, hoe_stroke};
use rules::harbour_fittings::{
  ANGLER_LOOK, GULL_POSTS, KEEPER_LOOK, KEEPER_TURN, gull_shift, gull_turn,
};
use rules::out_of_doors::Outdoors;
use rules::{Bystander, angler_of, farmhands_of, lightkeeper_of, miller_of};
use world::wrap::nearest_wrapped_delta;
use world::{Manifest, WorldSampler};

use super::figure_gaits::FigureGaits;
use super::life_moment::LifeMoment;
use super::look::Look;
use crate::land::{Land, Making, Subject};

/// How far from the avatar a landmark's people at work are drawn, in tiles: past it a
/// figure is a few pixels tall.
const WORK_REACH: f64 = 40.0;

/// How far from the avatar a pier's gulls are drawn, in metres.
const PIER_REACH: f64 = 200.0;

/// How far a farmhand's arms reach forward and are bent to hold the hoe, in radians: the
/// upper arms swung forward and in, the elbows bent, each pair the -x arm first. The
/// browser's farmhands hold their hoe with their arms hanging; these grip it.
const GRIP: [[f64; 3]; 2] = [[-0.75, -0.08, -0.9], [-0.55, 0.08, -1.1]];

/// How far below its post a perched gull's feet are, in metres: the browser gull is drawn
/// 0.1 m above its perch, with no legs.
const GULL_FEET: f64 = 0.1;

/// The height of a pier's deck above the water, in metres, where the angler stands:
/// `DECK_TOP` of the native pier.
const DECK_TOP: f64 = 0.65;

/// Every working figure's number starts here, so that their gaits are told apart from
/// the travellers' and the townsfolk's.
const WORKER_NUMBERS: u64 = 1 << 41;

/// What a landmark has at work out of doors, found once.
#[derive(Debug, Clone, PartialEq, Default)]
struct Workers {
  /// Its farmhands, in the rule's order.
  farmhands: Vec<Bystander>,
  /// Its miller, its lighthouse keeper and its angler.
  posts: Vec<Bystander>,
}

/// The people at their work near the avatar.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorkingLife {
  /// Each landmark's people, by its place in the manifest's list, once asked for.
  workers: BTreeMap<usize, Workers>,
}

impl WorkingLife {
  /// Nobody found at work yet.
  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  /// Adds everyone at work near the avatar to `living`, and the gulls on the piers.
  pub fn step(
    &mut self,
    world: (&Manifest, &WorldSampler<'_>),
    land: Option<&Arc<Land>>,
    moment: &LifeMoment,
    gaits: &mut FigureGaits,
    living: &mut Vec<Living>,
  ) {
    let (manifest, sampler) = world;
    let tile = manifest.tile_size_meters;
    let (width, height) = (
      f64::from(manifest.width_tiles),
      f64::from(manifest.height_tiles),
    );
    let [x, y, _] = moment.avatar;
    let farmhands_out = Outdoors::Farmhands.out(moment.lamp, moment.fall);
    let posts_out = Outdoors::Posts.out(moment.lamp, moment.fall);
    let ground = |at: &Bystander| sampler.height_at(at.x, at.y) * tile;

    for (index, landmark) in manifest.landmarks.iter().enumerate() {
      let east = nearest_wrapped_delta(landmark.x, x, width);
      let south = nearest_wrapped_delta(landmark.y, y, height);

      if east.hypot(south) > WORK_REACH {
        continue;
      }

      // A landmark not laid out yet has no answer to whether a field of it is built over,
      // so its people are found once a later frame finds it laid out: caching them now
      // would keep a farmhand standing in a house for as long as the camera stayed near.
      if land.is_some_and(|land| land.site_built(index).is_none()) {
        continue;
      }

      let workers = self.workers.entry(index).or_insert_with(|| Workers {
        farmhands: farmhands_of(manifest, sampler, landmark)
          .into_iter()
          .filter(|hand| {
            land.is_none_or(|land| {
              !land
                .built_on_by(hand.x, hand.y, 1.0, Making::OnlyBuilt)
                .unwrap_or(false)
            })
          })
          .collect(),
        posts: [
          miller_of(manifest, sampler, landmark),
          lightkeeper_of(manifest, sampler, landmark),
          angler_of(manifest, sampler, landmark),
        ]
        .into_iter()
        .flatten()
        .collect(),
      });

      if farmhands_out {
        for (number, hand) in workers.farmhands.iter().enumerate() {
          let key = world::js_number::to_uint32(hand.key);
          let order = u32::try_from(number).unwrap_or(0);
          let stroke = hoe_stroke(moment.seconds, order);
          let look =
            Look::of_figure(&farmhand_look(key), false, u64::from(key)).with(&[LifePiece::Hoe]);
          let mut pose = gaits.pose(
            WORKER_NUMBERS + u64::from(key),
            moment.dt,
            0.0,
            Stance::Ground,
            moment.wind,
          );

          for (arm, grip) in pose.arms.iter_mut().zip(GRIP) {
            *arm = grip;
          }

          living.push(person(
            look,
            [hand.x * tile, ground(hand), hand.y * tile],
            [farmhand_heading(key), stroke.lean],
            pose,
          ));
        }
      }

      if posts_out {
        for post in &workers.posts {
          let key = world::js_number::to_uint32(post.key);
          let (look, turn, at_height) = match post.trade {
            rules::Trade::Miller => (
              Look::of_figure(&MILLER_LOOK, false, u64::from(key)).with(&[LifePiece::Apron]),
              MILLER_TURN,
              ground(post),
            ),
            rules::Trade::Lightkeeper => (
              Look::of_figure(&KEEPER_LOOK, true, u64::from(key)),
              KEEPER_TURN,
              ground(post),
            ),
            _ => (
              Look::of_figure(&ANGLER_LOOK, false, u64::from(key)).with(&[LifePiece::Rod]),
              pier_turn(land, [post.x * tile, post.y * tile]).unwrap_or(0.0),
              manifest.sea_level * tile + DECK_TOP,
            ),
          };
          let pose = gaits.pose(
            WORKER_NUMBERS + u64::from(key),
            moment.dt,
            0.0,
            Stance::Ground,
            moment.wind,
          );

          living.push(person(
            look,
            [post.x * tile, at_height, post.y * tile],
            [turn, 0.0],
            pose,
          ));
        }
      }
    }

    if Outdoors::Gulls.out(moment.lamp, moment.fall) {
      gulls(land, moment, living);
    }
  }
}

/// A person in `look` with their feet at `at`, facing `turn[0]` and leaning forward by
/// `turn[1]`, posed as `pose`.
fn person(look: Look, at: [f64; 3], turn: [f64; 2], pose: FigurePose) -> Living {
  Living {
    kind: LifeKind::Person,
    variant: look.variant,
    at,
    turn: [turn[0], turn[1], 0.0],
    size: look.size(),
    pose: LivingPose::Figure(pose),
    dyes: look.dyes,
    pieces: look.pieces,
  }
}

/// Every pier within reach of the camera: where its origin is and how it is turned.
fn piers(land: Option<&Arc<Land>>, near: [f64; 2]) -> Vec<(Vec3, f64)> {
  let Some(land) = land else {
    return Vec::new();
  };
  // Only the piers the chunk builder's threads have laid out: laying a settlement out on
  // the frame's own thread fits every building of it to the ground, which took seconds.
  let Ok(found) = land.sites_near_by(near[0], near[1], PIER_REACH, Making::OnlyBuilt) else {
    return Vec::new();
  };
  let sites = found.items;

  sites
    .iter()
    .flat_map(|near| {
      near
        .site
        .standings
        .iter()
        .filter(|stood| matches!(stood.subject, Subject::Monument(Monument::Pier)))
        .map(move |stood| {
          (
            Vec3::new(stood.x + near.shift.0, stood.y, stood.z + near.shift.1),
            stood.turn,
          )
        })
    })
    .collect()
}

/// The way the pier nearest a place faces, out to sea.
fn pier_turn(land: Option<&Arc<Land>>, at: [f64; 2]) -> Option<f64> {
  piers(land, at)
    .into_iter()
    .min_by(|(a, _), (b, _)| {
      let away = |pier: &Vec3| (pier.x - at[0]).hypot(pier.z - at[1]);

      away(a).total_cmp(&away(b))
    })
    .map(|(_, turn)| turn)
}

/// The gulls on the posts of every pier near the camera.
fn gulls(land: Option<&Arc<Land>>, moment: &LifeMoment, living: &mut Vec<Living>) {
  for (origin, turn) in piers(land, [moment.camera[0], moment.camera[2]]) {
    for (number, [x, z]) in (0_u32..).zip(GULL_POSTS) {
      let shift = gull_shift(moment.seconds, number);
      let on_pier = Vec3::new(x, shift.y - GULL_FEET, z).turned_y(turn);

      living.push(Living {
        kind: LifeKind::Gull,
        variant: 0,
        at: [
          origin.x + on_pier.x,
          origin.y + on_pier.y,
          origin.z + on_pier.z,
        ],
        turn: [turn + gull_turn(number), 0.0, shift.tip],
        size: [1.0; 3],
        pose: LivingPose::Bones(Vec::new()),
        dyes: [[1.0, 1.0, 1.0, 0.0]; 7],
        pieces: 0,
      });
    }
  }
}
