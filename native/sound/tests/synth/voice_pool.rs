//! A full pool drops the quietest sound, and of the equally quiet the oldest.

use rules::audio::{BurstPlan, FilterShape};
use sound::{NoiseLoop, NoiseVoice, POOL_SIZE, Voice, VoicePool};

use crate::measure::{RATE, number, random};

/// A footstep-like burst at `level`, started at `now`.
fn burst(noise: &NoiseLoop, level: f64, now: f64) -> Voice {
  Voice::Noise(NoiseVoice::burst(
    &BurstPlan {
      filter: FilterShape::Bandpass,
      frequency: 900.0,
      q: 0.6,
      level,
      seconds: 0.12,
      offset: 0.0,
      duration: 0.14,
    },
    noise,
    now,
  ))
}

#[test]
fn a_full_pool_drops_the_quietest_sound_for_a_new_one() {
  let noise = NoiseLoop::new(RATE, &mut random(4));
  let mut pool = VoicePool::default();

  // Every place filled, each louder than the one before, except the tenth, quietest of all.
  for index in 0..POOL_SIZE {
    let level = if index == 9 {
      0.01
    } else {
      0.1 + number(index) * 0.01
    };

    assert!(!pool.start(burst(&noise, level, 0.0), 0.0));
  }

  assert!(pool.start(burst(&noise, 0.5, 0.0), 0.0));
  assert_eq!(pool.playing(), POOL_SIZE);
  assert_eq!(pool.dropped(), 1);
  // The tenth sound, order 9, is gone; the new one, order 48, has its place.
  assert!(!pool.orders().contains(&9));
  assert!(pool.orders().contains(&u64::try_from(POOL_SIZE).unwrap()));
}

#[test]
fn of_sounds_equally_quiet_the_oldest_is_dropped() {
  let noise = NoiseLoop::new(RATE, &mut random(4));
  let mut pool = VoicePool::default();

  for _ in 0..POOL_SIZE {
    pool.start(burst(&noise, 0.2, 0.0), 0.0);
  }

  pool.start(burst(&noise, 0.2, 0.0), 0.0);
  pool.start(burst(&noise, 0.2, 0.0), 0.0);

  // Orders 0 and 1 went first; then the newcomer 48 is as quiet as the rest but newer.
  let orders = pool.orders();

  assert!(!orders.contains(&0) && !orders.contains(&1));
  assert!(orders.contains(&2) && orders.contains(&49));
}
