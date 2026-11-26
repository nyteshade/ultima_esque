//! A picture as a PNG file, written by hand so the model library needs no image crate.

/// The eight bytes every PNG file starts with.
const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// The polynomial of the CRC-32 that guards each PNG chunk, bit-reversed, as the PNG
/// specification gives it.
const CRC_POLYNOMIAL: u32 = 0xedb8_8320;

/// The modulus of the Adler-32 checksum that ends a zlib stream: the largest prime under
/// 2^16.
const ADLER_MODULUS: u32 = 65_521;

/// The most bytes one stored (uncompressed) deflate block may hold: its length is a
/// 16-bit number.
const STORED_BLOCK: usize = 65_535;

/// The two bytes a zlib stream starts with: deflate with a 32 KiB window, no preset
/// dictionary, fastest compression.
const ZLIB_HEADER: [u8; 2] = [0x78, 0x01];

/// Bit depth 8, colour type 2 (red, green, blue), then compression, filter and interlace
/// methods 0: the five bytes that end a PNG header.
const RGB_EIGHT_BIT: [u8; 5] = [8, 2, 0, 0, 0];

/// The CRC-32 of some bytes.
fn crc(bytes: &[u8]) -> u32 {
  let mut crc = u32::MAX;

  for &byte in bytes {
    crc ^= u32::from(byte);

    for _ in 0..8 {
      crc = if crc & 1 == 1 {
        crc >> 1 ^ CRC_POLYNOMIAL
      } else {
        crc >> 1
      };
    }
  }

  !crc
}

/// Adds one PNG chunk: its length, its four-letter kind, its bytes and their CRC.
fn chunk(file: &mut Vec<u8>, kind: [u8; 4], body: &[u8]) {
  let mut guarded = kind.to_vec();

  guarded.extend_from_slice(body);
  file.extend(u32::try_from(body.len()).unwrap_or(u32::MAX).to_be_bytes());
  file.extend_from_slice(&guarded);
  file.extend(crc(&guarded).to_be_bytes());
}

/// A picture of `width` by `height` pixels, three bytes each (red, green, blue), row by
/// row from the top, as the bytes of a PNG file. The pixels are stored uncompressed.
pub(crate) fn png(width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
  let row = usize::try_from(width).unwrap_or(0) * 3;
  let mut raw = Vec::with_capacity(pixels.len() + usize::try_from(height).unwrap_or(0));

  // Each row starts with its filter byte: 0, for no filter.
  for line in pixels.chunks(row.max(1)) {
    raw.push(0);
    raw.extend_from_slice(line);
  }

  let mut packed = ZLIB_HEADER.to_vec();
  let (mut low, mut high) = (1_u32, 0_u32);
  let blocks = raw.chunks(STORED_BLOCK).count();

  for (at, block) in raw.chunks(STORED_BLOCK).enumerate() {
    let length = u16::try_from(block.len()).unwrap_or(u16::MAX);

    packed.push(u8::from(at + 1 == blocks));
    packed.extend(length.to_le_bytes());
    packed.extend((!length).to_le_bytes());
    packed.extend_from_slice(block);
  }

  for &byte in &raw {
    low = (low + u32::from(byte)) % ADLER_MODULUS;
    high = (high + low) % ADLER_MODULUS;
  }

  packed.extend((high << 16 | low).to_be_bytes());

  let mut header = Vec::new();

  header.extend(width.to_be_bytes());
  header.extend(height.to_be_bytes());
  header.extend(RGB_EIGHT_BIT);

  let mut file = SIGNATURE.to_vec();

  chunk(&mut file, *b"IHDR", &header);
  chunk(&mut file, *b"IDAT", &packed);
  chunk(&mut file, *b"IEND", &[]);
  file
}
