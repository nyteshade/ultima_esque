//! Reading a colour written as `#rrggbb`.

/// Characters in a `#rrggbb` colour: the hash and six hex digits.
const COLOR_LENGTH: usize = 7;

/// The base of the digits in a `#rrggbb` colour.
const HEX: u32 = 16;

/// The three sRGB bytes of a colour written as a hash and six hex digits: red, green and
/// blue, each 0–255. `None` for anything else.
pub(super) fn hex_rgb(text: &str) -> Option<[u8; 3]> {
  let digits = text.strip_prefix('#')?;

  // Checked before slicing: a sign or a character of several bytes is refused here, so
  // each pair below is two ASCII hex digits.
  if text.len() != COLOR_LENGTH || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
    return None;
  }

  let channel = |start: usize| {
    digits
      .get(start..start + 2)
      .and_then(|pair| u8::from_str_radix(pair, HEX).ok())
  };

  Some([channel(0)?, channel(2)?, channel(4)?])
}
