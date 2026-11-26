//! Where a model is solid to someone walking.

use crate::math::Vec3;

/// The outline of something solid, seen from above.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColliderShape {
  /// A rectangle, `half_width` each way along its own x and `half_depth` along its own
  /// z, in metres.
  Rect {
    /// Half its size along its own x.
    half_width: f64,
    /// Half its size along its own z.
    half_depth: f64,
  },
  /// A circle of `radius` metres.
  Round {
    /// Its radius.
    radius: f64,
  },
}

/// One solid thing as the game's collision sees it: an outline on the ground and the
/// span of heights it fills. Plain data, in the model's own space, so collision reads the
/// same plan the picture is drawn from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Collider {
  /// The middle of the outline: metres east.
  pub x: f64,
  /// The middle of the outline: metres south.
  pub z: f64,
  /// How far the outline is turned about the vertical, in radians (a quarter turn
  /// carries its +z to +x).
  pub turn: f64,
  /// The outline.
  pub shape: ColliderShape,
  /// Height of its underside above the model's origin, in metres.
  pub base: f64,
  /// How tall it is, in metres. Something lower than a knee can be stepped over.
  pub height: f64,
}

impl Collider {
  /// A rectangle square to the axes, standing on the ground.
  #[must_use]
  pub fn rect(x: f64, z: f64, half_width: f64, half_depth: f64, height: f64) -> Self {
    Self {
      x,
      z,
      turn: 0.0,
      shape: ColliderShape::Rect {
        half_width,
        half_depth,
      },
      base: 0.0,
      height,
    }
  }

  /// A circle standing on the ground.
  #[must_use]
  pub fn round(x: f64, z: f64, radius: f64, height: f64) -> Self {
    Self {
      x,
      z,
      turn: 0.0,
      shape: ColliderShape::Round { radius },
      base: 0.0,
      height,
    }
  }

  /// The collider after its model is turned by `turn` radians about the vertical and
  /// then moved by `by`.
  #[must_use]
  pub fn placed(&self, turn: f64, by: Vec3) -> Self {
    let middle = Vec3::new(self.x, 0.0, self.z).turned_y(turn) + by;

    Self {
      x: middle.x,
      z: middle.z,
      turn: self.turn + turn,
      base: self.base + by.y,
      ..*self
    }
  }

  /// Half the size, along x and along z, of the box square to the axes that holds the
  /// outline.
  #[must_use]
  pub fn half_extent(&self) -> (f64, f64) {
    match self.shape {
      ColliderShape::Round { radius } => (radius, radius),
      ColliderShape::Rect {
        half_width,
        half_depth,
      } => {
        let (sin, cos) = (self.turn.sin().abs(), self.turn.cos().abs());

        (
          half_width * cos + half_depth * sin,
          half_width * sin + half_depth * cos,
        )
      }
    }
  }

  /// True when the point (`x`, `z`) is inside the outline grown by `margin` metres all
  /// round (the walker's own radius).
  #[must_use]
  pub fn blocks(&self, x: f64, z: f64, margin: f64) -> bool {
    // Bring the point into the outline's own frame.
    let local = Vec3::new(x - self.x, 0.0, z - self.z).turned_y(-self.turn);

    match self.shape {
      ColliderShape::Round { radius } => local.length() < radius + margin,
      ColliderShape::Rect {
        half_width,
        half_depth,
      } => local.x.abs() < half_width + margin && local.z.abs() < half_depth + margin,
    }
  }

  /// True when the boxes square to the axes that hold the two outlines overlap by more
  /// than `slack` metres, and their heights overlap too. Exact for rectangles turned by
  /// whole quarter turns; for anything else it may report an overlap that is only near.
  #[must_use]
  pub fn overlaps(&self, other: &Self, slack: f64) -> bool {
    let (mine, theirs) = (self.half_extent(), other.half_extent());

    (self.x - other.x).abs() < mine.0 + theirs.0 - slack
      && (self.z - other.z).abs() < mine.1 + theirs.1 - slack
      && self.base < other.base + other.height
      && other.base < self.base + self.height
  }

  /// The outline's middle, its corners and the middles of its sides (eight points round
  /// a circle), as (x, z): the points [`Collider::intrudes`] tries.
  fn probes(&self) -> Vec<(f64, f64)> {
    let (half_width, half_depth) = match self.shape {
      ColliderShape::Round { radius } => (radius, radius),
      ColliderShape::Rect {
        half_width,
        half_depth,
      } => (half_width, half_depth),
    };
    let round = matches!(self.shape, ColliderShape::Round { .. });
    let mut points = vec![(self.x, self.z)];

    for (across, along) in [
      (-1.0, -1.0),
      (0.0, -1.0),
      (1.0, -1.0),
      (1.0, 0.0),
      (1.0, 1.0),
      (0.0, 1.0),
      (-1.0, 1.0),
      (-1.0, 0.0),
    ] {
      // A circle's "corners" are pulled in onto its rim.
      let rim = if round && across != 0.0 && along != 0.0 {
        std::f64::consts::FRAC_1_SQRT_2
      } else {
        1.0
      };
      let local =
        Vec3::new(across * half_width * rim, 0.0, along * half_depth * rim).turned_y(self.turn);

      points.push((self.x + local.x, self.z + local.z));
    }

    points
  }

  /// True when the two outlines run into each other by more than `slack` metres and
  /// their heights overlap: when either holds the middle, a corner or the middle of a
  /// side of the other. Exact enough for furniture against walls and against other
  /// furniture, whichever way either is turned; two long thin outlines crossed like an X
  /// would slip through, and nothing here is laid out that way.
  #[must_use]
  pub fn intrudes(&self, other: &Self, slack: f64) -> bool {
    let apart = self.base >= other.base + other.height || other.base >= self.base + self.height;

    !apart
      && (self
        .probes()
        .iter()
        .any(|&(x, z)| other.blocks(x, z, -slack))
        || other
          .probes()
          .iter()
          .any(|&(x, z)| self.blocks(x, z, -slack)))
  }
}
