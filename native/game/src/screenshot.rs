//! `--screenshot`: one frame with no window, written as a PNG or handed back as pixels.

use std::path::Path;
use std::sync::Arc;

use render::{Gpu, GroundReadiness, LooseThing, OffscreenTarget, SceneFrame, SceneReport};
use rules::day_clock::DayClock;
use rules::tide_height::tide_at;
use world::World;

use crate::bench::{BenchFrame, FrameWater};
use crate::game_error::GameError;
use crate::gates::{GateFrame, GateSight};
use crate::grass_focus::grass_focus;
use crate::land::{
  MoverTurns, at_landmark, land_solids, list_landmarks, model_view, new_scene, shared_land,
};
use crate::options::{Options, ViewKind};
use crate::picture::Picture;
use crate::player::{pose_for_picture, start_player};
use crate::standpoint::Standpoint;
use crate::starting_camera::starting_camera;
use crate::weather::{ChimneySmoke, WeatherRun, weather_ahead, weather_frame};

/// Size of a screenshot when `--size` is not given, in pixels: full HD, large enough to judge
/// the ground by and small enough to read at a glance.
const DEFAULT_SIZE: (u32, u32) = (1920, 1080);

/// What [`picture`] hands back: the GPU and the target the frame was drawn into, and what
/// drawing it took.
struct Drawn {
  /// The device the frame was drawn on.
  gpu: Gpu,
  /// What it was drawn into.
  target: OffscreenTarget,
  /// What preparing the frame built and chose.
  report: SceneReport,
}

/// Draws the view the options describe with no window. With `--view third` or `first` the
/// avatar is set down, let stand, and walked and dived as `--walk` and `--dive` say first;
/// the water has then been moving for as long as that took. The picture waits for every
/// chunk of ground in view, so the same options always give the same picture.
fn draw(options: &Options) -> Result<Drawn, GameError> {
  let world = Arc::new(World::load(&options.world)?);
  // `--landmark NAME` is `--at` and `--yaw` worked out from the world.
  let located = at_landmark(options, &world)?;
  let options = &located;
  let (width, height) = options.size.unwrap_or(DEFAULT_SIZE);
  let gpu = Gpu::offscreen()?;
  let target = OffscreenTarget::new(&gpu, width, height)?;
  let aspect = target.shape().aspect();
  let alone = model_view(options, &world)?;
  // One land for the picture and for the avatar: what is drawn is what stops it.
  let land = shared_land(&world, &options.land);
  // How far open the doors the avatar has come up to stand.
  let mut doors = Vec::new();
  let view = match (&alone, options.view.unwrap_or(ViewKind::Fly)) {
    // A model looked at alone brings its own camera.
    (Some(alone), _) => BenchFrame {
      camera: alone.camera,
      figure: None,
      follows: None,
      water: FrameWater::unmarked(0.0, tide_at(options.hour)),
      gate: GateFrame::default(),
    },
    (None, ViewKind::Fly) => BenchFrame {
      camera: starting_camera(options, &world)?,
      figure: None,
      follows: None,
      // The free camera's picture is of the first moment: the water has not yet moved.
      water: FrameWater::unmarked(0.0, tide_at(options.hour)),
      gate: GateFrame::default(),
    },
    (None, ViewKind::Third | ViewKind::First) => {
      let mut player = start_player(options, &world, land_solids(&world, land.as_ref()), aspect)?;

      pose_for_picture(&mut player, options)?;
      doors = player.doors_open();

      BenchFrame {
        camera: player.camera(),
        figure: player.figure(),
        follows: Some(player.followed()),
        water: player.water(),
        gate: player.gate().clone(),
      }
    }
  };
  let clock = DayClock::at_hour(options.hour);
  // The weather as `--weather` and its companions leave it at the moment of the picture.
  let mut weather = WeatherRun::new(&options.weather, &Standpoint::of(&world, &view, aspect)?);
  let mut smoke = ChimneySmoke::new(land.clone());

  weather_ahead(
    &world,
    &clock,
    &view,
    aspect,
    options.weather.seconds,
    &mut weather,
  )?;

  let air = weather_frame(&world, &clock, &view, aspect, 0.0, &mut weather, &mut smoke)?;
  let mut movers = MoverTurns::new(land.clone());
  let ovals = GateSight::new(&world, land.clone()).frame(&world, &clock, &view)?;

  for (door, share) in doors {
    movers.open_door(door, share);
  }

  let mut scene = new_scene(&gpu, &world, target.shape(), &options.land, land)?;
  let mut loose: Vec<LooseThing> = alone.iter().map(|alone| alone.thing).collect();

  // The doors, sails and lamps of the land, as the window and a bench draw them.
  loose.extend(movers.loose(&gpu, &mut scene, &view.camera, view.water.seconds, &air)?);

  if let Some(alone) = &alone {
    scene.add_model(&gpu, alone.id, &alone.chain)?;
  }

  let report = scene.prepare(
    &gpu,
    &SceneFrame {
      camera: &view.camera,
      air: &air,
      water: &view.water.drawn(weather.surface()),
      weather: &weather.scene(&air, &view.camera, &world.manifest, smoke.scene()),
      figure: view.figure.as_ref(),
      loose: &loose,
      gates: &ovals,
      dark: view.gate.dark,
      grass: grass_focus(&world, &options.land, &view)?,
      ground: GroundReadiness::WholeView,
    },
  )?;

  target.draw(&gpu, &scene, None)?;
  println!("{}", weather.describe());

  Ok(Drawn {
    gpu,
    target,
    report,
  })
}

/// Draws the view the options describe and reads it back, as [`screenshot`] draws it before
/// writing it. No window is opened and nothing is written.
///
/// # Errors
///
/// As [`screenshot`].
pub fn picture(options: &Options) -> Result<Picture, GameError> {
  let drawn = draw(options)?;
  let shape = drawn.target.shape();

  Ok(Picture {
    width: shape.width,
    height: shape.height,
    pixels: drawn.target.read_pixels(&drawn.gpu)?,
  })
}

/// Draws the view the options describe and writes it as a PNG at `output`. No window is
/// opened. With `--view third` or `first` the avatar is set down, let stand, and walked and
/// dived as `--walk` and `--dive` say first; the water has then been moving for as long as
/// that took. The picture waits for every chunk of ground in view, so the same
/// options always give the same picture. Prints one line saying what was written.
///
/// # Errors
///
/// [`GameError::World`] if the world cannot be read, [`GameError::Rules`] if it cannot be
/// walked in, or [`GameError::Render`] if the GPU, the drawing or the file fails.
pub fn screenshot(options: &Options, output: &Path) -> Result<(), GameError> {
  // `--landmark list` prints the landmarks and draws nothing.
  if list_landmarks(options)? {
    return Ok(());
  }

  let Drawn {
    gpu,
    target,
    report,
  } = draw(options)?;
  let shape = target.shape();

  target.save_png(&gpu, output)?;
  println!(
    "wrote {} ({}x{}): {} chunks built, {} drawn and {} into the shadow maps; {} things \
     drawn and {} into the shadow maps; {} clumps of grass, flowers and crops in {} \
     triangles; {} triangles in the picture and {} of things in the shadow maps, in {} draw \
     calls; on {}",
    output.display(),
    shape.width,
    shape.height,
    report.chunks_built,
    report.chunks_drawn,
    report.shadow_chunks_drawn,
    report.things_drawn,
    report.shadow_things_drawn,
    report.grass_clumps_drawn,
    report.grass_triangles_drawn,
    report.triangles_drawn,
    report.shadow_triangles_drawn,
    report.draw_calls,
    gpu.describe()
  );

  Ok(())
}
