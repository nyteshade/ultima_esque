//! The smaller copies of a painted texture.

use render::{RenderError, mip_chain};

#[test]
fn each_copy_is_half_the_side_of_the_one_before_down_to_a_single_texel() {
  let texels: Vec<u8> = (0..=u8::MAX).cycle().take(64 * 64).collect();
  let levels = mip_chain(64, 1, &texels).unwrap();

  assert_eq!(levels.len(), 7);
  assert_eq!(levels[0], texels);

  for (level, bytes) in levels.iter().enumerate() {
    let side = 64 >> level;

    assert_eq!(bytes.len(), side * side, "level {level}");
  }
}

#[test]
fn a_texel_of_a_copy_is_the_mean_of_the_four_it_stands_for_and_a_half_rounds_up() {
  // Two by two blocks of a four by four gray picture.
  let texels = [
    0, 0, 10, 20, //
    0, 0, 30, 40, //
    1, 2, 255, 255, //
    3, 4, 255, 254, //
  ];
  let levels = mip_chain(4, 1, &texels).unwrap();

  // 0; (10 + 20 + 30 + 40) / 4 = 25; (1 + 2 + 3 + 4) / 4 = 2.5, up to 3; 1019 / 4 = 254.75.
  assert_eq!(levels[1], [0, 25, 3, 255]);
  // (0 + 25 + 3 + 255) / 4 = 70.75.
  assert_eq!(levels[2], [71]);
}

#[test]
fn each_channel_is_averaged_by_itself() {
  // One block of four texels of two bytes each.
  let texels = [10, 200, 20, 100, 30, 0, 40, 100];
  let levels = mip_chain(2, 2, &texels).unwrap();

  assert_eq!(levels[1], [25, 100]);
}

#[test]
fn a_flat_texture_stays_flat_at_every_size() {
  for gray in [0_u8, 1, 127, 128, 254, 255] {
    let levels = mip_chain(32, 1, &[gray; 32 * 32]).unwrap();

    assert!(
      levels.iter().flatten().all(|texel| *texel == gray),
      "{gray}"
    );
  }
}

#[test]
fn a_side_that_is_odd_ends_the_list_and_texels_of_the_wrong_length_are_refused() {
  // 12, 6, 3: three is odd and more than one, so the list ends there.
  let levels = mip_chain(12, 1, &[7; 144]).unwrap();

  assert_eq!(
    levels.iter().map(Vec::len).collect::<Vec<_>>(),
    [144, 36, 9]
  );
  assert_eq!(mip_chain(1, 3, &[1, 2, 3]).unwrap(), [vec![1, 2, 3]]);

  let error = mip_chain(4, 1, &[0; 15]).unwrap_err();

  assert!(
    matches!(
      error,
      RenderError::TextureBytes {
        found: 15,
        expected: 16
      }
    ),
    "{error:?}"
  );
  assert!(error.to_string().contains("15 bytes, expected 16"));
}
