//! The window's sound: the soundscape played through the audio device, frame by frame.

use std::time::{Duration, Instant};

use rules::day_clock::DayClock;
use sound::{Command, Mixer, Silence, Soundscape, Speaker};
use world::World;
use world::rng::Mulberry32;

use super::hearer::Hearer;
use crate::game_error::GameError;
use crate::options::Options;
use crate::weather::WeatherNow;

/// The seed of the generator every chance of the sound is drawn from (its noise, the
/// speed of each layer, each footstep, call and roll), so that the same run sounds the
/// same. An arbitrary fixed number: the letters "SOUN". The weather draws its own, from
/// `WeatherRun`'s seed.
pub const SOUND_SEED: u32 = 0x534F_554E;

/// How long after the device is lost the game tries to open the default device again.
/// A device unplugged is often replaced within a second or two by the system's next
/// choice; trying more often would only fill the log.
const REOPEN_AFTER: Duration = Duration::from_secs(2);

/// Where the sound is going.
enum Output {
  /// Through the audio device.
  Playing(Speaker),
  /// Nowhere: the device was lost at this moment, and is to be tried again.
  Lost(Instant),
  /// Nowhere, for good: sound is off, or there is no device to play through.
  Silent,
}

/// The window's sound: the [`Soundscape`] worked out each frame from where the avatar is,
/// the hour and the frame's own weather (the run's one `WeatherRun`, which the picture is
/// drawn under too), and played through a [`Speaker`]. A missing device or one
/// that refuses is not an error: the game runs silent and says so once. A device lost
/// while playing is tried again every [`REOPEN_AFTER`], with a new mixer at its rate.
pub struct GameSound {
  /// Where the sound is going.
  output: Output,
  /// What plays, frame by frame.
  soundscape: Soundscape,
  /// Every chance of the sound.
  random: Mulberry32,
  /// The commands of the frame, kept to be filled again.
  commands: Vec<Command>,
  /// How loud the mix is let out.
  volume: f64,
  /// Whether M has muted it.
  muted: bool,
}

impl GameSound {
  /// The sound of a window run: on unless `--no-sound` or a bench (`bench`) turns it off,
  /// at `--volume`, opening the default output device. Says what it did.
  #[must_use]
  pub fn start(options: &Options, bench: bool) -> Self {
    let mut random = Mulberry32::new(SOUND_SEED);
    let volume = options.sound.volume;
    let soundscape = Soundscape::new(volume);
    let output = if options.sound.plays(bench) {
      open(&soundscape, &mut random)
    } else {
      println!("sound: off (--no-sound, or a bench without --sound)");

      Output::Silent
    };

    Self {
      output,
      soundscape,
      random,
      commands: Vec::new(),
      volume,
      muted: false,
    }
  }

  /// Mutes the sound, or brings it back, as the browser's M key does: the mix eases down
  /// to nothing or back up to its level, and goes on being worked out meanwhile.
  pub fn toggle_mute(&mut self) {
    self.muted = !self.muted;
    self.send_master();
    println!("sound: {}", if self.muted { "muted" } else { "on" });
  }

  /// Tells the audio thread the level the mix is let out at: nothing while muted.
  fn send_master(&mut self) {
    let level = if self.muted {
      0.0
    } else {
      self.soundscape.master()
    };

    if let Output::Playing(speaker) = &mut self.output {
      speaker.send(Command::Master(level));
    }
  }

  /// Moves the sound on by a frame of `dt` seconds in which `hearer` listens at
  /// `clock`'s hour under `weather`, with `thunder` the delay before the thunder of a
  /// strike in this frame (`WeatherRun::thunder`): the roll is started, and the layers and
  /// short sounds of the frame are handed to the audio thread. A device that was lost is
  /// tried again here.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] or [`GameError::Rules`] when the world cannot be read where the
  /// hearer is.
  pub fn frame(
    &mut self,
    dt: f64,
    world: &World,
    clock: &DayClock,
    hearer: &Hearer,
    weather: &WeatherNow,
    thunder: Option<f64>,
  ) -> Result<(), GameError> {
    self.tend();

    let Output::Playing(speaker) = &mut self.output else {
      return Ok(());
    };
    let scene = hearer.scene(world, clock, &weather.conditions)?;
    let random = &mut self.random;

    // The strike is heard as loud as the listener was placed at the last frame, as in
    // the browser, where the lightning comes before the sound's update.
    if let Some(delay) = thunder
      && let Some(roll) = self.soundscape.thunder(delay, &mut || random.next_f64())
    {
      speaker.send(roll);
    }

    self.commands.clear();
    self
      .soundscape
      .update(dt, &scene, &mut || random.next_f64(), &mut self.commands);

    for command in self.commands.drain(..) {
      speaker.send(command);
    }

    Ok(())
  }

  /// Notices a device that was lost, and opens one again once [`REOPEN_AFTER`] has passed.
  fn tend(&mut self) {
    match &self.output {
      Output::Playing(speaker) if speaker.health().lost => {
        println!(
          "sound: the audio device was lost ({}); trying again in {} s",
          speaker.health().line(f64::from(speaker.sample_rate())),
          REOPEN_AFTER.as_secs()
        );
        self.output = Output::Lost(Instant::now());
      }
      Output::Lost(since) if since.elapsed() >= REOPEN_AFTER => {
        self.output = open(&Soundscape::new(self.volume), &mut self.random);
        // A device opened again while muted stays muted.
        if self.muted {
          self.send_master();
        }
      }
      Output::Playing(_) | Output::Lost(_) | Output::Silent => {}
    }
  }

  /// Says how the audio thread kept up over the run, if there was one.
  pub fn finish(&self) {
    if let Output::Playing(speaker) = &self.output {
      println!(
        "sound: {}; {} commands left out for a full queue",
        speaker.health().line(f64::from(speaker.sample_rate())),
        speaker.unsent()
      );
    }
  }
}

/// Opens the default output device with a mixer at its own rate, saying what came of it.
fn open(soundscape: &Soundscape, random: &mut Mulberry32) -> Output {
  let master = soundscape.master();

  match Speaker::open(|rate| Mixer::new(rate, master, &mut || random.next_f64())) {
    Ok(speaker) => {
      println!(
        "sound: playing through {}, buffer {}",
        speaker.description(),
        speaker.buffer_frames().map_or_else(
          || "of the system's choosing".to_owned(),
          |frames| format!("{frames} frames")
        )
      );

      Output::Playing(speaker)
    }
    Err(silence) => {
      say_silent(&silence);

      Output::Silent
    }
  }
}

/// Says once that the game runs silent, and why.
fn say_silent(silence: &Silence) {
  println!("sound: none, {silence}; the game runs on silent");
}
