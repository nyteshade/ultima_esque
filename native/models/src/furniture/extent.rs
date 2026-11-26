//! The space a piece of furniture takes up.

/// How a piece stands in a room, which decides whether it is in a walker's way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
  /// Stands on the floor and cannot be walked through.
  Floor,
  /// Lies on the floor and is walked over: a rug.
  Flat,
  /// Hangs on a wall above head height or close against it: a sconce, a banner. Its
  /// back (its -z side) goes against the wall.
  Wall,
  /// Stands on top of another piece: a candle on a table. It is lifted to that height.
  Top,
}

/// The box a piece of furniture fits in, before it is turned: its own x is its width,
/// its own z its depth, its front faces +z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extent {
  /// Half its width, in metres.
  pub half_width: f64,
  /// Half its depth, in metres.
  pub half_depth: f64,
  /// Its height, in metres.
  pub height: f64,
  /// How it stands.
  pub standing: Standing,
}
