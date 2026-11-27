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

impl Extent {
  /// The room of a piece `width` by `depth` metres and `height` tall that stands on the
  /// floor.
  pub(super) fn floor(width: f64, depth: f64, height: f64) -> Self {
    Self {
      half_width: width / 2.0,
      half_depth: depth / 2.0,
      height,
      standing: Standing::Floor,
    }
  }

  /// The room of a round piece `radius` metres about its middle and `height` tall that
  /// stands on the floor.
  pub(super) fn round(radius: f64, height: f64) -> Self {
    Self::floor(radius * 2.0, radius * 2.0, height)
  }

  /// The same room, for a piece that stands another way.
  pub(super) fn standing(self, standing: Standing) -> Self {
    Self { standing, ..self }
  }
}
