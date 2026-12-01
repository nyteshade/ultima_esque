//! The avatar, its pose and its camera, and one frame of all three.

use std::sync::Arc;

use render::{Camera, FigurePlacement};
use rules::avatar::{AvatarInput, AvatarState, AvatarWorld, step};
use rules::character::{FigurePose, Gait, Stance, animate};
use rules::day_clock::DayClock;
use rules::water_surface::Sea;
use rules::{CameraRig, CameraView, Look, ZOOM_MIDDLE_TILES};
use world::{World, WorldSampler};

use super::below::Below;
use super::indoor_camera::IndoorCamera;
use super::obstacles::Obstacles;
use super::swimmer_marks::SwimmerMarks;
use crate::bench::{FIXED_STEP_SECONDS, Followed, FrameWater};
use crate::game_error::GameError;
use crate::gates::GateWalk;
use crate::land::{LandSolids, MoverKey};

/// How far above the avatar's feet the camera looks, and where its eyes are, in meters.
/// Same value as the `+ 1.5` in `target.set(…)` in main.js.
const EYE_HEIGHT: f64 = 1.5;

/// How far into its idle sway the figure starts, in seconds. The browser version draws
/// this at random for each figure so that no two sway together; there is one figure here,
/// and a fixed start makes every run the same.
const IDLE_START: f64 = 0.0;

/// How long the avatar is given to come to rest where it is set down, in seconds, before
/// anything is made of what it does: its height closes on where it should be at 14 a
/// second (avatar.js), so after two seconds it is within a millionth of a millionth of it.
const REST_SECONDS: f64 = 2.0;

/// The avatar in a world, the figure's pose and the camera that follows it.
///
/// One [`Player::step`] is one frame of the browser version's loop: the avatar moves, the
/// figure's limbs follow, and the camera follows the avatar. Nothing here reads a clock or
/// a key; the frame's length and what is held are given.
#[derive(Debug, Clone)]
pub struct Player {
  /// The world walked in.
  pub(super) world: Arc<World>,
  /// What stands in the way in it: its ground, and the solid things on its land.
  pub(super) obstacles: Obstacles,
  /// Where the avatar is and what it is doing.
  pub(super) avatar: AvatarState,
  /// What the figure carries from frame to frame.
  pub(super) gait: Gait,
  /// The figure's pose this frame.
  pub(super) pose: FigurePose,
  /// The camera that follows.
  pub(super) rig: CameraRig,
  /// Where the camera is and what it looks at this frame.
  pub(super) view: CameraView,
  /// What keeps the camera inside the room the avatar is in.
  indoor: IndoorCamera,
  /// The rings and the bubbles the avatar has left in the water.
  marks: SwimmerMarks,
  /// Its dealings with the gates at the waystones (`gate_passage.rs`).
  pub(super) gates: GateWalk,
  /// How long the frames so far add up to, in seconds: the water's clock.
  pub(super) seconds: f64,
  /// How far the tide stands above mean sea level, in meters.
  pub(super) tide_meters: f64,
  /// The dungeon level the avatar is down in, if it is down in one.
  pub(super) below: Option<Below>,
  /// Whether a landing was asked for and refused, to be made at the first open ground the
  /// avatar comes over ([`Player::land`]).
  pub(super) landing_wanted: bool,
}

/// The speed under which the avatar counts as standing still, in tiles a second: a
/// hundredth of a meter a second.
const STILL_TILES_PER_SECOND: f64 = 0.001;

impl Player {
  /// Sets the avatar down at a place, in tiles, with the camera behind it at the browser
  /// version's starting angle and zoom, for a picture of the given `aspect` (width over
  /// height), in a sea whose tide stands `tide_meters` above mean sea level
  /// (`rules::tide_height::tide_at` of the hour). `solids` is the outlines of what is
  /// drawn on the land, which stop the avatar; with `None` it walks bare ground, where
  /// nothing stands.
  ///
  /// The avatar is set down at rest: on the ground, or afloat where the place is out of
  /// its depth. The browser version only ever starts on land, where the two are the same;
  /// its starting state in the sea is the seabed, from which the movement rule floats it
  /// up, so that rule is run here with nobody at the keys until it has. Nothing is left on
  /// the water for it: no rings and no bubbles.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] when the world's grids are not square, or [`GameError::Rules`]
  /// when the map is not a whole number of chunks or the place is not on the numbers.
  pub fn new(
    world: Arc<World>,
    solids: Option<Arc<LandSolids>>,
    x: f64,
    y: f64,
    aspect: f64,
    tide_meters: f64,
  ) -> Result<Self, GameError> {
    let sampler = WorldSampler::new(&world)?;
    let obstacles = Obstacles::new(&world, &sampler, solids)?;
    // The water has not begun to move: the avatar comes to rest in the sea of the first
    // moment, which is the sea the first frame is drawn with.
    let sea = Sea::of(&world.manifest, 0.0, tide_meters);
    let avatar_world = AvatarWorld {
      manifest: &world.manifest,
      sampler: &sampler,
      collision: obstacles.ground(),
      sea,
    };
    let mut avatar = AvatarState::standing_at(&avatar_world, x, y);
    let mut rested = 0.0;

    while rested < REST_SECONDS {
      avatar = step(
        &avatar_world,
        &avatar,
        &AvatarInput::default(),
        FIXED_STEP_SECONDS,
      )?;
      rested += FIXED_STEP_SECONDS;
    }

    let gait = Gait::starting(IDLE_START);
    // A frame of no length poses the figure at rest without moving anything on.
    let (gait, pose) = animate(&gait, 0.0, 0.0, Stance::Ground, 0.0);
    // The rig is made for the picture's shape, so the starting zoom is the middle preset's
    // 11 tiles whatever that shape is, as in main.js.
    let mut rig = CameraRig::new(&world.manifest, aspect);

    rig.set_view_width(ZOOM_MIDDLE_TILES);

    let tile = world.manifest.tile_size_meters;
    // The camera's first frame puts it at its place behind the avatar's eyes.
    let view = rig.update(
      &sampler,
      0.0,
      &Look::default(),
      [
        avatar.x * tile,
        avatar.altitude + EYE_HEIGHT,
        avatar.y * tile,
      ],
    );

    Ok(Self {
      view,
      indoor: IndoorCamera::default(),
      marks: SwimmerMarks::new(&avatar, &world, &sampler, obstacles.ground(), &sea),
      // Ten in the morning, when every gate is shut, until the hour is told.
      gates: GateWalk::new(&world, DayClock::START),
      seconds: 0.0,
      tide_meters,
      below: None,
      landing_wanted: false,
      world,
      obstacles,
      avatar,
      gait,
      pose,
      rig,
    })
  }

  /// The point the camera follows, in meters: the avatar's eyes.
  fn eyes(&self) -> [f64; 3] {
    if let Some(below) = &self.below {
      return below.eyes();
    }

    self.eyes_outside()
  }

  /// The avatar's eyes out in the world, in meters east, up and south.
  pub(super) fn eyes_outside(&self) -> [f64; 3] {
    let tile = self.world.manifest.tile_size_meters;

    [
      self.avatar.x * tile,
      self.avatar.altitude + EYE_HEIGHT,
      self.avatar.y * tile,
    ]
  }

  /// How far open each door near the avatar stands, 0-1 of its swing, for whoever draws
  /// the frame to hand to `MoverTurns::open_door`.
  #[must_use]
  pub fn doors_open(&self) -> Vec<(MoverKey, f64)> {
    self.obstacles.doors_open()
  }

  /// Tells the player where the tide now stands, in meters above mean sea level, as the
  /// day runs on. A screenshot and a bench hold the hour still and never call this.
  pub fn turn_tide(&mut self, tide_meters: f64) {
    self.tide_meters = tide_meters;
  }

  /// The sea as the frame after `dt` more seconds is drawn with it: the avatar is moved
  /// through the sea of the moment it will be seen in.
  pub(super) fn sea_after(&self, dt: f64) -> Sea {
    Sea::of(&self.world.manifest, self.seconds + dt, self.tide_meters)
  }

  /// Advances everything by `dt` seconds: the avatar moves as `input` says, steered by the
  /// camera's present angle whatever `input.camera_yaw` holds; the figure's limbs follow;
  /// the camera follows the avatar and is orbited and zoomed by `look`; and the rings and
  /// bubbles it leaves in the water spread, rise and are added to. Before it moves, a gate
  /// it has walked into may carry it to another waystone.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] when the world's grids are not square, [`GameError::Rules`]
  /// when the avatar has left the numbers (see `rules::avatar::step`), or
  /// [`GameError::Render`] when what stands near it cannot be worked out.
  pub fn step(&mut self, dt: f64, input: &AvatarInput, look: &Look) -> Result<(), GameError> {
    if self.below.is_some() {
      return self.step_below(dt, input, look);
    }

    self.obstacles.tend_doors(dt, &self.avatar)?;
    self.land_if_wanted()?;

    let sampler = WorldSampler::new(&self.world)?;
    let tile = self.world.manifest.tile_size_meters;
    let sea = self.sea_after(dt);
    let avatar_world = AvatarWorld {
      manifest: &self.world.manifest,
      sampler: &sampler,
      collision: self.obstacles.ground(),
      sea,
    };
    let input = AvatarInput {
      camera_yaw: self.rig.yaw(),
      ..*input
    };

    Self::pass_gates(
      &mut self.gates,
      &mut self.avatar,
      &self.obstacles,
      dt,
      &avatar_world,
    )?;

    self.avatar = self
      .obstacles
      .step(&avatar_world, &self.avatar, &input, dt)?;

    let stance = if self.avatar.flying {
      Stance::Flying
    } else if self.avatar.swimming {
      Stance::Swimming
    } else {
      Stance::Ground
    };

    // No wind blows on the cloak until there is weather (phase 6).
    (self.gait, self.pose) = animate(&self.gait, dt, self.avatar.speed * tile, stance, 0.0);
    // Indoors, standing still, the camera swings round the avatar toward where the room
    // has space for it, as a drag of the mouse would turn it. Never while it walks: the
    // keys walk the way the camera looks, and a camera that turned by itself would turn
    // the walker off the line it was walking. Nor while the mouse turns it: the player's
    // own turn wins.
    let swing = if self.avatar.speed < STILL_TILES_PER_SECOND && look.dx == 0.0 {
      self.indoor.swing()
    } else {
      0.0
    };
    let look = Look {
      dx: look.dx + CameraRig::drag_to_orbit(swing),
      ..*look
    };

    self.view = self.rig.update(&sampler, dt, &look, self.eyes());
    let eyes = self.eyes();

    self.view = self.indoor.hold(
      self.view,
      eyes,
      self.avatar.altitude,
      self.obstacles.buildings(),
      self.rig.first_person(),
      dt,
    );
    self.marks.step(
      dt,
      &self.avatar,
      &self.world,
      &sampler,
      self.obstacles.ground(),
      &sea,
    );
    self.seconds = sea.seconds;

    Ok(())
  }

  /// Swings the camera round the avatar by `turn` radians, clockwise seen from above, as
  /// a drag of the mouse would, with no time passing: the avatar and its pose stay as they
  /// are. Because no time passes, the camera does not yet rise to see over a hill the new
  /// angle puts in its way; it does over the frames that follow.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] when the world's grids are not square.
  pub fn orbit_camera(&mut self, turn: f64) -> Result<(), GameError> {
    if self.below.is_some() {
      self.orbit_below(turn);

      return Ok(());
    }

    let sampler = WorldSampler::new(&self.world)?;
    let look = Look {
      // Clockwise seen from above is the way the rig's own angle falls.
      dx: CameraRig::drag_to_orbit(-turn),
      ..Look::default()
    };

    self.view = self.rig.update(&sampler, 0.0, &look, self.eyes());
    let eyes = self.eyes();

    self.view = self.indoor.hold(
      self.view,
      eyes,
      self.avatar.altitude,
      self.obstacles.buildings(),
      self.rig.first_person(),
      0.0,
    );

    Ok(())
  }

  /// Starts flying.
  pub fn take_off(&mut self) {
    self.avatar.take_off();
    self.landing_wanted = false;
  }

  /// Tells the camera the picture's shape: `aspect` is its width over its height.
  pub fn resize(&mut self, aspect: f64) {
    self.rig.resize(aspect);
  }

  /// The camera that follows the avatar, to zoom it or change its view.
  pub fn rig_mut(&mut self) -> &mut CameraRig {
    &mut self.rig
  }

  /// The camera that follows the avatar.
  #[must_use]
  pub fn rig(&self) -> &CameraRig {
    &self.rig
  }

  /// Where the avatar is and what it is doing.
  #[must_use]
  pub fn avatar(&self) -> &AvatarState {
    &self.avatar
  }

  /// The camera for this frame.
  #[must_use]
  pub fn camera(&self) -> Camera {
    Camera::looking_at(self.view.position, self.view.look_at)
  }

  /// The avatar as the camera follows it: where it is and how far behind it the camera is.
  #[must_use]
  pub fn followed(&self) -> Followed {
    Followed {
      x_tiles: self.avatar.x,
      y_tiles: self.avatar.y,
      altitude_meters: self.avatar.altitude,
      distance_meters: self.rig.distance(),
      // Down in a dungeon the avatar is under a roof of rock: no rain falls there and the
      // sky is out of sight, as in a room.
      indoors: self.indoor.inside() || self.below.is_some(),
    }
  }

  /// The water as this frame shows it: how long it has been moving, which is the time the
  /// frames so far add up to, and the rings and bubbles the avatar has left in it.
  #[must_use]
  pub fn water(&self) -> FrameWater {
    FrameWater {
      seconds: self.seconds,
      tide_meters: self.tide_meters,
      rings: self.marks.rings(),
      bubbles: self.marks.bubbles().to_vec(),
    }
  }

  /// The figure to draw this frame, or `None` while looking through its eyes, or from
  /// so near behind them in a small room that it would fill the picture.
  #[must_use]
  pub fn figure(&self) -> Option<FigurePlacement> {
    let tile = self.world.manifest.tile_size_meters;
    let (east, height, south, heading) = self.standing_at(tile);

    (!self.rig.first_person() && !self.indoor.crowded()).then_some(FigurePlacement {
      east_meters: east,
      height_meters: height,
      south_meters: south,
      heading,
      pose: self.pose,
    })
  }
}
