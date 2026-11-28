//! Everything the window program keeps between events.

use std::sync::Arc;
use std::time::Instant;

use render::{FrameTimes, PassTime};
use rules::day_clock::DayClock;
use winit::event_loop::ActiveEventLoop;
use world::World;

use crate::detail_governor::DetailGovernor;
use crate::frame_budget::FrameBudget;
use crate::frame_limit::FrameLimit;
use crate::frame_target::{Display, FrameTarget};
use crate::game_error::GameError;
use crate::land::Land;
use crate::life::{LifeMoment, LifeRun};
use crate::options::Options;
use crate::sound::GameSound;
use crate::window::app::use_key::Pending;
use crate::window::below_frame::BelowFrame;
use crate::window::frame_meter::FrameMeter;
use crate::window::mouse::MouseHold;
use crate::window::pilot::Pilot;
use crate::window::window_session::WindowSession;

/// Nanoseconds in a millisecond, for the GPU's frame time.
const NANOSECONDS_PER_MILLISECOND: f64 = 1_000_000.0;

/// Everything the window program keeps between events.
pub(in crate::window) struct App<'world> {
  /// What the command line asked for.
  pub(super) options: Options,
  /// The world being walked or flown over.
  pub(super) world: Arc<World>,
  /// What stands on its land: the one the avatar is stopped by, for the scene to draw.
  /// `None` on bare ground.
  pub(super) land: Option<Arc<Land>>,
  /// `None` until the event loop says windows can be created.
  pub(super) session: Option<WindowSession>,
  /// The time of day: it starts at the hour asked for and runs on, a day in 24 minutes.
  pub(super) clock: DayClock,
  /// Who moves the camera.
  pub(super) pilot: Pilot,
  /// Who has the mouse, the game or the desktop, and what each focus change, click and
  /// Escape does about it.
  pub(super) mouse: MouseHold,
  /// The frame time shown and logged.
  pub(super) meter: FrameMeter,
  /// The time a frame has: from `--target-hz`, or from the refresh rate of the monitor the
  /// window is on, read when the window opens, whenever it moves or changes size or scale,
  /// and once a second.
  pub(super) budget: FrameBudget,
  /// What the frame before this one did, for saying why a frame was late: its CPU time in
  /// milliseconds and how many chunks it uploaded.
  pub(super) last_work: (f64, u32),
  /// The target as last read, with where it came from; `None` until the window is open.
  /// It is printed when first read and whenever it changes.
  pub(super) target: Option<FrameTarget>,
  /// Steers how far off levels of detail are kept by how long frames take; `None` when
  /// the detail was fixed on the command line.
  pub(super) governor: Option<DetailGovernor>,
  /// The GPU time of the last whole frame whose times have arrived, in milliseconds.
  pub(super) last_gpu: Option<f64>,
  /// GPU times of whole frames that arrived since the last log line: their sum in
  /// nanoseconds, and how many.
  pub(super) gpu_passes: (f64, u32),
  /// When the last frame began. `None` before the first.
  pub(super) last_frame: Option<Instant>,
  /// When the last frame's own work ended: the time from then to the next frame's start
  /// was spent in the event loop.
  pub(super) frame_ended: Option<Instant>,
  /// How long the display took to hand over the last frame's picture to draw into, in
  /// milliseconds.
  pub(super) last_waited: f64,
  /// Frames that reached the screen.
  pub(super) frames: u32,
  /// Times a frame was due and the display gave nothing to draw into: the window was hidden
  /// or the surface had to be configured again.
  pub(super) skipped: u64,
  /// When the window opened. `None` before that.
  pub(super) opened: Option<Instant>,
  /// When the program started, for the clock a double tap is told by.
  pub(super) started: Instant,
  /// When to ask the display for a frame again after it gave none. `None` while frames flow.
  pub(super) retry_at: Option<Instant>,
  /// The first failure inside an event callback. winit's callbacks return nothing, so it
  /// waits here until the loop has stopped.
  pub(super) failure: Option<GameError>,
  /// The soundscape, played through the audio device, or silent.
  pub(super) sound: GameSound,
  /// Everything alive in the world.
  pub(super) life: LifeRun<'world>,
  /// What life was last told of a frame: what E speaks by. `None` before the first.
  pub(super) moment: Option<LifeMoment>,
  /// Whether E has been pressed since the last frame.
  pub(super) speak: bool,
  /// The dungeon level the avatar is down in, as the frame draws it: its model, its
  /// torches, its room and its vermin. `None` out in the world.
  pub(super) below: Option<BelowFrame>,
  /// A dungeon level being built on a worker thread, and the mouth it is under.
  pub(super) pending: Option<Pending>,
}

impl<'world> App<'world> {
  /// An app that has not yet opened its window. `land` is what stands on the world's land
  /// (`shared_land`), which the pilot's avatar is already stopped by, and `sound` what is
  /// heard.
  pub(in crate::window) fn new(
    options: Options,
    world: Arc<World>,
    land: Option<Arc<Land>>,
    pilot: Pilot,
    sound: GameSound,
    life: LifeRun<'world>,
  ) -> Self {
    Self {
      clock: DayClock::at_hour(options.hour),
      governor: options.land.detail.governor(true),
      options,
      world,
      land,
      session: None,
      // Only a player is at the mouse; a route is followed by itself.
      mouse: MouseHold::new(matches!(pilot, Pilot::Player(_))),
      pilot,
      meter: FrameMeter::default(),
      // Until the window is open there is no monitor to ask.
      budget: FrameBudget::built_in_panel(),
      last_work: (0.0, 0),
      target: None,
      last_gpu: None,
      gpu_passes: (0.0, 0),
      last_frame: None,
      frame_ended: None,
      last_waited: 0.0,
      frames: 0,
      skipped: 0,
      opened: None,
      started: Instant::now(),
      retry_at: None,
      failure: None,
      sound,
      life,
      moment: None,
      speak: false,
      below: None,
      pending: None,
    }
  }

  /// The outcome of the run, once the event loop has stopped.
  ///
  /// # Errors
  ///
  /// The first failure that happened inside an event callback.
  pub(in crate::window) fn into_result(self) -> Result<(), GameError> {
    self.failure.map_or(Ok(()), Err)
  }

  /// Remembers `error` (if it is the first) and stops the event loop.
  pub(super) fn fail(&mut self, event_loop: &ActiveEventLoop, error: GameError) {
    self.failure.get_or_insert(error);
    event_loop.exit();
  }

  /// Reads the time a frame has again: `--target-hz` if it was given, otherwise the refresh
  /// rate of the monitor the window is on now. Says so when it has changed.
  pub(super) fn read_budget(&mut self) {
    let Some(session) = self.session.as_ref() else {
      return;
    };
    let target = FrameTarget::choose(
      self.options.target_hertz,
      session
        .window
        .current_monitor()
        .and_then(|monitor| monitor.refresh_rate_millihertz()),
      Display::OfTheWindow,
    );
    let budget = target.budget;

    if Some(target) != self.target {
      println!("target: {}", target.describe());
    }

    self.target = Some(target);
    self.budget = budget;
  }

  /// Takes in GPU pass times that have arrived: into the bench's record when a route is being
  /// flown, and into the running total for the log.
  pub(super) fn take_passes(&mut self, times: &[FrameTimes]) {
    if let Pilot::Route { record, .. } = &mut self.pilot {
      record.passes(times);
    }

    for time in times {
      if let PassTime::Nanoseconds(nanoseconds) = time.whole() {
        self.last_gpu = Some(nanoseconds / NANOSECONDS_PER_MILLISECOND);
        self.gpu_passes.0 += nanoseconds;
        self.gpu_passes.1 += 1;
      }
    }
  }

  /// Ends the run: gathers the GPU pass times still on their way and, after a bench, prints
  /// its report.
  pub(super) fn finish(&mut self) -> Result<(), GameError> {
    self.sound.finish();

    let Some(session) = self.session.as_mut() else {
      return Ok(());
    };
    let times = match session.timer.as_mut() {
      Some(timer) => timer.collect_blocking(&session.gpu)?,
      None => Vec::new(),
    };
    // Read after the blocking collect above, when no frame is still on its way.
    let timer_use = session
      .timer
      .as_ref()
      .map(|timer| (timer.untimed_frames(), timer.most_frames_at_once()));
    let shown = session.surface.describe();

    self.take_passes(&times);
    println!(
      "{} frames shown; {} times the display gave nothing to draw into",
      self.frames, self.skipped
    );

    if let Pilot::Route { pilot, record } = &mut self.pilot {
      if let Some((untimed, most_at_once)) = timer_use {
        record.timer(untimed, most_at_once);
      }

      println!(
        "bench in the window: {} frames on {shown}, vsync {}: {}",
        record.frames(),
        if self.options.vsync { "on" } else { "off" },
        pilot.summary()
      );
      print!(
        "{}",
        record.report(
          "the time from one frame's start to the next, which vsync holds at the display's rate",
          &self.target.unwrap_or_else(|| {
            FrameTarget::choose(self.options.target_hertz, None, Display::OfTheWindow)
          }),
          FrameLimit::Refresh,
        )
      );
    }

    Ok(())
  }
}
