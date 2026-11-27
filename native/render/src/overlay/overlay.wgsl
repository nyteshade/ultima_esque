// The overlay: panels of text over the picture. Each quad is a panel's rounded,
// see-through plate, or one character lit cell by cell from its glyph's bits; both are
// blended over what is there. `Frame` and `frame` come from scene/frame.wgsl.
// GLYPH_COLUMNS and GLYPH_ROWS are written ahead of this text from the Rust constants of
// the same meaning (overlay/glyph_font.rs). Locations must match OverlayQuad::ATTRIBUTES.

struct QuadInput {
  // 0 to 3: the quad's corners as a triangle strip.
  @builtin(vertex_index) corner: u32,
  // Left, top, width and height, in pixels from the picture's top-left.
  @location(0) rect: vec4<f32>,
  // Linear colour and how opaque.
  @location(1) color: vec4<f32>,
  // Side of one glyph cell, in pixels; 0 for a plate.
  @location(2) cell: f32,
  // Radius of a plate's corners, in pixels.
  @location(3) radius: f32,
  // A glyph's lit cells: bit (row * GLYPH_COLUMNS + column) of the 64 the two words hold.
  @location(4) bits: vec2<u32>,
}

struct QuadOutput {
  @builtin(position) clip_position: vec4<f32>,
  // Where within the quad, in pixels from its top-left.
  @location(0) local: vec2<f32>,
  @location(1) @interpolate(flat) size: vec2<f32>,
  @location(2) @interpolate(flat) color: vec4<f32>,
  @location(3) @interpolate(flat) cell: f32,
  @location(4) @interpolate(flat) radius: f32,
  @location(5) @interpolate(flat) bits: vec2<u32>,
}

@vertex
fn vs_main(in: QuadInput) -> QuadOutput {
  let corner = vec2<f32>(f32(in.corner & 1u), f32(in.corner >> 1u));
  let local = corner * in.rect.zw;
  // Pixels run right and down from the top-left; clip space runs right and up from the centre.
  // The overlay is laid out in the screen's pixels, which the picture's may be fewer than.
  let across = (in.rect.xy + local) / (frame.viewport.xy * frame.lens.w);

  var out: QuadOutput;
  out.clip_position = vec4<f32>(across.x + across.x - 1.0, 1.0 - across.y - across.y, 0.0, 1.0);
  out.local = local;
  out.size = in.rect.zw;
  out.color = in.color;
  out.cell = in.cell;
  out.radius = in.radius;
  out.bits = in.bits;
  return out;
}

// How much of the pixel at `local` a rounded rectangle `size` pixels across covers, 0-1: a
// one-pixel ramp at its edge, so the corners are smooth.
fn plate_cover(local: vec2<f32>, size: vec2<f32>, radius: f32) -> f32 {
  let half = size * 0.5;
  let inset = abs(local - half) - (half - vec2<f32>(radius));
  let outside = length(max(inset, vec2<f32>(0.0))) + min(max(inset.x, inset.y), 0.0) - radius;

  return clamp(0.5 - outside, 0.0, 1.0);
}

// Whether the glyph cell at `cell` (column, row) is lit.
fn glyph_lit(cell: vec2<i32>, bits: vec2<u32>) -> bool {
  if cell.x < 0 || cell.x >= i32(GLYPH_COLUMNS) || cell.y < 0 || cell.y >= i32(GLYPH_ROWS) {
    return false;
  }

  let bit = u32(cell.y) * GLYPH_COLUMNS + u32(cell.x);
  let word = select(bits.x, bits.y, bit >= 32u);

  return ((word >> (bit % 32u)) & 1u) == 1u;
}

@fragment
fn fs_main(in: QuadOutput) -> @location(0) vec4<f32> {
  if in.cell > 0.0 {
    if !glyph_lit(vec2<i32>(floor(in.local / in.cell)), in.bits) {
      discard;
    }

    return in.color;
  }

  return vec4<f32>(in.color.rgb, in.color.a * plate_cover(in.local, in.size, in.radius));
}
