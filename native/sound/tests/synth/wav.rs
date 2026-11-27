//! The WAV file is the 44 bytes of header a reader expects, then the samples.

use sound::{sixteen_bits, write_wav};

#[test]
fn a_wav_file_has_its_header_and_its_samples() {
  let folder = std::env::temp_dir().join(format!("sound-wav-test-{}", std::process::id()));

  std::fs::create_dir_all(&folder).unwrap();

  let path = folder.join("two.wav");
  let frames = [[0.0, 1.0], [-1.0, 0.5]];

  write_wav(&path, 48_000, &frames).unwrap();

  let bytes = std::fs::read(&path).unwrap();
  let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
  let half = |at: usize| u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());

  assert_eq!(bytes.len(), 44 + 8);
  assert_eq!(&bytes[0..4], b"RIFF");
  assert_eq!(word(4), 36 + 8);
  assert_eq!(&bytes[8..16], b"WAVEfmt ");
  assert_eq!((word(16), half(20), half(22)), (16, 1, 2));
  assert_eq!(
    (word(24), word(28), half(32), half(34)),
    (48_000, 192_000, 4, 16)
  );
  assert_eq!(&bytes[36..40], b"data");
  assert_eq!(word(40), 8);

  let samples: Vec<i16> = bytes[44..]
    .as_chunks::<2>()
    .0
    .iter()
    .map(|pair| i16::from_le_bytes(*pair))
    .collect();

  assert_eq!(samples, [0, 32767, -32767, 16384]);

  std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_sample_past_full_scale_is_held_there_and_one_that_is_not_a_number_is_silence() {
  assert_eq!(sixteen_bits(3.0), 32767);
  assert_eq!(sixteen_bits(-3.0), -32767);
  assert_eq!(sixteen_bits(f32::NAN), 0);
}
