//! The mixer: silence in, silence out; the same commands, the same samples; never past full
//! scale; and each kind of sound where and when it is asked for.

use rules::audio::{
  BIRD_VOICE, BurstPlan, FilterShape, LAYER_EASE_SECONDS, LayerLevels, MASTER_LEVEL,
  THUNDER_ATTACK_SECONDS, ThunderPlan, Tone, eased_toward,
};
use sound::{Command, Mixer, POOL_SIZE, loudness_track};

use crate::measure::{RATE, RATE_HZ, count, number, random};

/// Every layer at `level`.
fn all_layers(level: f64) -> LayerLevels {
  LayerLevels {
    wind: level,
    gust: level,
    rain: level,
    patter: level,
    surf: level,
    deep: level,
    fire: level,
  }
}

/// `seconds` of the mixer's sound.
fn render(mixer: &mut Mixer, seconds: f64) -> Vec<[f32; 2]> {
  let mut frames = vec![[0.0; 2]; count(seconds * RATE_HZ)];

  mixer.render(&mut frames);

  frames
}

/// A mixer made from the rules' generator with `seed`.
fn mixer(seed: u32) -> Mixer {
  Mixer::new(RATE, MASTER_LEVEL, &mut random(seed))
}

#[test]
fn a_mixer_told_nothing_and_one_told_silence_give_exact_silence() {
  let mut quiet = mixer(1);
  let mut told = mixer(1);

  told.apply(&Command::Levels {
    levels: all_layers(0.0),
    gust_tune: 600.0,
  });

  for frames in [render(&mut quiet, 1.0), render(&mut told, 1.0)] {
    assert_eq!(frames.len(), 48_000);
    assert!(frames.iter().flatten().all(|sample| *sample == 0.0));
  }
}

/// The commands of a busy moment: every layer, a footstep, a whistle and thunder.
fn busy(mixer: &mut Mixer) -> Vec<[f32; 2]> {
  mixer.apply(&Command::Levels {
    levels: all_layers(0.1),
    gust_tune: 800.0,
  });
  mixer.apply(&Command::Burst(BurstPlan {
    filter: FilterShape::Bandpass,
    frequency: 1500.0,
    q: 2.2,
    level: 0.29,
    seconds: 0.07,
    offset: 1.3,
    duration: 0.09,
  }));
  mixer.apply(&Command::Tone {
    voice: BIRD_VOICE,
    tone: Tone {
      start: 0.1,
      frequency: 3000.0,
      slide_to: Some(2500.0),
    },
    pan: 0.3,
    level: 0.1,
  });
  mixer.apply(&Command::Thunder {
    delay: 0.2,
    plan: ThunderPlan {
      level: 0.3,
      offset: 0.5,
    },
  });

  render(mixer, 2.0)
}

#[test]
fn the_same_commands_give_the_same_samples() {
  let first = busy(&mut mixer(7));
  let second = busy(&mut mixer(7));

  assert_eq!(first.len(), second.len());
  assert!(
    first
      .iter()
      .flatten()
      .zip(second.iter().flatten())
      .all(|(a, b)| a.to_bits() == b.to_bits())
  );
  // And they are not silence.
  assert!(first.iter().flatten().any(|sample| sample.abs() > 0.01));
}

#[test]
fn every_voice_at_once_with_every_layer_far_too_loud_stays_within_full_scale() {
  let mut loud = Mixer::new(RATE, 1.0, &mut random(3));

  loud.apply(&Command::Levels {
    levels: all_layers(50.0),
    gust_tune: 700.0,
  });

  for index in 0..POOL_SIZE * 2 {
    loud.apply(&Command::Thunder {
      delay: 0.0,
      plan: ThunderPlan {
        level: 50.0,
        offset: number(index) / 100.0,
      },
    });
  }

  let frames = render(&mut loud, 1.0);
  let peak = frames
    .iter()
    .flatten()
    .fold(0.0_f32, |most, sample| most.max(sample.abs()));

  assert_eq!(loud.voices_playing(), POOL_SIZE);
  assert_eq!(loud.voices_dropped(), u64::try_from(POOL_SIZE).unwrap());
  assert!(peak <= 1.0, "peak {peak}");
  assert!(peak > 0.99, "the test was not loud: {peak}");
}

/// A layer comes up along the rules' easing curve: after one time constant it has
/// covered all but 1/e of the way.
#[test]
fn a_layer_eases_toward_its_level_by_the_rules_curve() {
  let mut mixer = mixer(5);

  mixer.apply(&Command::Levels {
    levels: LayerLevels {
      wind: 0.14,
      ..all_layers(0.0)
    },
    gust_tune: 700.0,
  });
  render(&mut mixer, LAYER_EASE_SECONDS);

  let expected = eased_toward(0.0, 0.14, LAYER_EASE_SECONDS, LAYER_EASE_SECONDS);
  let wind = mixer.layer_loudness()[0];

  assert!((wind - expected).abs() < 1e-6, "{wind} against {expected}");
}

/// A roll of thunder is silent until its delay has passed and loudest just after its
/// attack.
#[test]
fn thunder_waits_for_its_delay_and_peaks_after_its_attack() {
  let mut mixer = mixer(9);
  let delay = 0.5;

  mixer.apply(&Command::Thunder {
    delay,
    plan: ThunderPlan {
      level: 0.4,
      offset: 0.25,
    },
  });

  let frames = render(&mut mixer, 3.0);
  let start = count(delay * RATE_HZ);

  assert!(
    frames[..start]
      .iter()
      .flatten()
      .all(|sample| *sample == 0.0)
  );

  // In tenths of a second: the loudest tenth is the one the attack ends in, or the next.
  let tenth = RATE as usize / 10;
  let track = loudness_track(&frames, tenth);
  let loudest = track
    .iter()
    .enumerate()
    .max_by(|a, b| a.1.total_cmp(b.1))
    .map(|(index, _)| index)
    .unwrap();
  let attack_ends = count((delay + THUNDER_ATTACK_SECONDS) * 10.0);

  assert!(
    loudest == attack_ends || loudest == attack_ends + 1,
    "loudest tenth {loudest}, the attack ends in tenth {attack_ends}"
  );
}

/// A call put hard left is heard in the left ear only.
#[test]
fn a_tone_put_hard_left_is_heard_on_the_left() {
  let mut mixer = mixer(2);

  mixer.apply(&Command::Tone {
    voice: BIRD_VOICE,
    tone: Tone {
      start: 0.0,
      frequency: 3000.0,
      slide_to: Some(3000.0),
    },
    pan: -1.0,
    level: 0.1,
  });

  let frames = render(&mut mixer, 0.2);
  let left: f32 = frames.iter().map(|frame| frame[0].abs()).sum();
  let right: f32 = frames.iter().map(|frame| frame[1].abs()).sum();

  assert!(left > 1.0, "left {left}");
  assert!(right < left * 1e-6, "right {right} against left {left}");
  // The tone is cut off at its voice's stop.
  assert_eq!(mixer.voices_playing(), 0);
}
