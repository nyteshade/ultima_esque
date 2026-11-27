//! The avatar the command line asked for.

use std::sync::Arc;

use rules::Look;
use rules::avatar::AvatarInput;
use rules::day_clock::DayClock;
use rules::tide_height::tide_at;
use world::World;

use super::player::Player;
use super::starting_place::starting_place;
use crate::bench::FIXED_STEP_SECONDS;
use crate::game_error::GameError;
use crate::land::LandSolids;
use crate::options::{Options, ViewKind};

/// How long the avatar stands before a picture is taken of it, in seconds. Its height
/// closes on where it should be at 14 a second and its lean at 5 a second (avatar.js,
/// character.js), so after two seconds both are within a twenty-thousandth of rest, and
/// an avatar set down in the sea is afloat.
const SETTLE_SECONDS: f64 = 2.0;

/// What `AvatarInput::depth` holds while the dive key is down. Same value as the `1` that
/// `depth` in input.js gives for C.
pub(crate) const DIVE: f64 = 1.0;

/// The player the options describe: the avatar set down at `--at` (or where the browser
/// version starts), the camera behind it or in its eyes, turned and zoomed as `--yaw`,
/// `--pitch` and `--zoom` say, for a picture of the given `aspect`, in the sea of `--hour`'s
/// tide and among the gates of that hour. `solids` is the outlines of what the picture draws on the land (`land_solids`
/// of the same options), which stop the avatar; `None` is bare ground.
///
/// # Errors
///
/// [`GameError::World`] or [`GameError::Rules`] when the world cannot be walked in, or
/// [`GameError::Render`] when what stands where it starts cannot be worked out.
pub fn start_player(
  options: &Options,
  world: &Arc<World>,
  solids: Option<Arc<LandSolids>>,
  aspect: f64,
) -> Result<Player, GameError> {
  let (x, y) = match options.at {
    Some(place) => place,
    None => starting_place(world, solids.clone())?,
  };
  let mut player = Player::new(
    Arc::clone(world),
    solids,
    x,
    y,
    aspect,
    tide_at(options.hour),
  )?;

  // The gates at the waystones open by the hour the options ask for.
  player.keep_time(DayClock::at_hour(options.hour));

  let rig = player.rig_mut();
  let before = *rig;

  if options.view == Some(ViewKind::First) {
    rig.toggle_first_person();
  }

  if let Some(tiles) = options.zoom_tiles {
    rig.set_view_width(tiles);
  }

  if options.yaw_degrees.is_some() || options.pitch_degrees.is_some() {
    // A compass bearing looks along `(sin, -cos)` and the rig looks along
    // `(-sin(yaw), -cos(yaw))`, so the rig's angle is the bearing turned over. A view that
    // looks down by some angle has the rig that angle above level, in both views.
    rig.turn_to(
      options
        .yaw_degrees
        .map_or(before.yaw(), |bearing| -bearing.to_radians()),
      options
        .pitch_degrees
        .map_or(before.pitch(), |tilt| -tilt.to_radians()),
    );
  }

  if *rig != before {
    // A frame of no length brings the camera to its new place without moving the avatar.
    player.step(0.0, &AvatarInput::default(), &Look::default())?;
  }

  Ok(player)
}

/// Runs a player through what a screenshot asks of it: taking off if `--flying`, standing
/// for [`SETTLE_SECONDS`], then holding forward for `--walk` seconds, with Shift if
/// `--run`, then holding the dive key for `--dive` seconds, and last swinging the camera
/// round by `--orbit`. Every step is one fixed frame, so the same options give the same
/// picture.
///
/// # Errors
///
/// [`GameError::World`] or [`GameError::Rules`], as [`Player::step`].
pub fn pose_for_picture(player: &mut Player, options: &Options) -> Result<(), GameError> {
  let frames = |seconds: f64| {
    // A time on the command line is finite and zero or more; the cast saturates otherwise.
    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      reason = "a whole number of frames, zero or more; saturating is right for anything else"
    )]
    let frames = (seconds / FIXED_STEP_SECONDS).round() as u64;

    frames
  };
  let walking = AvatarInput {
    intent_y: 1.0,
    running: options.run,
    ..AvatarInput::default()
  };

  let diving = AvatarInput {
    depth: DIVE,
    ..AvatarInput::default()
  };

  if options.flying {
    player.take_off();
  }

  for _ in 0..frames(SETTLE_SECONDS) {
    player.step(
      FIXED_STEP_SECONDS,
      &AvatarInput::default(),
      &Look::default(),
    )?;
  }

  for _ in 0..frames(options.walk_seconds) {
    player.step(FIXED_STEP_SECONDS, &walking, &Look::default())?;
  }

  for _ in 0..frames(options.dive_seconds) {
    player.step(FIXED_STEP_SECONDS, &diving, &Look::default())?;
  }

  if options.orbit_degrees != 0.0 {
    player.orbit_camera(options.orbit_degrees.to_radians())?;
  }

  Ok(())
}
