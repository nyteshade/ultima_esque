//! One corner of a model's mesh, as the GPU stores it.

use models::Vertex;

/// The brightest a channel of a vertex's colour can be stored: four times white. A model's
/// own colours are at most 1; only what glows goes over (the brightest in the catalog is an
/// altar's crystal at 1.4), and four leaves it room. A brighter channel is stored as this.
/// things_shared.wgsl is given the same figure to unpack by.
pub(crate) const BRIGHTEST_COLOR: f32 = 4.0;

/// The largest whole number ten bits hold: the steps of one colour channel as packed.
const TEN_BITS: f32 = 1023.0;

/// The largest whole number a signed byte holds: the steps of a normal's part as packed.
/// things_shared.wgsl is given the same figure to unpack the part's direction by.
pub(crate) const SEVEN_BITS: f32 = 127.0;

/// How many values one byte holds: a signed part stored as its bits reads this much too
/// high when it is below zero. things_shared.wgsl is given the same figure.
pub(crate) const BYTE_VALUES: f32 = 256.0;

/// One vertex of a model, laid out exactly as the vertex buffer stores it: a
/// `models::Vertex` packed into 24 bytes from its 56.
///
/// A frame of forest reads fifteen million of these, so each byte left out is fifteen
/// megabytes the GPU does not fetch that frame. The position keeps its full precision. The
/// normal is a signed byte a part (half a degree, far finer than these rough surfaces
/// show). The colour is ten bits a channel of its square root, which spends the steps on
/// the dark colours where the eye tells them apart: a bark of 0.05 is stored to within one
/// part in eighty. The direction the part runs, which the grain of wood and bark is laid
/// along, is a signed byte a part like the normal, in the bytes beside the surface's.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ThingVertex {
  /// Where the corner is, in meters from the model's origin: x east, y up, z south.
  pub position: [f32; 3],
  /// The unit vector pointing out of the surface, each part as a signed byte of 127 to
  /// the whole, then how far the wind moves the corner, 0 (rooted) to 127 (free).
  pub normal_wind: [i8; 4],
  /// The colour: red, green and blue from the lowest bits up, ten bits each, each the
  /// square root of the channel's share of [`BRIGHTEST_COLOR`]; the top two bits unused.
  pub color: u32,
  /// What the corner is made of (`models::Surface::id`), then the direction the part runs
  /// there (`models::Vertex::along`), each part a signed byte of 127 to the whole stored
  /// as its bits: all three zero where the part has no direction. The shader reads the
  /// four bytes as unsigned and takes 256 off a part above 127.
  pub surface_along: [u8; 4],
}

/// A part of a unit vector, or a share from 0 to 1, as a signed byte.
fn signed_byte(part: f32) -> i8 {
  #[expect(
    clippy::cast_possible_truncation,
    reason = "clamped to a whole number from -127 to 127, which a signed byte holds"
  )]
  let steps = (part.clamp(-1.0, 1.0) * SEVEN_BITS).round() as i8;

  steps
}

/// One channel of a colour as ten bits of its square root.
fn ten_bits(channel: f32) -> u32 {
  let share = (channel.clamp(0.0, BRIGHTEST_COLOR) / BRIGHTEST_COLOR).sqrt();
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to a whole number from 0 to 1023"
  )]
  let steps = (share * TEN_BITS).round() as u32;

  steps
}

impl ThingVertex {
  /// Where each field goes in the shader. The location numbers must match `VertexInput` in
  /// things_shared.wgsl; locations 5 to 8 there are the instance's.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Snorm8x4, 2 => Unorm10_10_10_2, 3 => Uint8x4
  ];

  /// The vertex as the GPU stores it.
  #[must_use]
  pub fn of(vertex: &Vertex) -> Self {
    let [x, y, z] = vertex.normal;
    let [red, green, blue] = vertex.color.map(ten_bits);

    Self {
      position: vertex.position,
      normal_wind: [
        signed_byte(x),
        signed_byte(y),
        signed_byte(z),
        signed_byte(vertex.wind.clamp(0.0, 1.0)),
      ],
      color: red | (green << 10) | (blue << 20),
      surface_along: [
        vertex.surface.id(),
        signed_byte(vertex.along[0]).to_ne_bytes()[0],
        signed_byte(vertex.along[1]).to_ne_bytes()[0],
        signed_byte(vertex.along[2]).to_ne_bytes()[0],
      ],
    }
  }

  /// The direction the part runs as the shader unpacks it: each part from -1 to 1, all
  /// zero where the part has none.
  #[must_use]
  pub fn unpacked_along(&self) -> [f32; 3] {
    let [_, x, y, z] = self.surface_along;

    [x, y, z].map(|byte| f32::from(i8::from_ne_bytes([byte])) / SEVEN_BITS)
  }

  /// The colour the shader unpacks from this vertex: linear red, green and blue.
  #[must_use]
  pub fn unpacked_color(&self) -> [f32; 3] {
    [0_u32, 10, 20].map(|shift| {
      // Ten bits: at most 1023, which a float holds exactly.
      let steps = u16::try_from((self.color >> shift) & 0x3ff).unwrap_or(0);
      let share = f32::from(steps) / TEN_BITS;

      share * share * BRIGHTEST_COLOR
    })
  }
}
