//! What the soundscape plays, frame by frame, as commands for the mixer.

use rules::audio::{
  BIRD_VOICE, CRICKET_VOICE, FROG_VOICE, MASTER_LEVEL, Sound, SoundEvents, SoundScene, Voice,
  WildlifeCall, gust_swing, gust_tune, layer_levels, sea_swell, thunder_level, thunder_plan,
  weather_share,
};
use rules::frame_step::frame_length;

use crate::mixer::Command;

/// The game's side of the soundscape: `createSoundscape` in
/// `renderer/audio/soundscape.js` with its Web Audio nodes taken out. Each frame it asks
/// the rules how loud each layer should be and which short sounds start, and gives the
/// mixer's [`Command`]s for them; it draws every chance from the random source it is
/// handed, in the order the browser draws them, and holds no device.
///
/// The browser times the surf's swell and the gusts by the audio clock; here they are
/// timed by the frames' own lengths added up (each through `frame_length`), which keeps
/// to the clock of the sound the frames are heard with and is the same from run to run.
#[derive(Debug, Clone, PartialEq)]
pub struct Soundscape {
  /// When the short sounds start.
  events: SoundEvents,
  /// Seconds of sound so far: the frames' lengths added up.
  seconds: f64,
  /// How much of the weather's sound reached the listener at the last update: all of it
  /// until there has been one, as in soundscape.js.
  weather: f64,
  /// The level the mix is let out at: the rules' `MASTER_LEVEL` by the player's volume.
  master: f64,
}

impl Soundscape {
  /// The soundscape before its first frame, let out at `volume` (0–1) of the rules'
  /// [`MASTER_LEVEL`].
  #[must_use]
  pub fn new(volume: f64) -> Self {
    Self {
      events: SoundEvents::new(),
      seconds: 0.0,
      weather: 1.0,
      master: MASTER_LEVEL * volume.clamp(0.0, 1.0),
    }
  }

  /// The level the mix is let out at, for the mixer as it is made.
  #[must_use]
  pub fn master(&self) -> f64 {
    self.master
  }

  /// Seconds of sound so far.
  #[must_use]
  pub fn seconds(&self) -> f64 {
    self.seconds
  }

  /// Moves on by a frame of `dt` seconds in which `scene` is what there is to hear, and
  /// adds to `commands` what the mixer is to do: ease each layer to its level, then start
  /// the frame's short sounds in the order the rules work them out. `random` is a source
  /// of numbers from 0 up to but not 1.
  pub fn update(
    &mut self,
    dt: f64,
    scene: &SoundScene,
    random: &mut impl FnMut() -> f64,
    commands: &mut Vec<Command>,
  ) {
    self.weather = weather_share(scene);
    self.seconds += frame_length(dt);

    commands.push(Command::Levels {
      levels: layer_levels(scene, sea_swell(self.seconds), gust_swing(self.seconds)),
      gust_tune: gust_tune(scene.wind),
    });

    for sound in self.events.update(dt, scene, random) {
      match sound {
        Sound::Step(plan) | Sound::Crackle(plan) => commands.push(Command::Burst(plan)),
        Sound::Bird(call) => tones(&BIRD_VOICE, &call, commands),
        Sound::Cricket(call) => tones(&CRICKET_VOICE, &call, commands),
        Sound::Frog(call) => tones(&FROG_VOICE, &call, commands),
      }
    }
  }

  /// The roll of thunder from a strike whose sound takes `delay` seconds to arrive, as
  /// loud as such a strike is where the listener was at the last update; `None` for a
  /// roll that could not be heard, which takes no draw from `random`, as in
  /// soundscape.js.
  pub fn thunder(&self, delay: f64, random: &mut impl FnMut() -> f64) -> Option<Command> {
    let level = thunder_level(delay, self.weather);

    (level > 0.0).then(|| Command::Thunder {
      delay,
      plan: thunder_plan(level, random),
    })
  }
}

/// Adds one command for each tone of `call` in `voice`.
fn tones(voice: &Voice, call: &WildlifeCall, commands: &mut Vec<Command>) {
  commands.extend(call.tones.iter().map(|tone| Command::Tone {
    voice: *voice,
    tone: *tone,
    pan: call.pan,
    level: call.level,
  }));
}
