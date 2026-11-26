//! When each short sound of the soundscape starts.

use world::js_number::min;

use super::sound::Sound;
use super::step_shape::step_shape;
use crate::audio::filter_shape::FilterShape;
use crate::audio::noise_plan::{BurstShape, burst_plan};
use crate::audio::sound_scene::SoundScene;
use crate::audio::wildlife_calls::{bird_call_plan, cricket_chirp_plan, frog_croak_plan};
use crate::frame_step::frame_length;

/// Slower than this, in meters per second, the avatar makes no footsteps. Same value as
/// `STEPS_FROM_SPEED` in soundscape-events.js.
pub const STEPS_FROM_SPEED: f64 = 0.3;

/// A walker takes one stride for every this many meters per second of speed, each second.
/// Same value as `METERS_PER_STRIDE`.
pub const METERS_PER_STRIDE: f64 = 1.5;

/// The most strides a second, however fast the avatar goes. Same value as
/// `FASTEST_STRIDES`.
pub const FASTEST_STRIDES: f64 = 3.2;

/// Feet that fall in one stride. Same value as `STEPS_PER_STRIDE`.
pub const STEPS_PER_STRIDE: f64 = 2.0;

/// How long after the sound starts the first call may come, in seconds. Same value as
/// `FIRST_CALL_SECONDS`.
pub const FIRST_CALL_SECONDS: f64 = 2.0;

/// How long until the next look for a caller where nothing can call, in seconds. Same
/// value as `NO_CALL_SECONDS`.
pub const NO_CALL_SECONDS: f64 = 1.0;

/// Places with no more life than this, 0–1, have no calls at all. Same value as
/// `CALLS_FROM_LIFE`.
pub const CALLS_FROM_LIFE: f64 = 0.05;

/// Birds sing when there is more daylight than this, 0–1. Same value as `BIRDS_FROM_DAY`.
pub const BIRDS_FROM_DAY: f64 = 0.5;

/// At the height of the dawn chorus the birds sing from this much less daylight than
/// [`BIRDS_FROM_DAY`]: they start before the sun is up. Same value as `BIRDS_EARLIER`.
pub const BIRDS_EARLIER: f64 = 0.3;

/// How loud a bird call is where the place is full of life. Same value as `BIRD_LEVEL`.
pub const BIRD_LEVEL: f64 = 0.1;

/// The hardest rain takes this share off the birds' loudness. Same value as
/// `BIRDS_HUSHED_BY_RAIN`.
pub const BIRDS_HUSHED_BY_RAIN: f64 = 0.8;

/// At the height of the dawn chorus the birds are this share louder. Same value as
/// `CHORUS_LOUDER`.
pub const CHORUS_LOUDER: f64 = 0.4;

/// Where the place is full of life the next bird call comes after this many seconds plus
/// up to [`BIRD_WAIT_RANGE`] more; less life makes the wait longer in proportion. Same
/// value as `BIRD_WAIT`.
pub const BIRD_WAIT: f64 = 1.0;

/// See [`BIRD_WAIT`]. Same value as `BIRD_WAIT_RANGE`.
pub const BIRD_WAIT_RANGE: f64 = 5.0;

/// At the height of the dawn chorus calls come one plus this many times as often. Same
/// value as `CHORUS_OFTENER`.
pub const CHORUS_OFTENER: f64 = 3.0;

/// In marshy country this share of the night's calls are frogs and the rest crickets.
/// Same value as `FROG_SHARE`.
pub const FROG_SHARE: f64 = 0.6;

/// How loud a frog's croak is where the place is full of life. Same value as
/// `FROG_LEVEL`.
pub const FROG_LEVEL: f64 = 0.07;

/// How loud a cricket's chirp is where the place is full of life. Same value as
/// `CRICKET_LEVEL`.
pub const CRICKET_LEVEL: f64 = 0.04;

/// The night's next call comes after this many seconds plus up to [`NIGHT_WAIT_RANGE`].
/// Same value as `NIGHT_WAIT`.
pub const NIGHT_WAIT: f64 = 0.25;

/// See [`NIGHT_WAIT`]. Same value as `NIGHT_WAIT_RANGE`.
pub const NIGHT_WAIT_RANGE: f64 = 0.9;

/// How long after the sound starts the first crackle may come, in seconds. Same value as
/// `FIRST_CRACKLE_SECONDS`.
pub const FIRST_CRACKLE_SECONDS: f64 = 0.3;

/// The loudest crackle of a fire right beside the listener. Same value as
/// `CRACKLE_LEVEL`.
pub const CRACKLE_LEVEL: f64 = 0.14;

/// One crackle of a fire, before its loudness is drawn: a sharp tick high in the noise
/// that dies away in three hundredths of a second. Same values as `CRACKLE`, whose
/// loudness is drawn for each crackle and is 0 here.
pub const CRACKLE: BurstShape = BurstShape {
  filter: FilterShape::Bandpass,
  frequency: 2600.0,
  q: Some(3.0),
  level: 0.0,
  seconds: 0.03,
};

/// The next crackle comes after this many seconds plus up to [`CRACKLE_WAIT_RANGE`]. Same
/// value as `CRACKLE_WAIT`.
pub const CRACKLE_WAIT: f64 = 0.03;

/// See [`CRACKLE_WAIT`]. Same value as `CRACKLE_WAIT_RANGE`.
pub const CRACKLE_WAIT_RANGE: f64 = 0.3;

/// The timing of the soundscape's short sounds: `createSoundEvents` in
/// soundscape-events.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundEvents {
  /// How much of a step the walk has covered since the last foot fell, 0–1.
  stride: f64,
  /// How long until the next call may come, in seconds.
  next_call: f64,
  /// How long until the next crackle may come, in seconds.
  next_crackle: f64,
}

impl Default for SoundEvents {
  fn default() -> Self {
    Self::new()
  }
}

impl SoundEvents {
  /// The timing as the sound starts: no step under way, the first call two seconds off.
  #[must_use]
  pub fn new() -> Self {
    Self {
      stride: 0.0,
      next_call: FIRST_CALL_SECONDS,
      next_crackle: FIRST_CRACKLE_SECONDS,
    }
  }

  /// Where the timing stands: how much of a step the walk has covered since the last
  /// foot fell, 0–1, then how long until the next call and until the next crackle may
  /// come, in seconds. `timers` of `createSoundEvents`, in its order.
  #[must_use]
  pub fn timers(&self) -> [f64; 3] {
    [self.stride, self.next_call, self.next_crackle]
  }

  /// Moves the timing on by a frame of `dt` seconds, as [`frame_length`] takes it, in which `scene` is what there is to
  /// hear, and gives the sounds that start in this frame, in the order they were worked
  /// out: at most one footstep, then one call, then one crackle. `random` is a source of
  /// numbers from 0 up to but not 1, as `Math.random` is.
  pub fn update(
    &mut self,
    dt: f64,
    scene: &SoundScene,
    random: &mut impl FnMut() -> f64,
  ) -> Vec<Sound> {
    let mut sounds = Vec::new();
    let step = frame_length(dt);

    if scene.on_foot && scene.speed > STEPS_FROM_SPEED {
      self.stride +=
        min(FASTEST_STRIDES, scene.speed / METERS_PER_STRIDE) * STEPS_PER_STRIDE * step;

      if self.stride >= 1.0 {
        // One foot falls in a frame. No frame is long enough for two (`FASTEST_STRIDES`
        // by `STEPS_PER_STRIDE` by the longest step is 0.64 of a step); were one ever to
        // be, the whole steps it skipped are dropped: kept, they would rattle out one a
        // frame afterwards.
        self.stride -= self.stride.floor();
        sounds.push(Sound::Step(burst_plan(&step_shape(scene.surface), random)));
      }
    }

    self.next_call -= step;

    let can_call = !scene.underwater && !scene.sheltered && scene.life > CALLS_FROM_LIFE;

    if self.next_call <= 0.0 && can_call {
      sounds.push(self.call(scene, random));
    } else if self.next_call <= 0.0 {
      self.next_call = NO_CALL_SECONDS;
    }

    self.next_crackle -= step;

    if self.next_crackle <= 0.0 && scene.fire > 0.0 {
      let level = CRACKLE_LEVEL * scene.fire * random();

      sounds.push(Sound::Crackle(burst_plan(
        &BurstShape { level, ..CRACKLE },
        random,
      )));
      self.next_crackle = CRACKLE_WAIT + random() * CRACKLE_WAIT_RANGE;
    }

    sounds
  }

  /// Works out the call that is due and sets when the next may come. Birds sing through
  /// the day, loudest and oftenest at first light; after dark the crickets take over,
  /// and in the marsh the frogs take most of the night from them.
  fn call(&mut self, scene: &SoundScene, random: &mut impl FnMut() -> f64) -> Sound {
    let chorus = scene.chorus;

    if scene.day > BIRDS_FROM_DAY - BIRDS_EARLIER * chorus {
      let level = BIRD_LEVEL
        * scene.life
        * (1.0 - scene.rain * BIRDS_HUSHED_BY_RAIN)
        * (1.0 + CHORUS_LOUDER * chorus);
      let call = bird_call_plan(level, random);

      self.next_call =
        (BIRD_WAIT + random() * BIRD_WAIT_RANGE) / scene.life / (1.0 + CHORUS_OFTENER * chorus);

      return Sound::Bird(call);
    }

    let sound = if scene.frogs && random() < FROG_SHARE {
      Sound::Frog(frog_croak_plan(FROG_LEVEL * scene.life, random))
    } else {
      Sound::Cricket(cricket_chirp_plan(CRICKET_LEVEL * scene.life, random))
    };

    self.next_call = NIGHT_WAIT + random() * NIGHT_WAIT_RANGE;

    sound
  }
}
