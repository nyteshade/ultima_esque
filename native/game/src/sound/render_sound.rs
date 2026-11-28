//! `--render-sound`: the sound of a place, hour and weather, with no device, as a WAV file.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rules::Look;
use rules::audio::{Layer, SoundScene, gust_swing, layer_levels, sea_swell};
use rules::avatar::AvatarInput;
use rules::day_clock::DayClock;
use sound::{Measurement, Mixer, Soundscape, write_wav};
use world::World;
use world::rng::Mulberry32;

use super::game_sound::SOUND_SEED;
use super::hearer::Hearer;
use super::inside_building::inside_building;
use super::sound_report::SoundReport;
use crate::bench::{BenchFrame, FIXED_STEP_SECONDS};
use crate::game_error::GameError;
use crate::land::{at_landmark, land_solids, shared_land};
use crate::player::{DIVE, Player, pose_for_picture, start_player};
use crate::standpoint::Standpoint;
use crate::weather::{ChimneySmoke, HearthSmoke, WeatherRun, weather_ahead, weather_frame};

/// Samples a second the file is written at: the rate of most audio devices today, and
/// cpal's own first choice.
const RENDER_RATE: u32 = 48_000;

/// How long the sound runs when `--seconds` is not given, in seconds: long enough for the
/// first call (`FIRST_CALL_SECONDS`) and several more, and for the weather's first strike
/// (`FIRST_WAIT`) and its thunder.
const DEFAULT_SECONDS: f64 = 12.0;

/// The shape of the picture the camera is placed for, width over height: the default
/// screenshot's 16:9. Only whether the camera is under the sea is read from it.
const ASPECT: f64 = 16.0 / 9.0;

/// When the layers have eased up from silence, in seconds: five of the rules'
/// `LAYER_EASE_SECONDS`, after which e^-5, under 1%, of the way is left. The browser's
/// layers start silent too; the steady level is measured from here.
const SETTLED_FROM: f64 = 2.0;

/// A share as a percentage.
const PERCENT: f64 = 100.0;

/// Runs the sound of the place, hour and weather the options ask for with no device for
/// `--seconds`, writes it to `output` as a 16-bit stereo WAV file at [`RENDER_RATE`], and
/// prints what was heard and how it measures. The same listener, rules and mixer as the
/// window's, stepped in fixed frames, so the same options give the same file.
///
/// The weather is the run's one `WeatherRun`, which a screenshot draws: settled into
/// `--weather` (held with `--weather-hold`, run on by `--weather-seconds`), its lightning
/// striking as it would in the window, each strike's thunder rolled after its delay.
///
/// The avatar is set down at `--at` (or before `--landmark`, or in the largest ground-floor
/// room of the nearest building `--inside` names), takes off if `--flying` and stands two
/// seconds before the sound starts; then for the first `--walk` seconds of the sound it
/// walks forward (runs with `--run`) along `--yaw`, and for the `--dive` seconds after
/// that it holds the dive key: a swimmer goes under and stays down while it is held.
///
/// # Errors
///
/// [`GameError::World`] or [`GameError::Rules`] when the world cannot be read or walked,
/// [`GameError::Render`] when what stands on the land cannot be laid out,
/// [`GameError::Argument`] when `--inside` names a kind no building near has, and
/// [`GameError::Sound`] when the file cannot be written.
pub fn render_sound(options: &crate::options::Options, output: &Path) -> Result<(), GameError> {
  let world = Arc::new(World::load(&options.world)?);
  let mut options = at_landmark(options, &world)?;
  let land = shared_land(&world, &options.land);

  if let Some(kind) = options.sound.inside {
    let (x, y) = options.at.unwrap_or((0.0, 0.0));
    let room = match &land {
      Some(land) => inside_building(land, kind, x, y)?,
      None => None,
    };

    options.at = Some(room.ok_or_else(|| {
      GameError::Argument(format!(
        "--inside {}: no such building near {x},{y} on the land (or the land is --bare)",
        kind.name()
      ))
    })?);
  }

  let mut player = start_player(&options, &world, land_solids(&world, land.as_ref()), ASPECT)?;
  // The walk and the dive are heard, so they are taken while the sound runs, not before.
  let before = crate::options::Options {
    walk_seconds: 0.0,
    dive_seconds: 0.0,
    ..options.clone()
  };

  pose_for_picture(&mut player, &before)?;

  let clock = DayClock::at_hour(options.hour);
  let mut random = Mulberry32::new(SOUND_SEED);
  let mut soundscape = Soundscape::new(options.sound.volume);
  // The run's one weather, as a screenshot and the window keep it: settled into
  // `--weather` for the country the avatar stands in, and run on by `--weather-seconds`.
  let start = view_of(&player);
  let mut weather = WeatherRun::new(&options.weather, &Standpoint::of(&world, &start, ASPECT)?);
  let mut smoke = ChimneySmoke::new(land.clone());
  let mut hearths = HearthSmoke::new(land.clone());

  weather_ahead(
    &world,
    &clock,
    &start,
    ASPECT,
    options.weather.seconds,
    &mut weather,
  )?;

  let master = soundscape.master();
  let mut mixer = Mixer::new(RENDER_RATE, master, &mut || random.next_f64());
  let seconds = options.seconds.unwrap_or(DEFAULT_SECONDS);
  let walking = AvatarInput {
    intent_y: 1.0,
    running: options.run,
    ..AvatarInput::default()
  };
  let diving = AvatarInput {
    depth: DIVE,
    ..AvatarInput::default()
  };
  let mut frames = Vec::new();
  let mut report = SoundReport::default();
  let mut commands = Vec::new();
  let mut mixing = Duration::ZERO;
  let mut last_scene = None;
  // Counted in whole steps, so that a whole number of seconds is that many steps: added up
  // one at a time, 1/120 s falls short of 1 s by a rounding and takes a step too many.
  let steps = whole_steps(seconds);
  let mut step = 0;

  while step < steps {
    let elapsed = f64::from(step) * FIXED_STEP_SECONDS;
    let input = if elapsed < options.walk_seconds {
      walking
    } else if elapsed < options.walk_seconds + options.dive_seconds {
      diving
    } else {
      AvatarInput::default()
    };

    player.step(FIXED_STEP_SECONDS, &input, &Look::default())?;

    let view = view_of(&player);
    // The weather steps as the window steps it (`weather_frame`, the one place), which
    // also says whether the camera is under the sea.
    let (air, _) = weather_frame(
      &world,
      &clock,
      &view,
      ASPECT,
      FIXED_STEP_SECONDS,
      &mut weather,
      (&mut smoke, &mut hearths),
    )?;
    let hearer = Hearer::avatar(&player, air.under_sea);
    let scene = hearer.scene(&world, &clock, &weather.now().conditions)?;

    if let Some(delay) = weather.thunder()
      && let Some(roll) = soundscape.thunder(delay, &mut || random.next_f64())
    {
      report.thunder(elapsed, &roll);
      mixer.apply(&roll);
    }

    commands.clear();
    soundscape.update(
      FIXED_STEP_SECONDS,
      &scene,
      &mut || random.next_f64(),
      &mut commands,
    );

    for command in &commands {
      report.heard(command, &scene, elapsed);
      mixer.apply(command);
    }

    step += 1;

    let due = samples_by(f64::from(step) * FIXED_STEP_SECONDS).saturating_sub(frames.len());
    let from = frames.len();

    frames.resize(from + due, [0.0; 2]);

    let began = Instant::now();

    mixer.render(&mut frames[from..]);
    mixing += began.elapsed();
    report.room(hearer.room.map(|room| room.kind));
    last_scene = Some((scene, soundscape.seconds()));
  }

  write_wav(output, RENDER_RATE, &frames)?;
  println!(
    "sound: {seconds} s at {RENDER_RATE} Hz written to {}",
    output.display()
  );

  let avatar = player.avatar();

  println!(
    "avatar at the end: {:.2},{:.2} tiles, {:.2} m above the sea",
    avatar.x, avatar.y, avatar.altitude
  );

  if let Some((scene, at)) = last_scene {
    describe(&scene, at, &mixer);
  }

  report.print(&frames, f64::from(RENDER_RATE));
  let rate = f64::from(RENDER_RATE);
  let settled = samples_by(SETTLED_FROM).min(frames.len());

  println!(
    "measured, whole file: {}",
    Measurement::of(&frames, rate).line()
  );
  println!(
    "measured from {SETTLED_FROM} s, once the layers have eased in: {}",
    Measurement::of(&frames[settled..], rate).line()
  );
  println!(
    "mixing took {:.3} s for {seconds} s of sound: {:.2}% of real time on one core; {} sounds \
     dropped for a full pool",
    mixing.as_secs_f64(),
    mixing.as_secs_f64() / seconds * PERCENT,
    mixer.voices_dropped()
  );

  Ok(())
}

/// The frame the player's camera sees.
fn view_of(player: &Player) -> BenchFrame {
  BenchFrame {
    camera: player.camera(),
    figure: None,
    follows: Some(player.followed()),
    water: player.water(),
    gate: player.gate().clone(),
  }
}

/// How many fixed steps there are in `seconds`, to the nearest.
fn whole_steps(seconds: f64) -> u32 {
  // A run of seconds to minutes: some thousands of steps; saturating is right past that.
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a count of steps, zero or more, saturating far past any run"
  )]
  let steps = (seconds / FIXED_STEP_SECONDS).round().max(0.0) as u32;

  steps
}

/// How many samples at [`RENDER_RATE`] there are in `seconds`.
fn samples_by(seconds: f64) -> usize {
  // A run of seconds to minutes: a few million samples at most, rounded to the nearest.
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a count of samples, zero or more, far below usize's range"
  )]
  let samples = (seconds * f64::from(RENDER_RATE)).round().max(0.0) as usize;

  samples
}

/// Prints what the listener was told at the end, and how loud the rules say each layer
/// should be then against how loud the mixer has eased it to, `at` seconds into the sound.
fn describe(scene: &SoundScene, at: f64, mixer: &Mixer) {
  let levels = layer_levels(scene, sea_swell(at), gust_swing(at));
  let wanted = [
    levels.wind,
    levels.gust,
    levels.rain,
    levels.patter,
    levels.surf,
    levels.deep,
    levels.fire,
  ];
  let eased = mixer.layer_loudness();
  let lines: Vec<String> = Layer::ALL
    .iter()
    .zip(wanted.iter().zip(eased))
    .map(|(layer, (wanted, eased))| format!("{} {wanted:.4}/{eased:.4}", layer.name()))
    .collect();

  println!(
    "listener at the end: {} {}, speed {:.2} m/s, rain {:.2}, wind {:.2}, surf {}, underwater \
     {}, sheltered {}, day {:.2}, life {:.2}, fire {:.2}, frogs {}, chorus {:.2}",
    if scene.on_foot {
      "on foot on"
    } else {
      "flying over"
    },
    scene.surface.name(),
    scene.speed,
    scene.rain,
    scene.wind,
    scene.surf,
    scene.underwater,
    scene.sheltered,
    scene.day,
    scene.life,
    scene.fire,
    scene.frogs,
    scene.chorus
  );
  println!(
    "layer levels, the rules' / the mixer's: {}",
    lines.join(", ")
  );
}
