//! The avatar down in a dungeon: its level, where it stands in it, and the way back out.

use models::DungeonLevel;
use rules::CameraView;
use rules::avatar::AvatarInput;
use rules::character::{Stance, animate};
use rules::interiors::IndoorStep;
use rules::interiors::dungeon::WALL_HEIGHT;
use rules::water_surface::Sea;
use rules::{CameraRig, Look};
use world::WorldSampler;

use super::player::Player;
use crate::game_error::GameError;
use crate::land::Making;
use crate::life::{DungeonView, below_landmark_by};

/// How far above the level's floor the avatar's eyes are, in meters. The same as the eye
/// height of the look round a level (`dungeon_view.rs`), so that going down does not move
/// the eye.
const EYE_HEIGHT: f64 = 1.6;

/// How far inside the level's rock the camera is kept, in meters: the picture's near plane
/// is 0.5 m off and its corners 0.66 m from the camera, so a camera nearer a wall than
/// that has the wall cut away in front of it.
const CAMERA_CLEAR: f64 = 0.66;

/// The least of the way from the avatar's eyes a confined camera is drawn in to, as a
/// share of the way: the same least as `rules::interiors::PlanLayout::confine` keeps.
const LEAST_KEPT: f64 = 0.12;

/// How far in front of the mouth the avatar is put on coming back out, in meters: the
/// browser version's `BACK_FROM_DOOR`, so that it does not stand on the spot that would
/// take it straight back in.
const BACK_FROM_MOUTH: f64 = 0.6;

/// The avatar down in a dungeon level: the level and its vermin, the model it is drawn
/// from, its torches, and where the avatar stands in it.
#[derive(Debug, Clone)]
pub struct Below {
  /// The level, its vermin, its model, its torches and the room its light is its own in.
  pub view: DungeonView,
  /// Where the avatar stands on the level's floor, in meters from the middle of the
  /// level, and which way it faces.
  pub walk: IndoorStep,
  /// The landmark whose mouth the avatar came down by, as its place in the manifest's
  /// list.
  pub mouth: usize,
  /// Where the avatar stood out in the world when it went down, in tiles east and south,
  /// and which way it faced: where coming back out puts it.
  outside: (f64, f64, f64),
}

impl Below {
  /// The avatar down in `view`'s level, standing where someone coming down the way in
  /// stands, facing away from it.
  #[must_use]
  pub fn new(view: DungeonView, mouth: usize, outside: (f64, f64, f64)) -> Self {
    let [x, _, z] = view.life.way_in();
    let origin = view.life.origin();
    let mut walk = IndoorStep::new();

    walk.move_to(x - origin[0], z - origin[2]);

    Self {
      view,
      walk,
      mouth,
      outside,
    }
  }

  /// Where the avatar stood out in the world when it went down, in tiles east and south,
  /// and which way it faced.
  #[must_use]
  pub fn outside(&self) -> (f64, f64, f64) {
    self.outside
  }

  /// What the readout calls the level ("cavern, level 1"), as the browser version's
  /// places name theirs.
  #[must_use]
  pub fn title(&self) -> &str {
    &self.view.title
  }

  /// What the level is made of.
  #[must_use]
  pub fn style(&self) -> rules::interiors::DungeonStyle {
    self.view.style
  }

  /// The level walked in.
  #[must_use]
  pub fn level(&self) -> &DungeonLevel {
    self.view.life.level()
  }

  /// Where the middle of the level's floor is, in meters east, up and south.
  #[must_use]
  pub fn origin(&self) -> [f64; 3] {
    self.view.life.origin()
  }

  /// How high the level's floor is above the sea, in meters.
  #[must_use]
  pub fn floor(&self) -> f64 {
    self.origin()[1]
  }

  /// Where the avatar stands on the map, in meters east, up and south: its feet on the
  /// level's floor.
  #[must_use]
  pub fn at(&self) -> [f64; 3] {
    let [ox, oy, oz] = self.origin();

    [ox + self.walk.x, oy, oz + self.walk.z]
  }

  /// Where the avatar's eyes are, in meters east, up and south.
  #[must_use]
  pub fn eyes(&self) -> [f64; 3] {
    let [x, y, z] = self.at();

    [x, y + EYE_HEIGHT, z]
  }

  /// Moves the avatar for a frame of `dt` seconds, held to the level's rock and what lies
  /// about in it, and gives the camera for the frame: `view` as the rig gave it, brought
  /// in along its own line of sight so that it stays inside the level.
  pub fn step(&mut self, dt: f64, input: &AvatarInput, view: CameraView) -> CameraView {
    let level = self.view.life.level();
    let running = input.running;

    self.walk.update(
      dt,
      (input.intent_x, input.intent_y),
      running,
      input.camera_yaw,
      |x, z| level.blocked(x, z),
    );

    self.confine(view)
  }

  /// The camera for a frame, `view` as the rig gave it, brought in along its own line of
  /// sight so that it stays inside the level: within the rock's walls, under the roof and
  /// above the floor. The idea is `rules::interiors::PlanLayout::confine`'s, over a level
  /// whose walls are rock a cell at a time rather than a room's box.
  fn confine(&self, view: CameraView) -> CameraView {
    let eyes = self.eyes();
    let level = self.view.life.level();
    let origin = self.origin();
    let half = f64::from(rules::interiors::dungeon::GRID) * rules::interiors::dungeon::CELL / 2.0;
    let (low, high) = (
      origin[1] + CAMERA_CLEAR,
      origin[1] + WALL_HEIGHT - CAMERA_CLEAR,
    );
    let mut keep: f64 = 1.0;

    // The level's own box, brought in by the camera's clearance.
    for (axis, limit) in [(0, half - CAMERA_CLEAR), (2, half - CAMERA_CLEAR)] {
      let step = view.position[axis] - eyes[axis];
      let from = eyes[axis] - origin[axis];

      if step != 0.0 && (from + step).abs() > limit {
        keep = keep.min(((limit * step.signum() - from) / step).max(0.0));
      }
    }

    // Rock between the eyes and the camera: the line is walked a step at a time and the
    // camera kept at the last point of it that is in the open.
    let steps = 24;
    let mut clear = keep;

    for step in 1..=steps {
      let along = keep * f64::from(step) / f64::from(steps);
      let x = eyes[0] + (view.position[0] - eyes[0]) * along - origin[0];
      let z = eyes[2] + (view.position[2] - eyes[2]) * along - origin[2];

      if level.solid(x, z) {
        clear = keep * f64::from(step - 1) / f64::from(steps);

        break;
      }
    }

    let kept = clear.max(LEAST_KEPT);
    let mut position = [0, 1, 2].map(|axis| eyes[axis] + (view.position[axis] - eyes[axis]) * kept);

    // Under the roof and above the floor, whatever the line of sight came to.
    position[1] = position[1].clamp(low, high);

    CameraView {
      position,
      look_at: eyes,
    }
  }
}

impl Player {
  /// One frame of the avatar down in a dungeon: it walks the level's floor, held to its
  /// rock, and the camera follows it, held inside the level. Nothing of the open world is
  /// read: no ground, no sea, no doors.
  pub(super) fn step_below(
    &mut self,
    dt: f64,
    input: &AvatarInput,
    look: &Look,
  ) -> Result<(), GameError> {
    let Some(below) = &mut self.below else {
      return Ok(());
    };
    let input = AvatarInput {
      camera_yaw: self.rig.yaw(),
      ..*input
    };
    let eyes = below.eyes();
    let view = self.rig.update_over(dt, look, eyes, |_, _| below.floor());
    let view = below.step(dt, &input, view);
    let stance = Stance::Ground;

    (self.gait, self.pose) = animate(&self.gait, dt, below.walk.speed(), stance, 0.0);
    self.view = view;

    Ok(())
  }

  /// Swings the camera round the avatar down in a dungeon, with no time passing.
  pub(super) fn orbit_below(&mut self, turn: f64) {
    let Some(below) = &mut self.below else {
      return;
    };
    let look = Look {
      dx: CameraRig::drag_to_orbit(-turn),
      ..Look::default()
    };
    let eyes = below.eyes();
    let view = self.rig.update_over(0.0, &look, eyes, |_, _| below.floor());

    self.view = below.step(0.0, &AvatarInput::default(), view);
  }

  /// Where the figure stands this frame, in meters east, up and south, and which way it
  /// faces: on the level's floor down in a dungeon, else on the ground.
  pub(super) fn standing_at(&self, tile: f64) -> (f64, f64, f64, f64) {
    match &self.below {
      Some(below) => {
        let [x, y, z] = below.at();

        (x, y, z, below.walk.heading())
      }
      None => (
        self.avatar.x * tile,
        self.avatar.altitude,
        self.avatar.y * tile,
        self.avatar.heading,
      ),
    }
  }

  /// How long the frames so far add up to, in seconds: the water's clock.
  pub(super) fn seconds(&self) -> f64 {
    self.seconds
  }

  /// How far the tide stands above mean sea level, in meters.
  pub(super) fn tide(&self) -> f64 {
    self.tide_meters
  }

  /// The dungeon level the avatar is down in, if it is down in one.
  #[must_use]
  pub fn below(&self) -> Option<&Below> {
    self.below.as_ref()
  }

  /// Takes the avatar down into the first level of the dungeon under the landmark whose
  /// place in the manifest's list is `mouth`, standing where someone coming down the way
  /// in stands. The level is laid out and its model built here, on the thread that asks:
  /// a few tens of milliseconds, so a window does not do this on its frame thread but
  /// asks a worker for the level first (`Pending::start` in `window/app/use_key.rs`).
  ///
  /// # Errors
  ///
  /// [`GameError::World`] or [`GameError::Rules`] when the world cannot be read where the
  /// landmark is.
  pub fn enter_below(&mut self, mouth: usize) -> Result<(), GameError> {
    let Some(view) = self.below_view_by(mouth, Making::Build)? else {
      return Ok(());
    };

    self.enter_below_with(view, mouth);

    Ok(())
  }

  /// The first level of the dungeon under the mouth whose place in the manifest's list is
  /// `mouth`, taken from what is built already: `None` while a worker thread is still
  /// building it, and nothing is built or laid out here. The window's frame asks this,
  /// because laying a level out and building its model takes a few tens of milliseconds,
  /// which is more than a frame has (`Player::enter_below_with` takes the level a worker
  /// thread has built).
  ///
  /// # Errors
  ///
  /// [`GameError::World`] or [`GameError::Rules`] when the world cannot be read where the
  /// landmark is.
  pub fn below_view(&self, mouth: usize) -> Result<Option<DungeonView>, GameError> {
    self.below_view_by(mouth, Making::OnlyBuilt)
  }

  /// As [`Player::below_view`], laying the level out and building its model only if
  /// `making` lets it.
  ///
  /// # Errors
  ///
  /// As [`Player::below_view`].
  pub fn below_view_by(
    &self,
    mouth: usize,
    making: Making,
  ) -> Result<Option<DungeonView>, GameError> {
    let Some(land) = self.obstacles.land() else {
      return Ok(None);
    };
    let Some(landmark) = self.world.manifest.landmarks.get(mouth) else {
      return Ok(None);
    };

    below_landmark_by(&self.world, land, &landmark.name, making)
  }

  /// Takes the avatar down into a level already built, standing where someone coming down
  /// the way in stands.
  pub fn enter_below_with(&mut self, view: DungeonView, mouth: usize) {
    let outside = (self.avatar.x, self.avatar.y, self.avatar.heading);

    self.below = Some(Below::new(view, mouth, outside));
    // A frame of no length puts the camera where the level's own walls hold it, without
    // moving the avatar.
    let _ = self.step(0.0, &AvatarInput::default(), &Look::default());
  }

  /// Brings the avatar back out of the dungeon it is down in, to the mouth it went down
  /// by, a step in front of it and facing away from it.
  pub fn leave_below(&mut self) {
    let Some(below) = self.below.take() else {
      return;
    };
    let Some(landmark) = self.world.manifest.landmarks.get(below.mouth) else {
      return;
    };
    let tile = self.world.manifest.tile_size_meters;
    let (x, y, heading) = below.outside();

    // Back where it stood, a step out of the mouth and facing away from it: the way the
    // browser version puts the avatar back outside a door it came out of.
    let (dx, dy) = (x - landmark.x, y - landmark.y);
    let away = dx.hypot(dy);

    // A step out of the mouth, away from its middle; and where the avatar stood on the
    // middle itself, a step south, as the browser version steps out of a door.
    let (out_x, out_y) = if away > 0.0 {
      (dx / away, dy / away)
    } else {
      (0.0, 1.0)
    };

    self.avatar.x = x + out_x * BACK_FROM_MOUTH / tile;
    self.avatar.y = y + out_y * BACK_FROM_MOUTH / tile;
    self.avatar.heading = if away > 0.0 {
      out_x.atan2(out_y)
    } else {
      heading
    };

    self.avatar.speed = 0.0;
    self.avatar.flying = false;
    self.avatar.swimming = false;
    self.avatar.submerged = false;
    let Ok(sampler) = WorldSampler::new(&self.world) else {
      return;
    };
    let sea = Sea::of(&self.world.manifest, self.seconds(), self.tide());

    self.avatar.altitude =
      self
        .obstacles
        .ground()
        .ground_at(&sampler, &sea, self.avatar.x, self.avatar.y)
        * tile;
  }
}
