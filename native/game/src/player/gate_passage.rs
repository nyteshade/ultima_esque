//! The player's avatar among the gates at the waystones.

use std::cell::RefCell;

use rules::avatar::{AvatarState, AvatarWorld};
use rules::day_clock::DayClock;

use super::obstacles::Obstacles;
use super::player::Player;
use crate::game_error::GameError;
use crate::gates::{GateFrame, GateWalk};

impl Player {
  /// Tells the player the hour and the day, which the gates at the waystones open by. Until
  /// it is told, it is the morning the browser version starts on, when every gate is shut.
  pub fn keep_time(&mut self, clock: DayClock) {
    self.gates.keep_time(clock);
  }

  /// What the frame shows of the avatar's dealings with the gates: how far the picture is
  /// faded on the way through one, and what the HUD says of the one at hand.
  #[must_use]
  pub fn gate(&self) -> &GateFrame {
    self.gates.frame()
  }

  /// Moves `avatar`'s dealings with the gates on by `dt` seconds, before it moves, as
  /// `gates.update` comes before `avatar.update` in main.js: a gate it has walked into
  /// fades the picture out, and on the frame the picture is dark the avatar is set down
  /// beside the far stone, on the ground there, facing away from it, as `place` in
  /// avatar.js sets it. `obstacles` says where something solid stands. The player's own
  /// parts are handed over one by one, since `world` reads some of them.
  pub(super) fn pass_gates(
    gates: &mut GateWalk,
    avatar: &mut AvatarState,
    obstacles: &Obstacles,
    dt: f64,
    world: &AvatarWorld<'_>,
  ) -> Result<(), GameError> {
    // The rule asks where is solid through a plain yes or no; the first failure to work
    // that out is kept and returned, and the place it was asked of is taken as solid.
    let failed = RefCell::new(None);
    let arrival = gates.step(dt, world.manifest, world.sampler, avatar, |x, y| {
      obstacles
        .blocked(world.sampler, x, y)
        .unwrap_or_else(|error| {
          failed.borrow_mut().get_or_insert(error);

          true
        })
    });

    if let Some(error) = failed.into_inner() {
      return Err(error);
    }

    if let Some(arrival) = arrival {
      avatar.x = arrival.x;
      avatar.y = arrival.y;
      avatar.altitude = world
        .collision
        .ground_at(world.sampler, &world.sea, arrival.x, arrival.y)
        * world.manifest.tile_size_meters;
      avatar.heading = arrival.heading;
    }

    Ok(())
  }
}
