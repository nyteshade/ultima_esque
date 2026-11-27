//! Drawing one frame in the window.

use rules::tide_height::tide_at;
use std::time::Instant;

use render::{GroundReadiness, SceneFrame};

use super::app::App;
use crate::bench::FIXED_STEP_SECONDS;
use crate::day_passes::day_passes;
use crate::frame_steps::{FrameSteps, LOGGED_FROM_MILLISECONDS};
use crate::game_error::GameError;
use crate::grass_focus::grass_focus;
use crate::life::LifeMoment;
use crate::standpoint::Standpoint;
use crate::weather::{WeatherRun, weather_ahead, weather_frame};
use crate::window::pilot::Pilot;

/// Milliseconds in a second, for the frame times in the log.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// Nanoseconds in a millisecond, for the GPU pass time in the log.
const NANOSECONDS_PER_MILLISECOND: f64 = 1_000_000.0;

/// The share of its time a frame is taken to fill when nothing measures it and it did not
/// miss its refresh: between the governor's two lines, so the detail neither rises on no
/// evidence nor falls.
const UNMEASURED_LOAD: f64 =
  (crate::DetailGovernor::FULL_FROM + crate::DetailGovernor::ROOM_UNDER) / 2.0;

/// How one due frame went.
pub(super) enum FrameOutcome {
  /// A frame was drawn and handed to the display.
  Shown,
  /// The display gave nothing to draw into: the window is hidden, or the surface had to be
  /// configured again.
  Skipped,
  /// The run is over: a route has been flown to its end, or `--frames` frames have been shown.
  Finished,
}

impl App<'_> {
  /// Draws and presents one frame, if the display has one to draw into.
  pub(super) fn frame(&mut self) -> Result<FrameOutcome, GameError> {
    let mut reread_budget = self.frames == 0;
    let Some(session) = self.session.as_mut() else {
      return Ok(FrameOutcome::Skipped);
    };
    let start = Instant::now();
    let between = self.frame_ended.map_or(0.0, |ended| {
      start.duration_since(ended).as_secs_f64() * MILLISECONDS_PER_SECOND
    });
    let mut steps = FrameSteps::from(start);
    // How long the display took to hand over the last frame's picture to draw into: with
    // vsync, the rest of the refresh; longer when the system itself was late. The wait
    // comes at the end of a frame, once the frame's work is handed to the GPU.
    let waited = self.last_waited;
    let since_last = self
      .last_frame
      .map(|last| start.duration_since(last).as_secs_f64());
    let manifest = &self.world.manifest;

    self.last_frame = Some(start);

    // A route's frames are a fixed step apart and its hour stands still, so that every run
    // draws the same frames; otherwise the day runs on with the clock on the wall.
    if !matches!(self.pilot, Pilot::Route { .. }) {
      day_passes(&mut self.clock, since_last.unwrap_or(0.0));
    }

    // The gates at the waystones open by the hour and the day.
    self.pilot.keep_time(self.clock);

    steps.end("day and gates");

    let Some(mut view) = self
      .pilot
      .frame(since_last.unwrap_or(0.0), tide_at(self.clock.hour))?
    else {
      return Ok(FrameOutcome::Finished);
    };

    steps.end("walk and camera");

    view.camera.wrap_into(
      f64::from(manifest.width_tiles) * manifest.tile_size_meters,
      f64::from(manifest.height_tiles) * manifest.tile_size_meters,
    );

    let budget = self.budget;

    steps.end("view");

    // A frame that missed its refresh is said as it happens, with what the frame before it
    // did: the wait for it is what made this one late.
    if let Some(seconds) = since_last
      && budget.missed_refresh(seconds * MILLISECONDS_PER_SECOND)
    {
      println!(
        "frame {} missed its refresh: {:.2} ms against {:.2} ms, {waited:.2} ms of it waiting \
         for the display to hand over the frame; the frame before took {:.2} ms of CPU and \
         uploaded {} chunks",
        self.frames,
        seconds * MILLISECONDS_PER_SECOND,
        budget.milliseconds(),
        self.last_work.0,
        self.last_work.1
      );
    }

    // Whether the text on screen changed this frame and must be shown again.
    let mut text_changed = false;

    if let Some(summary) = since_last.and_then(|seconds| self.meter.frame(seconds, &budget)) {
      let (gpu_total, gpu_count) = std::mem::take(&mut self.gpu_passes);

      session.hud.set_steadiness(summary.overlay_line());
      text_changed = true;
      // The window may have been moved to another monitor, or the display's mode changed,
      // with no event to say so: asked again for the second that follows.
      reread_budget = true;
      println!(
        "{}; gpu frame {}",
        summary.log_line(),
        if gpu_count > 0 {
          format!(
            "{:.2} ms mean",
            gpu_total / f64::from(gpu_count) / NANOSECONDS_PER_MILLISECOND
          )
        } else {
          "not timed".to_owned()
        }
      );
    }

    // The very first frame waits for the ground, so the window opens on a whole view; after
    // that the ground streams in from the builder's threads and no frame waits.
    let ground = if self.frames == 0 {
      GroundReadiness::WholeView
    } else {
      GroundReadiness::AsItComes
    };
    let aspect = session.surface.shape().aspect();
    // The weather settles where the first frame is seen from, and runs on with the clock on
    // the wall, or by the route's fixed step.
    let weather = match session.weather.as_mut() {
      Some(weather) => weather,
      None => {
        let mut weather = WeatherRun::new(
          &self.options.weather,
          &Standpoint::of(&self.world, &view, aspect)?,
        );

        weather_ahead(
          &self.world,
          &self.clock,
          &view,
          aspect,
          self.options.weather.seconds,
          &mut weather,
        )?;
        session.weather.insert(weather)
      }
    };
    let weather_step = if matches!(self.pilot, Pilot::Route { .. }) {
      FIXED_STEP_SECONDS
    } else {
      since_last.unwrap_or(0.0)
    };
    let air = weather_frame(
      &self.world,
      &self.clock,
      &view,
      aspect,
      weather_step,
      weather,
      (&mut session.smoke, &mut session.hearths),
    )?;
    session.lights.step(
      &view.camera,
      (self.clock.hour, view.water.seconds),
      air.daylight.day,
      weather.now().conditions.sun,
    )?;
    steps.end("weather and lights");

    let moment = LifeMoment::of(
      &self.world,
      weather_step,
      &self.clock,
      &view,
      &weather.now(),
      &air,
    )?;
    let flying = self.pilot.flying();

    self.life.step(&moment)?;

    if std::mem::take(&mut self.speak) {
      self.life.speak(&moment, flying);
    }

    let words = [self.life.words(&moment, flying), view.gate.notice.clone()].concat();

    self.life.add_models(&session.gpu, &mut session.scene)?;
    self.moment = Some(moment);
    steps.end("life");
    // The readout is rewritten five times a second, as the browser version's is.
    if let Some(seconds) = since_last {
      text_changed |= session.hud.frame(
        &self.world,
        seconds * MILLISECONDS_PER_SECOND,
        &self
          .pilot
          .hud_facts(&view, manifest.tile_size_meters, aspect),
        weather.name(),
        self.clock.hour,
        &words,
      )?;
    }

    // Field by field, as `WindowSession::show_hud` does, while the weather is borrowed.
    if text_changed {
      session.scene.show_text(
        &session.gpu,
        &session.hud.panels(),
        session.window.scale_factor(),
      );
    }

    // The sound hears from where the picture is seen: under the sea when the camera is.
    let hearer = self
      .pilot
      .hearer(&view, manifest.tile_size_meters, air.under_sea);

    self.sound.frame(
      since_last.unwrap_or(0.0),
      &self.world,
      &self.clock,
      &hearer,
      &weather.now(),
      weather.thunder(),
    )?;
    steps.end("text and sound");
    // The doors the avatar has come up to stand as far open as they stop it.
    for (door, share) in self.pilot.doors_open() {
      session.movers.open_door(door, share);
    }

    let mut loose = session.movers.loose(
      &session.gpu,
      &mut session.scene,
      &view.camera,
      view.water.seconds,
      &air,
    )?;

    loose.extend_from_slice(self.life.loose());

    let lamps = self.life.lamps(session.lights.lamps(), view.camera.place());
    let gates = session.gates.frame(&self.world, &self.clock, &view)?;
    steps.end("movers and gates");
    let report = session.scene.prepare(
      &session.gpu,
      &SceneFrame {
        camera: &view.camera,
        air: &air,
        water: &view.water.drawn(weather.surface()),
        weather: &weather.scene(
          &air,
          &view.camera,
          manifest,
          session.smoke.scene(session.hearths.puffs()),
        ),
        figure: view.figure.as_ref(),
        life: self.life.living(),
        loose: &loose,
        gates: &gates,
        dark: view.gate.dark,
        grass: grass_focus(&self.world, &self.options.land, &view)?,
        ground,
        lamps: &lamps,
        rooms: session.lights.rooms(),
      },
    )?;
    steps.end("prepare");
    let window = &session.window;

    // The first view: the GPU stood idle while the ground was built and has just been
    // handed all of it. It is drawn until the GPU is up to speed before it is shown, so
    // that the frames a player sees move are ordinary ones (`warm`).
    let shown = session.surface.draw_and_present(
      &session.gpu,
      &session.scene,
      session.timer.as_mut(),
      self.frames == 0,
      || window.pre_present_notify(),
    )?;
    let waited_now = shown.map_or(0.0, |waited| waited.as_secs_f64());

    steps.end("draw, wait for the display and present");
    self.last_waited = waited_now * MILLISECONDS_PER_SECOND;

    let Some(_) = shown else {
      self.skipped += 1;
      self.frame_ended = Some(Instant::now());

      return Ok(FrameOutcome::Skipped);
    };
    // The frame's own work, without the wait for the display.
    let cpu_seconds = start.elapsed().as_secs_f64() - waited_now;

    self.last_work = (cpu_seconds * MILLISECONDS_PER_SECOND, report.chunks_built);

    // The detail for the next frame, from this frame's work: the CPU's, and the GPU's as
    // last measured (its times arrive a few frames late). Where the GPU cannot time
    // passes, only a missed refresh says a frame was over.
    if let (Some(governor), Some(seconds)) = (self.governor.as_mut(), since_last) {
      let work = match self.last_gpu {
        Some(gpu) => gpu + self.last_work.0,
        None if budget.missed_refresh(seconds * MILLISECONDS_PER_SECOND) => {
          seconds * MILLISECONDS_PER_SECOND
        }
        None => budget.milliseconds() * UNMEASURED_LOAD,
      };

      session
        .scene
        .set_detail(governor.frame(work, &budget, seconds));
    }
    session.gpu.poll()?;

    let times = match session.timer.as_mut() {
      Some(timer) => timer.collect(&session.gpu)?,
      None => Vec::new(),
    };

    if let Pilot::Route { record, .. } = &mut self.pilot {
      record.frame(cpu_seconds, report);

      if let Some(seconds) = since_last {
        record.whole_frame(seconds);
      }
    }

    if reread_budget {
      self.read_budget();
    }

    // The first frame took as long as building the whole first view did. That is the wait
    // before the picture, not a frame of it: time is counted from when it was shown, so the
    // first frame that moves is an ordinary one to the meter, the clock and the avatar.
    if self.frames == 0 {
      self.last_frame = Some(Instant::now());
    }

    self.take_passes(&times);
    steps.end("after");

    // A long frame is logged step by step, with the time the event loop took before it.
    if steps.is_long() || between >= LOGGED_FROM_MILLISECONDS {
      eprintln!(
        "{}; {between:.1} ms in the event loop before it",
        steps.line_with_life(u64::from(self.frames), &report, Some(&self.life.times()))
      );
    }

    self.frame_ended = Some(Instant::now());
    self.frames += 1;

    if self
      .options
      .frames
      .is_some_and(|limit| self.frames >= limit)
    {
      return Ok(FrameOutcome::Finished);
    }

    Ok(FrameOutcome::Shown)
  }
}
