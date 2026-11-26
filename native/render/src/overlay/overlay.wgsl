// The overlay: one quad per character, lit cell by cell from the glyph's bits.
// `Frame` and `frame` come from scene/frame.wgsl. GLYPH_COLUMNS, GLYPH_ROWS, GLYPH_MARGIN,
// OVERLAY_INK and OVERLAY_PAPER are written ahead of this text from the Rust constants of the
// same meaning (overlay_renderer.rs). Locations must match GlyphInstance::ATTRIBUTES.

struct GlyphInput {
  // 0 to 3: the quad's corners as a triangle strip.
  @builtin(vertex_index) corner: u32,
  // Top-left of the character's plate, in pixels from the picture's top-left.
  @location(0) origin: vec2<f32>,
  // Side of one cell, in pixels.
  @location(1) cell: f32,
  // Bit (row * GLYPH_COLUMNS + column) is 1 for a lit cell.
  @location(2) bits: u32,
}

struct GlyphOutput {
  @builtin(position) clip_position: vec4<f32>,
  // Position within the plate, in cells from its top-left.
  @location(0) cells: vec2<f32>,
  @location(1) @interpolate(flat) bits: u32,
}

@vertex
fn vs_main(in: GlyphInput) -> GlyphOutput {
  let corner = vec2<f32>(f32(in.corner & 1u), f32(in.corner >> 1u));
  let plate = vec2<f32>(
    f32(GLYPH_COLUMNS + GLYPH_MARGIN + GLYPH_MARGIN),
    f32(GLYPH_ROWS + GLYPH_MARGIN + GLYPH_MARGIN),
  );
  let pixel = in.origin + corner * plate * in.cell;
  // Pixels run right and down from the top-left; clip space runs right and up from the centre.
  let across = pixel / frame.viewport.xy;

  var out: GlyphOutput;
  out.clip_position = vec4<f32>(across.x + across.x - 1.0, 1.0 - across.y - across.y, 0.0, 1.0);
  out.cells = corner * plate;
  out.bits = in.bits;
  return out;
}

@fragment
fn fs_main(in: GlyphOutput) -> @location(0) vec4<f32> {
  let cell = vec2<i32>(floor(in.cells)) - vec2<i32>(i32(GLYPH_MARGIN));
  let columns = i32(GLYPH_COLUMNS);
  let rows = i32(GLYPH_ROWS);
  var level = OVERLAY_PAPER;

  if cell.x >= 0 && cell.x < columns && cell.y >= 0 && cell.y < rows {
    let bit = u32(cell.y * columns + cell.x);

    if ((in.bits >> bit) & 1u) == 1u {
      level = OVERLAY_INK;
    }
  }

  return vec4<f32>(level, level, level, 1.0);
}
