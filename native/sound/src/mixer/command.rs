//! What the game tells the mixer.

use rules::audio::{BurstPlan, LayerLevels, ThunderPlan, Tone, Voice};

/// One thing the game tells the mixer to do, as plain figures the rules worked out.
/// Each is a fixed size and holds nothing on the heap, so it can be handed to the audio
/// thread and dropped there without allocating or freeing: a call's tones, which the
/// rules hand over as a list, travel one to a command.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
  /// Ease every continuous layer toward these levels, and the gusts' filter toward
  /// `gust_tune` hertz: what `update` in `renderer/audio/soundscape.js` hands its layers
  /// each frame.
  Levels {
    /// How loud each layer should be, from the rules' `layer_levels`.
    levels: LayerLevels,
    /// Where the gusts' filter should sit, in hertz, from the rules' `gust_tune`.
    gust_tune: f64,
  },
  /// Play one short burst of filtered noise now: a footstep or a crackle, as `playBurst`
  /// in `renderer/audio/noise.js` plays it.
  Burst(BurstPlan),
  /// Play one tone of an animal's call, `tone.start` seconds from now, in the animal's
  /// `voice`, as `playBirdCall`, `playCricketChirp` and `playFrogCroak` in
  /// `renderer/audio/wildlife.js` play each tone.
  Tone {
    /// How the animal's tones sound and fade.
    voice: Voice,
    /// When, at what pitch and with what slide.
    tone: Tone,
    /// Where the call is between the ears, -1 left to 1 right.
    pan: f64,
    /// How loud the tone gets, 0–1.
    level: f64,
  },
  /// Roll thunder `delay` seconds from now, as `thunder` in `soundscape.js` rolls it.
  Thunder {
    /// Seconds from now until the roll starts.
    delay: f64,
    /// How loud it gets and where in the noise it starts.
    plan: ThunderPlan,
  },
  /// Ease the whole mix toward this level before the speakers: the rules'
  /// `MASTER_LEVEL` by the player's volume, or 0 when muted.
  Master(f64),
}
