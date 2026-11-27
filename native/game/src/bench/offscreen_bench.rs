//! The bench with no window: unattended, at a size of its own.

use std::path::Path;
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use render::{
  FrameTimes, Gpu, GroundReadiness, OffscreenTarget, PanelCorner, PanelStyle, PassTime, PassTimer,
  SceneFrame, TextPanel, TimedPass,
};
use rules::day_clock::DayClock;
use rules::tide_height::tide_at;
use world::{World, WorldSampler};

use super::bench_pilot::BenchPilot;
use super::bench_record::BenchRecord;
use super::bench_route::BenchRoute;
use super::frame_line::FrameLine;
use super::frame_log::FrameLog;
use super::route_flight::FIXED_STEP_SECONDS;
use crate::frame_limit::FrameLimit;
use crate::frame_steps::FrameSteps;
use crate::frame_target::{Display, FrameTarget};
use crate::game_error::GameError;
use crate::gates::GateSight;
use crate::grass_focus::grass_focus;
use crate::hud::PICTURE_SCALE;
use crate::land::{MoverTurns, land_solids, new_scene, shared_land};
use crate::life::{LifeMoment, LifeRun};
use crate::lights::RoomLights;
use crate::main_display::main_display_millihertz;
use crate::options::Options;
use crate::standpoint::Standpoint;
use crate::weather::{ChimneySmoke, HearthSmoke, WeatherRun, weather_ahead, weather_frame};

/// Size of the picture when `--size` is not given, in pixels: the native resolution of the
/// display this is built on (M3 Max MacBook Pro), the resolution the plan's 120 fps asks.
const DEFAULT_SIZE: (u32, u32) = (3456, 2234);

/// Nanoseconds in a millisecond, for a GPU pass time in the frame log.
const NANOSECONDS_PER_MILLISECOND: f64 = 1_000_000.0;

/// Milliseconds in a second, for the frame time shown in the overlay.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// Each part's GPU time for a frame's line in the log, in milliseconds, in the order of
/// `TimedPass::ALL`: `None` for a part that did not run or was not recorded, and for every
/// part when the GPU cannot time passes.
fn gpu_milliseconds(times: Option<&FrameTimes>) -> Vec<Option<f64>> {
  TimedPass::ALL
    .into_iter()
    .map(|pass| match times.map(|times| times.of(pass)) {
      Some(PassTime::Nanoseconds(nanoseconds)) => Some(nanoseconds / NANOSECONDS_PER_MILLISECOND),
      Some(PassTime::NotRecorded | PassTime::NotRun) | None => None,
    })
    .collect()
}

/// Follows the route at `route_path` with no window and prints the frame times.
///
/// Each frame is prepared, drawn and waited for before the next begins, so the whole-frame
/// time is the CPU work plus the GPU's, end to end, with nothing overlapping. A window
/// overlaps the two, so this is the stricter measure. The first view, which waits for every
/// chunk in sight, is done before timing starts and reported on its own; after it the
/// ground streams in from the builder's threads as it does in the window. With
/// `part_by_part` each part of every frame is handed to the GPU alone and waited for, so the
/// report gives what each part costs by itself (`--pass-costs`); the frames are then slower
/// than ordinary ones.
///
/// # Errors
///
/// [`GameError::World`], [`GameError::Rules`], [`GameError::ReadRoute`],
/// [`GameError::Route`] or [`GameError::Render`].
pub fn offscreen_bench(
  options: &Options,
  route_path: &Path,
  part_by_part: bool,
) -> Result<(), GameError> {
  let world = Arc::new(World::load(&options.world)?);
  let manifest = &world.manifest;
  let (map_width, map_depth) = (
    f64::from(manifest.width_tiles) * manifest.tile_size_meters,
    f64::from(manifest.height_tiles) * manifest.tile_size_meters,
  );
  let most_frames = options.frames.map_or(u64::MAX, u64::from);
  // The hour stands still, so every run of a route draws the same frames.
  let clock = DayClock::at_hour(options.hour);
  let (width, height) = options.size.unwrap_or(DEFAULT_SIZE);
  let gpu = Gpu::offscreen()?;
  let target = OffscreenTarget::new(&gpu, width, height)?;
  let aspect = target.shape().aspect();
  // One land for the picture and for a walk: what is drawn is what stops the avatar.
  let land = shared_land(&world, &options.land);
  let solids = land_solids(&world, land.as_ref());
  let sampler = WorldSampler::new(&world)?;
  let mut life = LifeRun::new(&world, &sampler, land.clone(), solids.clone());
  let mut pilot = BenchPilot::new(
    BenchRoute::load(route_path)?,
    Arc::clone(&world),
    solids,
    target.shape().aspect(),
    tide_at(clock.hour),
  )?;
  // The gates at the waystones open by the hour, which a bench holds still.
  pilot.keep_time(clock);

  let mut movers = MoverTurns::new(land.clone());
  let mut gates = GateSight::new(&world, land.clone());
  let mut smoke = ChimneySmoke::new(land.clone());
  let mut hearths = HearthSmoke::new(land.clone());
  let mut lights = RoomLights::new(land.clone());
  let mut scene = new_scene(&gpu, &world, target.shape(), &options.land, land)?;
  life.add_models(&gpu, &mut scene)?;
  // With no window there is no monitor of its own: the main display's rate, unless one is
  // asked. The display is only asked when its answer would be used.
  let target_rate = FrameTarget::choose(
    options.target_hertz,
    options
      .target_hertz
      .is_none()
      .then(main_display_millihertz)
      .flatten(),
    Display::Main,
  );
  let mut governor = options.land.detail.governor(false);
  let mut least_detail = f64::INFINITY;
  let mut timer = PassTimer::new(&gpu);
  let mut record = BenchRecord::default();
  let mut shown = String::new();
  let mut log = match &options.frame_log {
    Some(path) => Some(FrameLog::create(
      path,
      &TimedPass::ALL.map(TimedPass::name),
    )?),
    None => None,
  };

  println!("bench: {} on {}", route_path.display(), gpu.describe());

  // A copy of the pilot gives the starting view without moving the pilot itself.
  let first_view = Instant::now();
  // The weather as `--weather` and its companions leave it where the route begins, each
  // frame then moving it on by the route's fixed step.
  let mut weather = match pilot.clone().next_frame()? {
    Some(mut frame) => {
      frame.camera.wrap_into(map_width, map_depth);

      WeatherRun::new(&options.weather, &Standpoint::of(&world, &frame, aspect)?)
    }
    None => return Ok(()),
  };
  let first = match pilot.clone().next_frame()? {
    Some(mut frame) => {
      frame.camera.wrap_into(map_width, map_depth);
      weather_ahead(
        &world,
        &clock,
        &frame,
        aspect,
        options.weather.seconds,
        &mut weather,
      )?;

      let air = weather_frame(
        &world,
        &clock,
        &frame,
        aspect,
        0.0,
        &mut weather,
        (&mut smoke, &mut hearths),
      )?;
      lights.step(
        &frame.camera,
        (clock.hour, frame.water.seconds),
        air.daylight.day,
        weather.now().conditions.sun,
      )?;
      let mut loose = movers.loose(&gpu, &mut scene, &frame.camera, frame.water.seconds, &air)?;
      let ovals = gates.frame(&world, &clock, &frame)?;

      let moment = LifeMoment::of(&world, 0.0, &clock, &frame, &weather.now(), &air)?;
      let lamps = life.frame(&moment, &mut loose, lights.lamps())?;
      scene.prepare(
        &gpu,
        &SceneFrame {
          camera: &frame.camera,
          air: &air,
          water: &frame.water.drawn(weather.surface()),
          weather: &weather.scene(&air, &frame.camera, manifest, smoke.scene(hearths.puffs())),
          figure: frame.figure.as_ref(),
          life: life.living(),
          loose: &loose,
          gates: &ovals,
          dark: frame.gate.dark,
          grass: grass_focus(&world, &options.land, &frame)?,
          ground: GroundReadiness::WholeView,
          lamps: &lamps,
          rooms: lights.rooms(),
        },
      )?
    }
    None => return Ok(()),
  };

  target.draw(&gpu, &scene, None)?;
  gpu.wait()?;
  // The GPU stood idle while the ground was built and has just been handed all of it: the
  // next few drawings run slow, and are done here so that the first timed frame is an
  // ordinary one.
  target.warm_up(&gpu, &scene)?;
  println!(
    "first view: {} chunks built and the GPU brought up to speed in {:.1} ms (not part of the \
     figures below)",
    first.chunks_built,
    first_view.elapsed().as_secs_f64() * MILLISECONDS_PER_SECOND
  );

  let run_began = Instant::now();

  for index in 0..most_frames {
    let start = Instant::now();
    let mut steps = FrameSteps::from(start);
    // A clock set before 1970 has no such time; the log then says 0.
    let began_unix_milliseconds = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0.0, |since| since.as_secs_f64() * MILLISECONDS_PER_SECOND);
    let Some(mut frame) = pilot.next_frame()? else {
      break;
    };

    frame.camera.wrap_into(map_width, map_depth);
    steps.end("route");
    // The overlay is drawn as it is in the window, showing the frame before's time.
    scene.show_text(
      &gpu,
      &[TextPanel {
        lines: vec![shown.clone()],
        corner: PanelCorner::TopLeft,
        style: PanelStyle::Readout,
      }],
      PICTURE_SCALE,
    );

    let air = weather_frame(
      &world,
      &clock,
      &frame,
      aspect,
      FIXED_STEP_SECONDS,
      &mut weather,
      (&mut smoke, &mut hearths),
    )?;
    steps.end("weather");
    lights.step(
      &frame.camera,
      (clock.hour, frame.water.seconds),
      air.daylight.day,
      weather.now().conditions.sun,
    )?;
    steps.end("lights");
    let mut loose = movers.loose(&gpu, &mut scene, &frame.camera, frame.water.seconds, &air)?;
    steps.end("movers");
    let moment = LifeMoment::of(
      &world,
      FIXED_STEP_SECONDS,
      &clock,
      &frame,
      &weather.now(),
      &air,
    )?;
    let lamps = life.frame(&moment, &mut loose, lights.lamps())?;

    steps.end("life");
    let ovals = gates.frame(&world, &clock, &frame)?;
    steps.end("gates");
    let report = scene.prepare(
      &gpu,
      &SceneFrame {
        camera: &frame.camera,
        air: &air,
        water: &frame.water.drawn(weather.surface()),
        weather: &weather.scene(&air, &frame.camera, manifest, smoke.scene(hearths.puffs())),
        figure: frame.figure.as_ref(),
        life: life.living(),
        loose: &loose,
        gates: &ovals,
        dark: frame.gate.dark,
        grass: grass_focus(&world, &options.land, &frame)?,
        ground: GroundReadiness::AsItComes,
        lamps: &lamps,
        rooms: lights.rooms(),
      },
    )?;

    steps.end("prepare");

    if part_by_part {
      target.draw_part_by_part(&gpu, &scene, timer.as_mut())?;
    } else {
      target.draw(&gpu, &scene, timer.as_mut())?;
    }

    steps.end("submit");
    let cpu_seconds = start.elapsed().as_secs_f64();

    gpu.wait()?;
    steps.end("gpu wait");

    if steps.is_long() {
      eprintln!("{}", steps.line(index, &report));
    }

    let whole_seconds = start.elapsed().as_secs_f64();

    // With `--detail auto` the detail is steered as the window steers it, by this frame's
    // work against the target, a fixed step of the route's clock apart.
    if let Some(governor) = governor.as_mut() {
      scene.set_detail(governor.frame(
        whole_seconds * MILLISECONDS_PER_SECOND,
        &target_rate.budget,
        FIXED_STEP_SECONDS,
      ));
      least_detail = least_detail.min(governor.detail());
    }

    // Reading the pass time back is the bench's own work, so it is outside both timings.
    let times = match timer.as_mut() {
      Some(timer) => timer.collect_blocking(&gpu)?,
      None => Vec::new(),
    };

    record.passes(&times);
    // So is reading back what culling left, after the frame was timed.
    record.kept(scene.kept_after_culling(&gpu)?);
    record.frame(cpu_seconds, report);
    record.whole_frame(whole_seconds);

    if let Some(log) = log.as_mut() {
      log.frame(&FrameLine {
        index,
        began_unix_milliseconds,
        began_milliseconds: start.duration_since(run_began).as_secs_f64() * MILLISECONDS_PER_SECOND,
        cpu_milliseconds: cpu_seconds * MILLISECONDS_PER_SECOND,
        whole_milliseconds: whole_seconds * MILLISECONDS_PER_SECOND,
        gpu_milliseconds: gpu_milliseconds(times.first()),
        gpu_span_milliseconds: times
          .first()
          .and_then(FrameTimes::span)
          .map(|(began, ended)| {
            (
              began / NANOSECONDS_PER_MILLISECOND,
              ended / NANOSECONDS_PER_MILLISECOND,
            )
          }),
        report,
      })?;
    }
    shown = format!("frame    {:.2} ms", whole_seconds * MILLISECONDS_PER_SECOND);
  }

  println!(
    "{} frames at {width}x{height}, no window: {}",
    record.frames(),
    pilot.summary()
  );

  println!("{}", weather.describe());

  if let Some(timer) = &timer {
    record.timer(timer.untimed_frames(), timer.most_frames_at_once());
  }

  print!(
    "{}",
    record.report(
      "the CPU work and then the wait until the GPU has finished the frame",
      &target_rate,
      FrameLimit::Work,
    )
  );

  if let Some(governor) = governor {
    println!(
      "detail steered by frame time: {:.2} at the end, {:.2} at its least",
      governor.detail(),
      least_detail
    );
  }

  if let Some(log) = log {
    log.finish()?;
  }

  if timer.is_none() {
    println!("this GPU cannot time passes, so the gpu rows are empty");
  }

  Ok(())
}
