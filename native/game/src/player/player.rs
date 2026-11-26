//! The avatar, its pose and its camera, and one frame of all three.

use std::sync::Arc;

use render::{Camera, FigurePlacement};
use rules::avatar::{AvatarInput, AvatarState, AvatarWorld, step};
use rules::character::{FigurePose, Gait, Stance, animate};
use rules::water_surface::Sea;
use rules::{CameraRig, CameraView, Look, ZOOM_MIDDLE_TILES};
use world::{World, WorldSampler};

use super::find_open_spot::find_open_spot;
use super::indoor_camera::IndoorCamera;
use super::obstacles::Obstacles;
use super::swimmer_marks::SwimmerMarks;
use crate::bench::{FIXED_STEP_SECONDS, Followed, FrameWater};
use crate::game_error::GameError;
use crate::land::{LandSolids, MoverKey};

/// How far above the avatar's feet the camera looks, and where its eyes are, in meters.
/// Same value as the `+ 1.5` in `target.set(…)` in main.js.
const EYE_HEIGHT: f64 = 1.5;

/// How far into its idle sway the figure starts, in seconds. The browser version draws
/// this at random for each figure so that no two sway together; there is one figure here,
/// and a fixed start makes every run the same.
const IDLE_START: f64 = 0.0;

/// How far south of the middle of the first landmark's footprint the avatar is set down,
/// in tiles, beyond half the footprint. Same value as the `+ 1` in
/// `home.y + home.footprintTiles / 2 + 1` in main.js.
const BESIDE_HOME: f64 = 1.0;

/// How long the avatar is given to come to rest where it is set down, in seconds, before
/// anything is made of what it does: its height closes on where it should be at 14 a
/// second (avatar.js), so after two seconds it is within a millionth of a millionth of it.
const REST_SECONDS: f64 = 2.0;

/// Half of a footprint, and the middle of a map with no landmarks.
const HALVES: f64 = 2.0;

/// The avatar in a world, the figure's pose and the camera that follows it.
///
/// One [`Player::step`] is one frame of the browser version's loop: the avatar moves, the
/// figure's limbs follow, and the camera follows the avatar. Nothing here reads a clock or
/// a key; the frame's length and what is held are given.
#[derive(Debug, Clone)]
pub struct Player {
  /// The world walked in.
  world: Arc<World>,
  /// What stands in the way in it: its ground, and the solid things on its land.
  obstacles: Obstacles,
  /// Where the avatar is and what it is doing.
  avatar: AvatarState,
  /// What the figure carries from frame to frame.
  gait: Gait,
  /// The figure's pose this frame.
  pose: FigurePose,
  /// The camera that follows.
  rig: CameraRig,
  /// Where the camera is and what it looks at this frame.
  view: CameraView,
  /// What keeps the camera inside the room the avatar is in.
  indoor: IndoorCamera,
  /// The rings and the bubbles the avatar has left in the water.
  marks: SwimmerMarks,
  /// How long the frames so far add up to, in seconds: the water's clock.
  seconds: f64,
  /// How far the tide stands above mean sea level, in meters.
  tide_meters: f64,
}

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
      seconds: 0.0,
      tide_meters,
      world,
      obstacles,
      avatar,
      gait,
      pose,
      rig,
    })
  }

  /// Where the browser version sets the avatar down, in tiles: an open spot just south of
  /// the world's first landmark, or the middle of a world with no landmarks. Open is
  /// clear of the ground's own rules and of `solids`, the outlines of what is drawn there.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] or [`GameError::Rules`], as [`Player::new`], or
  /// [`GameError::Render`] when what stands there cannot be worked out.
  pub fn starting_place(
    world: &World,
    solids: Option<Arc<LandSolids>>,
  ) -> Result<(f64, f64), GameError> {
    let manifest = &world.manifest;
    let sampler = WorldSampler::new(world)?;
    let obstacles = Obstacles::new(world, &sampler, solids)?;
    let (x, y) = manifest.landmarks.first().map_or(
      (
        f64::from(manifest.width_tiles) / HALVES,
        f64::from(manifest.height_tiles) / HALVES,
      ),
      |home| (home.x, home.y + home.footprint_tiles / HALVES + BESIDE_HOME),
    );

    find_open_spot(&obstacles, &sampler, x, y)
  }

  /// The point the camera follows, in meters: the avatar's eyes.
  fn eyes(&self) -> [f64; 3] {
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
  fn sea_after(&self, dt: f64) -> Sea {
    Sea::of(&self.world.manifest, self.seconds + dt, self.tide_meters)
  }

  /// Advances everything by `dt` seconds: the avatar moves as `input` says, steered by the
  /// camera's present angle whatever `input.camera_yaw` holds; the figure's limbs follow;
  /// the camera follows the avatar and is orbited and zoomed by `look`; and the rings and
  /// bubbles it leaves in the water spread, rise and are added to.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] when the world's grids are not square, [`GameError::Rules`]
  /// when the avatar has left the numbers (see `rules::avatar::step`), or
  /// [`GameError::Render`] when what stands near it cannot be worked out.
  pub fn step(&mut self, dt: f64, input: &AvatarInput, look: &Look) -> Result<(), GameError> {
    self.obstacles.tend_doors(dt, &self.avatar)?;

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
    self.view = self.rig.update(&sampler, dt, look, self.eyes());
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
  }

  /// Returns to the ground, if the ground below can be stood on and nothing solid stands
  /// there. Over ground that cannot be stood on the avatar flies on and says so; over a
  /// trunk or a roof it flies on and says nothing, since only `rules::avatar` can put up
  /// its notice (it would need `AvatarState::refuse_landing`, public).
  ///
  /// # Errors
  ///
  /// [`GameError::World`] when the world's grids are not square, or
  /// [`GameError::Render`] when what stands below cannot be worked out.
  pub fn land(&mut self) -> Result<(), GameError> {
    let sampler = WorldSampler::new(&self.world)?;
    let sea = self.sea_after(0.0);
    let ground = self
      .obstacles
      .ground()
      .ground_at(&sampler, &sea, self.avatar.x, self.avatar.y)
      * self.world.manifest.tile_size_meters;

    if self
      .obstacles
      .solid_at(self.avatar.x, self.avatar.y, ground)?
      .is_some()
    {
      return Ok(());
    }

    self.avatar.land(&AvatarWorld {
      manifest: &self.world.manifest,
      sampler: &sampler,
      collision: self.obstacles.ground(),
      sea,
    });

    Ok(())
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

  /// The figure to draw this frame, or `None` while looking through its eyes.
  #[must_use]
  pub fn figure(&self) -> Option<FigurePlacement> {
    let tile = self.world.manifest.tile_size_meters;

    (!self.rig.first_person()).then_some(FigurePlacement {
      east_meters: self.avatar.x * tile,
      height_meters: self.avatar.altitude,
      south_meters: self.avatar.y * tile,
      heading: self.avatar.heading,
      pose: self.pose,
    })
  }
}
