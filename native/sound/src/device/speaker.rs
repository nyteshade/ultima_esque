//! The audio device, playing the mixer.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::time::Instant;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, I24, OutputCallbackInfo, SampleFormat, SizedSample, StreamConfig};

use super::silence::Silence;
use super::stream_health::{HealthReport, StreamHealth};
use super::write_frames::{SCRATCH_FRAMES, write_frames};
use crate::mixer::{Command, Mixer};

/// How many commands can wait for the audio thread: sixteen frames of the busiest frame
/// the soundscape has (a level, a footstep, the eight pulses of a frog's croak, a crackle,
/// a roll of thunder and the master level: 13). The audio thread takes them all at each
/// buffer, a few milliseconds apart, so the queue fills only if that thread has stopped;
/// a command that finds it full is counted and left out.
const QUEUE: usize = 256;

/// The default output device, playing a [`Mixer`] on its own audio thread.
///
/// The mixer is moved into the device's callback, which takes the commands waiting for it
/// and fills each buffer the device asks for. That callback takes no lock, allocates
/// nothing and writes no log: the commands come through a bounded channel whose senders
/// never wait (only `try_send` is used), so the receiver's `try_recv` never takes the
/// channel's waking path, the one part of it that locks; and the mixer fills a buffer of
/// [`SCRATCH_FRAMES`] made before the stream starts.
pub struct Speaker {
  /// The running stream; dropping it stops the sound.
  stream: cpal::Stream,
  /// Where commands for the mixer go.
  sender: SyncSender<Command>,
  /// What the audio thread says about how it is keeping up.
  health: Arc<StreamHealth>,
  /// Samples a second the device plays.
  sample_rate: u32,
  /// The device and how it plays, for the log.
  description: String,
  /// Commands left out because the queue was full.
  unsent: u64,
}

impl std::fmt::Debug for Speaker {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("Speaker")
      .field("description", &self.description)
      .field("unsent", &self.unsent)
      .finish_non_exhaustive()
  }
}

impl Speaker {
  /// Opens the system's default output device at the sample rate, channel count and
  /// sample format it prefers, and plays the mixer `mixer_for` makes for that sample rate.
  /// Any number of channels is played into: the first two are left and right, a single
  /// one hears both halved, as Web Audio mixes stereo down to mono, and any others are
  /// silent.
  ///
  /// # Errors
  ///
  /// The [`Silence`] that says why there can be no sound: no device, one that would not
  /// say how it plays or refused the stream, or one whose sample format is not written.
  pub fn open(mixer_for: impl FnOnce(u32) -> Mixer) -> Result<Self, Silence> {
    let device = cpal::default_host()
      .default_output_device()
      .ok_or(Silence::NoDevice)?;
    let name = device.description().map_or_else(
      |_| "an unnamed device".to_owned(),
      |about| about.name().to_owned(),
    );
    let supported = device
      .default_output_config()
      .map_err(|error| Silence::NoConfiguration(error.to_string()))?;
    let config = supported.config();
    let format = supported.sample_format();

    if config.channels == 0 {
      return Err(Silence::NoChannels);
    }

    let mixer = mixer_for(config.sample_rate);
    let (sender, receiver) = sync_channel(QUEUE);
    let health = Arc::new(StreamHealth::default());
    let parts = Parts {
      device: &device,
      config,
      mixer,
      receiver,
      health: Arc::clone(&health),
    };
    let stream = match format {
      SampleFormat::F32 => parts.build::<f32>(),
      SampleFormat::F64 => parts.build::<f64>(),
      SampleFormat::I8 => parts.build::<i8>(),
      SampleFormat::I16 => parts.build::<i16>(),
      SampleFormat::I24 => parts.build::<I24>(),
      SampleFormat::I32 => parts.build::<i32>(),
      SampleFormat::U8 => parts.build::<u8>(),
      SampleFormat::U16 => parts.build::<u16>(),
      SampleFormat::U32 => parts.build::<u32>(),
      other => return Err(Silence::UnwritableFormat(other.to_string())),
    }
    .map_err(|error| Silence::Refused(error.to_string()))?;

    stream
      .play()
      .map_err(|error| Silence::Refused(error.to_string()))?;

    Ok(Self {
      stream,
      sender,
      health,
      sample_rate: config.sample_rate,
      description: format!(
        "{name}, {} Hz, {} channels, {format} samples",
        config.sample_rate, config.channels
      ),
      unsent: 0,
    })
  }

  /// The device and how it plays: its name, sample rate, channels and sample format.
  #[must_use]
  pub fn description(&self) -> &str {
    &self.description
  }

  /// Samples a second the device plays.
  #[must_use]
  pub fn sample_rate(&self) -> u32 {
    self.sample_rate
  }

  /// Hands `command` to the audio thread. If its queue is full the command is left out
  /// and counted; if the audio thread is gone the speaker is marked lost.
  pub fn send(&mut self, command: Command) {
    match self.sender.try_send(command) {
      Ok(()) => {}
      Err(TrySendError::Full(_)) => self.unsent += 1,
      Err(TrySendError::Disconnected(_)) => self.health.lose(),
    }
  }

  /// Commands left out because the queue was full.
  #[must_use]
  pub fn unsent(&self) -> u64 {
    self.unsent
  }

  /// What the audio thread has seen so far.
  #[must_use]
  pub fn health(&self) -> HealthReport {
    self.health.report()
  }

  /// The size of buffer the device asks for, in frames, if it says.
  #[must_use]
  pub fn buffer_frames(&self) -> Option<u32> {
    self.stream.buffer_size().ok()
  }
}

/// What building a stream of one sample format takes.
struct Parts<'device> {
  /// The device.
  device: &'device Device,
  /// How it plays.
  config: StreamConfig,
  /// The mixer the stream plays.
  mixer: Mixer,
  /// Where its commands arrive.
  receiver: Receiver<Command>,
  /// Where the callbacks say how they are keeping up.
  health: Arc<StreamHealth>,
}

impl Parts<'_> {
  /// Builds the stream for samples of type `T`, paused.
  fn build<T>(self) -> Result<cpal::Stream, cpal::Error>
  where
    T: SizedSample + FromSample<f32>,
  {
    let Self {
      device,
      config,
      mut mixer,
      receiver,
      health,
    } = self;
    let channels = usize::from(config.channels);
    let sample_rate = f64::from(config.sample_rate);
    let errors = Arc::clone(&health);
    let mut scratch = [[0.0_f32; 2]; SCRATCH_FRAMES];

    device.build_output_stream(
      config,
      move |data: &mut [T], _: &OutputCallbackInfo| {
        let began = Instant::now();

        while let Ok(command) = receiver.try_recv() {
          mixer.apply(&command);
        }

        write_frames(data, channels, &mut mixer, &mut scratch);
        health.filled(data.len() / channels, began.elapsed(), sample_rate);
      },
      move |error| errors.error(error.kind()),
      None,
    )
  }
}
