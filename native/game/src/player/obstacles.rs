//! What stands in the avatar's way: the ground's own rules and the solid things on it.

use std::sync::Arc;

use rules::avatar::{AvatarInput, AvatarState, AvatarWorld, step};
use rules::{Collision, SIDESTEPS};
use world::js_number::{hypot, min};
use world::{World, WorldSampler};

use super::door_swings::DoorSwings;
use super::ground_collision::ground_collision;
use super::near_buildings::{NearBuilding, NearBuildings};
use crate::game_error::GameError;
use crate::land::{Land, LandSolids, MoverKey, SolidHit, Walker};

/// How far clear of an outline a walker sliding along it is set, in meters: a micron.
/// A place in meters is good to about a millionth of that (a double holds sixteen
/// digits and the map is five kilometers), so a place this far out is never rounded
/// back inside; and nothing a micron wide can be seen.
const SKIN_METERS: f64 = 1e-6;

/// How quickly the avatar's height follows a floor or a step it stands on, per second.
/// Same value as `GROUND_SETTLE_RATE` in `rules/src/avatar/step.rs`, which is how
/// quickly it follows the ground: a step up onto a floor is the same step as one up a
/// bank.
const FLOOR_SETTLE_RATE: f64 = 14.0;

/// A slide that keeps less than this share of the stride has met the thing dead on:
/// within six degrees of straight at its middle (the sine of 5.7 degrees). Against a
/// round thing the avatar then steps to its right along the outline, as someone who
/// walks into a tree does, instead of standing against the bark for ever.
const DEAD_ON_SHARE: f64 = 0.1;

/// What stops the avatar: where the ground cannot be stood on, by `rules::Collision`
/// with its stand-ins for things left out, and the things themselves, by the outlines of
/// the models they are drawn from.
///
/// `rules::avatar::step` moves the avatar past its own `Collision` and has no way to be
/// told of an outline, so [`Obstacles::step`] lets it take the frame's stride over the
/// ground alone and then holds the answer to the solids, with the same turns aside
/// `rules::Collision::step` tries. What `rules` would need for the two to be one stride:
/// `Collision::step` taking a `&dyn Fn(f64, f64) -> bool` that is asked beside its own
/// `closed`, handed down through `AvatarWorld`; and `Collision::footing_at` taking the
/// height of what is built at a place beside the ground's, so that the avatar's height,
/// its swimming and its slope are worked out from the floor it stands on.
#[derive(Debug, Clone)]
pub struct Obstacles {
  /// The ground's part of the collision rules.
  ground: Collision,
  /// The outlines of what stands on the land, or `None` on bare ground.
  solids: Option<Arc<LandSolids>>,
  /// The buildings and doors near the avatar.
  near: NearBuildings,
  /// How far each of those doors has swung.
  swings: DoorSwings,
  /// Side of one tile, in meters.
  tile: f64,
}

impl Obstacles {
  /// What stands in the way in `world`, whose sampler is `sampler`: its ground and
  /// `solids`, the outlines of what is drawn on it (`None` when nothing is).
  ///
  /// # Errors
  ///
  /// [`GameError::Rules`] when the map is not a whole number of chunks.
  pub fn new(
    world: &World,
    sampler: &WorldSampler<'_>,
    solids: Option<Arc<LandSolids>>,
  ) -> Result<Self, GameError> {
    Ok(Self {
      ground: ground_collision(world, sampler)?,
      near: NearBuildings::new(solids.as_ref().and_then(|solids| solids.settled().cloned())),
      swings: DoorSwings::default(),
      solids,
      tile: world.manifest.tile_size_meters,
    })
  }

  /// The land whose outlines stop the avatar, or `None` on bare ground.
  #[must_use]
  pub fn land(&self) -> Option<&Arc<Land>> {
    self.solids.as_ref().and_then(|solids| solids.settled())
  }

  /// The ground's part: what can be stood on and how high it is, with nothing on it.
  #[must_use]
  pub fn ground(&self) -> &Collision {
    &self.ground
  }

  /// What solid thing the avatar is inside of with its middle at `x`, `y`, in tiles, and
  /// its feet `feet` meters above sea level.
  ///
  /// # Errors
  ///
  /// [`GameError::Render`] when what stands near cannot be worked out.
  pub fn solid_at(&self, x: f64, y: f64, feet: f64) -> Result<Option<SolidHit>, GameError> {
    let (east, south) = (x * self.tile, y * self.tile);
    let door = self
      .swings
      .shut_in_the_way(self.near.doors(), east, south, feet, &Walker::AVATAR);

    match (&self.solids, door) {
      (_, Some(door)) => Ok(Some(door)),
      (Some(solids), None) => solids.first_hit(east, south, feet, &Walker::AVATAR),
      (None, None) => Ok(None),
    }
  }

  /// Moves the doors near the avatar on by `dt` seconds: one it has come up to swings
  /// open, the others swing shut. To be called once a frame, before [`Obstacles::step`].
  ///
  /// # Errors
  ///
  /// [`GameError::Render`] if a landmark near could not be laid out.
  pub fn tend_doors(&mut self, dt: f64, avatar: &AvatarState) -> Result<(), GameError> {
    let (east, south) = (avatar.x * self.tile, avatar.y * self.tile);

    self.near.keep_up(east, south)?;
    self
      .swings
      .step(dt, self.near.doors(), east, south, avatar.altitude);

    Ok(())
  }

  /// How far open each door near the avatar stands, 0-1 of its swing, shut ones too:
  /// what `MoverTurns::open_door` takes, so the picture shows the doors as they stop.
  #[must_use]
  pub fn doors_open(&self) -> Vec<(MoverKey, f64)> {
    self.swings.open(self.near.doors())
  }

  /// The buildings near the avatar, as of the last [`Obstacles::tend_doors`].
  #[must_use]
  pub fn buildings(&self) -> &[NearBuilding] {
    self.near.buildings()
  }

  /// True where the avatar cannot stand on the ground at `x`, `y`, in tiles: the ground
  /// is shut there, or something solid stands there.
  ///
  /// # Errors
  ///
  /// As [`Obstacles::solid_at`].
  pub fn blocked(&self, sampler: &WorldSampler<'_>, x: f64, y: f64) -> Result<bool, GameError> {
    Ok(
      self.ground.blocked(sampler, x, y)
        || self
          .solid_at(x, y, sampler.height_at(x, y) * self.tile)?
          .is_some(),
    )
  }

  /// The first solid thing in the way of going straight from where `from` stands to
  /// where `to` does, and where along the way it is met, in tiles. The way is tried at
  /// every half width of the avatar, so a long stride cannot carry it through a trunk or
  /// a wall.
  fn met_on_the_way(
    &self,
    from: &AvatarState,
    to: &AvatarState,
  ) -> Result<Option<(f64, f64, SolidHit)>, GameError> {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let parts = (hypot(dx, dy) * self.tile / Walker::AVATAR.radius)
      .ceil()
      .max(1.0);
    let mut part = 1.0;

    while part <= parts {
      let (x, y) = (from.x + dx * part / parts, from.y + dy * part / parts);

      if let Some(hit) = self.solid_at(x, y, to.altitude)? {
        return Ok(Some((x, y, hit)));
      }

      part += 1.0;
    }

    Ok(None)
  }

  /// One frame of the avatar: `rules::avatar::step`, held to the solid things on the
  /// land. The stride is tried whole; then turned a little to either side, by the turns
  /// of `rules::SIDESTEPS` in their order (round a trunk); then with the part that goes
  /// into the thing taken off (along a wall), or a stride to the right along the outline
  /// of a round thing met dead on; and if none is open the avatar stays where it is. Flying, nothing stops it, and from inside something solid nothing solid
  /// does, so that an avatar set down in a trunk can walk out of it: both as the browser
  /// version has them.
  ///
  /// A stride turned aside is the rule's own step with what is held turned, so its
  /// speed, its slope and its height are the rule's; the figure still faces where it
  /// was steered. Slid along a wall or stopped, the avatar is put there after the rule's
  /// step, so for that frame its height is still closing on the ground a few centimeters
  /// on.
  ///
  /// Where the avatar then stands on a floor, a step or a low stone, its height closes on
  /// that instead of on the ground beneath.
  ///
  /// # Errors
  ///
  /// [`GameError::Rules`] as `rules::avatar::step`, or as [`Obstacles::solid_at`].
  pub fn step(
    &self,
    world: &AvatarWorld<'_>,
    before: &AvatarState,
    input: &AvatarInput,
    dt: f64,
  ) -> Result<AvatarState, GameError> {
    let mut after = self.stride(world, before, input, dt)?;

    // What it stands on, reached from where its feet were: the rule has settled it
    // toward the ground, and a floor above the ground bears it instead.
    if !after.flying
      && !after.swimming
      && let Some(solids) = &self.solids
      && let Some(floor) = solids.floor_under(
        after.x * self.tile,
        after.y * self.tile,
        before.altitude,
        &Walker::AVATAR,
      )?
    {
      let ground = self
        .ground
        .ground_at(world.sampler, &world.sea, after.x, after.y)
        * self.tile;

      if floor > ground {
        after.altitude =
          before.altitude + (floor - before.altitude) * min(1.0, dt * FLOOR_SETTLE_RATE);
      }
    }

    Ok(after)
  }

  /// The frame's stride, held to the solid things on the land: see [`Obstacles::step`].
  fn stride(
    &self,
    world: &AvatarWorld<'_>,
    before: &AvatarState,
    input: &AvatarInput,
    dt: f64,
  ) -> Result<AvatarState, GameError> {
    let whole = step(world, before, input, dt)?;
    let stayed = whole.x == before.x && whole.y == before.y;

    if self.solids.is_none()
      || whole.flying
      || stayed
      || self
        .solid_at(before.x, before.y, before.altitude)?
        .is_some()
    {
      return Ok(whole);
    }

    let Some((met_x, met_y, hit)) = self.met_on_the_way(before, &whole)? else {
      return Ok(whole);
    };

    for [cos, sin] in SIDESTEPS {
      // The stride goes the way of what is held seen in a mirror (avatar.js), so turning
      // what is held one way turns the stride the other: this is `SIDESTEPS`' own turn.
      let held = AvatarInput {
        intent_x: input.intent_x * cos + input.intent_y * sin,
        intent_y: input.intent_y * cos - input.intent_x * sin,
        ..*input
      };
      let turned = step(world, before, &held, dt)?;

      if self.met_on_the_way(before, &turned)?.is_none() {
        let mut aside = turned;

        aside.heading = whole.heading;

        return Ok(aside);
      }
    }

    let [out_east, out_south] = hit.way_out;
    let out = hypot(out_east, out_south);
    // Out of the thing by the shortest way and a hair more: the stride with the part
    // that went into it taken off.
    let clear = if out > 0.0 {
      (out + SKIN_METERS) / out / self.tile
    } else {
      0.0
    };
    let mut slid = whole;

    slid.x = met_x + out_east * clear;
    slid.y = met_y + out_south * clear;

    let stride = hypot(whole.x - before.x, whole.y - before.y);

    if hit.round
      && out > 0.0
      && hypot(slid.x - before.x, slid.y - before.y) < stride * DEAD_ON_SHARE
    {
      // A quarter turn from the way out: along the outline.
      slid.x += -out_south / out * stride;
      slid.y += out_east / out * stride;
    }

    let open = !self.ground.blocked(world.sampler, slid.x, slid.y)
      && self.met_on_the_way(before, &slid)?.is_none();

    if !open {
      slid.x = before.x;
      slid.y = before.y;
    }

    // The distance covered over the time it took, as the rule measures it.
    if dt > 0.0 {
      slid.speed = hypot(slid.x - before.x, slid.y - before.y) / dt;
    }

    Ok(slid)
  }
}
