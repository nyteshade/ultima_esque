//! `--screenshot`: one frame with no window, written as a PNG or handed back as pixels.

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use render::{Gpu, GroundReadiness, Living, LooseThing, OffscreenTarget, SceneFrame, SceneReport};
use rules::day_clock::DayClock;
use rules::tide_height::tide_at;
use world::rng::Mulberry32;
use world::{World, WorldSampler};

use crate::bench::{BenchFrame, FrameWater};
use crate::game_error::GameError;
use crate::gates::{GateFrame, GateSight};
use crate::grass_focus::grass_focus;
use crate::hud::{GameHud, HudFacts, PICTURE_SCALE};
use crate::land::{
  MoverTurns, at_landmark, land_solids, list_landmarks, model_view, new_scene, shared_land,
};
use crate::life::{LifeMoment, LifeRun, below_landmark};
use crate::lights::RoomLights;
use crate::options::{Options, ViewKind};
use crate::picture::Picture;
use crate::player::{pose_for_picture, start_player};
use crate::sound::inside_building;
use crate::standpoint::Standpoint;
use crate::starting_camera::starting_camera;
use crate::weather::{
  ChimneySmoke, HearthSmoke, WeatherRun, smoke_frame, weather_ahead, weather_frame,
};

/// Size of a screenshot when `--size` is not given, in pixels: full HD, large enough to judge
/// the ground by and small enough to read at a glance.
const DEFAULT_SIZE: (u32, u32) = (1920, 1080);

/// How long a frame of life lasts while the picture waits, in seconds, and how many such
/// frames pass before it is taken: twenty seconds of the world going about its business,
/// in tenths, enough for the townsfolk to set off and the travellers to take the roads.
const LIFE_STEP_SECONDS: f64 = 0.1;
/// See [`LIFE_STEP_SECONDS`].
const LIFE_AHEAD_STEPS: u32 = 200;

/// The seed of the numbers a dungeon's rats are handed as they scurry: any fixed number
/// serves, so the same picture comes every run.
const VERMIN_SEED: u32 = 0x7261_7473;

/// Milliseconds in a second, for the readout's frame time.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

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
  let mut located = at_landmark(options, &world)?;
  let (width, height) = located.size.unwrap_or(DEFAULT_SIZE);
  let gpu = Gpu::offscreen()?;
  let target = OffscreenTarget::new(&gpu, width, height)?;
  let aspect = target.shape().aspect();
  let alone = model_view(&located, &world)?;
  // One land for the picture and for the avatar: what is drawn is what stops it.
  let land = shared_land(&world, &located);
  let solids = land_solids(&world, land.as_ref());

  // `--inside KIND`: the avatar stands in the largest ground-floor room of the nearest
  // building of that kind, as `--render-sound` sets it down.
  if let Some(kind) = located.sound.inside {
    let (x, y) = located.at.unwrap_or((0.0, 0.0));
    let room = match &land {
      Some(land) => inside_building(land, kind, x, y)?,
      None => None,
    };

    located.at = Some(room.ok_or_else(|| {
      GameError::Argument(format!(
        "--inside {}: no such building near {x},{y} on the land (or the land is --bare)",
        kind.name()
      ))
    })?);
  }

  let options = &located;
  // How far open the doors the avatar has come up to stand.
  let mut doors = Vec::new();
  let tile = world.manifest.tile_size_meters;
  // The view, and what the readout says of whoever it follows: a camera standing still
  // where none is followed.
  let (view, facts) = match (&alone, options.view.unwrap_or(ViewKind::Fly)) {
    // A model looked at alone brings its own camera.
    (Some(alone), _) => (
      BenchFrame {
        camera: alone.camera,
        figure: None,
        follows: None,
        water: FrameWater::unmarked(0.0, tide_at(options.hour)),
        gate: GateFrame::default(),
      },
      HudFacts::of_camera(&alone.camera, 0.0, tile, aspect),
    ),
    (None, ViewKind::Fly) => {
      let camera = starting_camera(options, &world)?;

      (
        BenchFrame {
          camera,
          figure: None,
          follows: None,
          // The free camera's picture is of the first moment: the water has not yet moved.
          water: FrameWater::unmarked(0.0, tide_at(options.hour)),
          gate: GateFrame::default(),
        },
        HudFacts::of_camera(&camera, 0.0, tile, aspect),
      )
    }
    (None, ViewKind::Third | ViewKind::First) => {
      let mut player = start_player(options, &world, solids.clone(), aspect)?;

      pose_for_picture(&mut player, options)?;
      doors = player.doors_open();

      (
        BenchFrame {
          camera: player.camera(),
          figure: player.figure(),
          follows: Some(player.followed()),
          water: player.water(),
          gate: player.gate().clone(),
        },
        HudFacts::of_player(&player),
      )
    }
  };
  // `--below`: the first level under the landmark, seen from its way in.
  let mut below = match (&land, options.land.below, options.land.landmark.as_deref()) {
    (Some(land), true, Some(name)) => below_landmark(&world, land, name)?,
    _ => None,
  };
  let (view, facts) = match &below {
    Some(below) => (
      BenchFrame {
        camera: below.camera,
        figure: None,
        follows: None,
        water: FrameWater::unmarked(0.0, tide_at(options.hour)),
        gate: GateFrame::default(),
      },
      HudFacts::of_camera(&below.camera, 0.0, tile, aspect),
    ),
    None => (view, facts),
  };
  let clock = DayClock::at_hour(options.hour);
  // The weather as `--weather` and its companions leave it at the moment of the picture.
  let mut weather = WeatherRun::new(&options.weather, &Standpoint::of(&world, &view, aspect)?);
  let mut smoke = ChimneySmoke::new(land.clone());
  let mut hearths = HearthSmoke::new(land.clone());

  weather_ahead(
    &world,
    &clock,
    &view,
    aspect,
    options.weather.seconds,
    &mut weather,
  )?;

  let (air, _) = weather_frame(
    &world,
    &clock,
    &view,
    aspect,
    0.0,
    &mut weather,
    (&mut smoke, &mut hearths),
  )?;
  let mut lights = RoomLights::new(land.clone());

  lights.step(
    &view.camera,
    (options.hour, view.water.seconds),
    air.daylight.day,
    weather.now().conditions.sun,
  )?;
  let sampler = WorldSampler::new(&world)?;
  let mut life = LifeRun::new(&world, &sampler, land.clone(), solids);
  let moment = LifeMoment::of(
    &world,
    LIFE_STEP_SECONDS,
    &clock,
    &view,
    &weather.now(),
    &air,
  )?;

  // Life has been going on for a while before the picture is taken: the townsfolk are
  // out walking, the herds have wandered and the travellers are on the roads.
  let mut vermin = Vec::new();
  let mut draws = Mulberry32::new(VERMIN_SEED);

  for _ in 0..LIFE_AHEAD_STEPS {
    life.step(&moment)?;

    if let Some(below) = &mut below {
      vermin.clear();
      below
        .life
        .step(LIFE_STEP_SECONDS, &mut || draws.next_f64(), &mut vermin);
    }
  }

  // The rings fish, rain and ships leave on the water are drawn with the swimmer's.
  let mut view = view;

  view.water.rings.extend_from_slice(life.water_rings());

  let living: Vec<Living> = life.living().iter().chain(&vermin).cloned().collect();

  let mut movers = MoverTurns::new(land.clone());
  let ovals = GateSight::new(&world, land.clone()).frame(&world, &clock, &view)?;

  for (door, share) in doors {
    movers.open_door(door, share);
  }

  let mut scene = new_scene(&gpu, &world, target.shape(), &options.land, land)?;
  let mut loose: Vec<LooseThing> = alone.iter().map(|alone| alone.thing).collect();

  life.add_models(&gpu, &mut scene)?;
  loose.extend_from_slice(life.loose());

  if let Some(below) = &below {
    scene.add_model(&gpu, below.model.0, &below.model.1)?;
    loose.push(below.thing());
  }

  // The doors, sails and lamps of the land, as the window and a bench draw them.
  loose.extend(movers.loose(&gpu, &mut scene, &view.camera, view.water.seconds, &air)?);

  if let Some(alone) = &alone {
    scene.add_model(&gpu, alone.id, &alone.chain)?;
  }

  let water = view.water.drawn(weather.surface());
  // Under the ground only the level's own torches shine, in the one room the level is.
  let (lamps, rooms) = match &below {
    Some(below) => (below.lamps.clone(), vec![below.room]),
    None => (
      life.lamps(lights.lamps(), view.camera.place()),
      lights.rooms().to_vec(),
    ),
  };
  let grass = grass_focus(&world, &options.land, &view)?;
  // The frame, with the weather `$weather` draws: the same in every other part both times
  // it is prepared.
  macro_rules! frame_with {
    ($weather:expr) => {
      SceneFrame {
        camera: &view.camera,
        air: &air,
        water: &water,
        weather: $weather,
        figure: view.figure.as_ref(),
        life: &living,
        loose: &loose,
        gates: &ovals,
        dark: view.gate.dark,
        grass,
        ground: GroundReadiness::WholeView,
        lamps: &lamps,
        rooms: &rooms,
      }
    };
  }

  // Prepared once to build everything in view, the houses with it. The smoke is listed
  // only from the chimneys and hearths already built, which before this was none, so it
  // is sent up again now and the frame prepared again with it, or a picture would never
  // show a chimney smoking. The second preparing finds everything built and uploads
  // nothing new.
  scene.prepare(
    &gpu,
    &frame_with!(&weather.scene(
      &air,
      &view.camera,
      &world.manifest,
      smoke.scene(hearths.puffs()),
    )),
  )?;
  smoke_frame(
    &world,
    &clock,
    &view,
    &weather,
    &air,
    (&mut smoke, &mut hearths),
  )?;

  let scene_weather = weather.scene(
    &air,
    &view.camera,
    &world.manifest,
    smoke.scene(hearths.puffs()),
  );
  let frame = frame_with!(&scene_weather);
  let report = scene.prepare(&gpu, &frame)?;

  target.draw(&gpu, &scene, None)?;

  if options.hud {
    let mut hud = GameHud::new(&world, gpu.backend_name());
    // The readout's frame time is that of an ordinary frame of this view: prepared again
    // now that the ground is built and the GPU brought up to speed, drawn, and waited for,
    // as the bench with no window times its frames after its first view.
    target.warm_up(&gpu, &scene)?;

    let began = Instant::now();

    scene.prepare(
      &gpu,
      &SceneFrame {
        ground: GroundReadiness::AsItComes,
        ..frame
      },
    )?;
    target.draw(&gpu, &scene, None)?;
    gpu.wait()?;
    hud.write_now(
      &world,
      began.elapsed().as_secs_f64() * MILLISECONDS_PER_SECOND,
      &facts,
      weather.name(),
      options.hour,
      &[life.words(&moment, false), view.gate.notice.clone()].concat(),
    )?;
    scene.show_text(&gpu, &hud.panels(), PICTURE_SCALE);
    // Prepared again before it is drawn again, as every frame of the window is: drawn a
    // second time from the same preparing, the picture under the text was not the frame's.
    // Inside a building it showed the outside of a wall in place of the room.
    scene.prepare(&gpu, &frame)?;
    target.draw(&gpu, &scene, None)?;
  }

  println!("{}", weather.describe());
  println!("{}", life.describe(view.camera.place()));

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
