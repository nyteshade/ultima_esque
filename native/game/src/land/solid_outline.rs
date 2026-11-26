//! One solid outline of a thing that stands on the land, where the thing is drawn.

use models::{Collider, ColliderShape, Vec3};
use render::PlacedThing;

use super::solid_walker::Walker;

/// One outline of one thing a chunk draws, as a walker meets it: the model's own
/// collider turned, scaled and set down exactly as the thing itself is; or the outline
/// of ground the land has built there (a floor, a plinth, a step).
///
/// Its place is in meters from the north-west corner of the chunk the thing stands in,
/// and its heights are in meters above sea level, as the thing's are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolidOutline {
  /// The outline, where the thing stands.
  pub collider: Collider,
  /// Which thing of the chunk it belongs to: a position in `ChunkThings::things`. `None`
  /// for built ground, which `BuiltGround` lists beside the things.
  pub thing: Option<u32>,
}

/// How far a thing is turned about the vertical, in radians, the way `Collider::placed`
/// turns: the bearing its turn carries the model's south (+z) to. A thing tipped off the
/// vertical is solid where it would stand upright.
fn turn_about_vertical(thing: &PlacedThing) -> f64 {
  let [x, y, z, w] = thing.turn.map(f64::from);

  // Where the quaternion carries (0, 0, 1): its east and south parts.
  (2.0 * (x * z + w * y)).atan2(1.0 - 2.0 * (x * x + y * y))
}

impl SolidOutline {
  /// The outline `collider` of a model, for the `index`th thing of a chunk, drawn from
  /// that model as `thing` says.
  #[must_use]
  pub fn of_thing(collider: &Collider, thing: &PlacedThing, index: u32) -> Self {
    let scale = f64::from(thing.scale);
    let [east, up, south] = thing.place.map(f64::from);
    let scaled = Collider {
      x: collider.x * scale,
      z: collider.z * scale,
      base: collider.base * scale,
      height: collider.height * scale,
      shape: match collider.shape {
        ColliderShape::Round { radius } => ColliderShape::Round {
          radius: radius * scale,
        },
        ColliderShape::Rect {
          half_width,
          half_depth,
        } => ColliderShape::Rect {
          half_width: half_width * scale,
          half_depth: half_depth * scale,
        },
      },
      ..*collider
    };

    Self {
      collider: scaled.placed(turn_about_vertical(thing), Vec3::new(east, up, south)),
      thing: Some(index),
    }
  }

  /// Height of its top, in meters above sea level.
  #[must_use]
  pub fn top(&self) -> f64 {
    self.collider.base + self.collider.height
  }

  /// Whether `walker` with its feet `feet` meters above sea level can step onto this:
  /// its top is no higher than the walker's knee.
  #[must_use]
  pub fn low_for(&self, feet: f64, walker: &Walker) -> bool {
    self.top() <= feet + walker.knee
  }

  /// Whether this bears `walker` standing with its middle at (`x`, `z`), in the
  /// outline's own chunk's meters, and its feet `feet` meters above sea level: the
  /// point is over it and its top is low enough to step onto.
  #[must_use]
  pub fn bears(&self, x: f64, z: f64, feet: f64, walker: &Walker) -> bool {
    self.low_for(feet, walker) && self.collider.blocks(x, z, 0.0)
  }

  /// Whether `walker`, its middle at (`x`, `z`) in the outline's own chunk's meters and
  /// its feet `feet` meters above sea level, is stopped by this: its round column runs
  /// into the outline, which is neither low enough to step over nor high enough to walk
  /// under.
  #[must_use]
  pub fn stops(&self, x: f64, z: f64, feet: f64, walker: &Walker) -> bool {
    !self.low_for(feet, walker)
      && self.collider.base < feet + walker.height
      && self.collider.blocks(x, z, walker.radius)
  }

  /// The shortest way out for a walker of `radius` meters whose middle is at (`x`, `z`)
  /// inside the outline: how far east and south to go to stand just clear of it. The
  /// outline is the one `Collider::blocks` tests: a circle grown by the walker's radius,
  /// or a rectangle grown by it on every side.
  #[must_use]
  pub fn way_out(&self, x: f64, z: f64, radius: f64) -> [f64; 2] {
    let collider = &self.collider;
    let local = Vec3::new(x - collider.x, 0.0, z - collider.z).turned_y(-collider.turn);
    let out = match collider.shape {
      ColliderShape::Round { radius: own } => {
        let from_middle = local.length();

        if from_middle > 0.0 {
          local * ((own + radius - from_middle) / from_middle)
        } else {
          // At the very middle every way out is as short: east.
          Vec3::new(own + radius, 0.0, 0.0)
        }
      }
      ColliderShape::Rect {
        half_width,
        half_depth,
      } => {
        let across = half_width + radius - local.x.abs();
        let along = half_depth + radius - local.z.abs();

        if across < along {
          Vec3::new(across.copysign(local.x), 0.0, 0.0)
        } else {
          Vec3::new(0.0, 0.0, along.copysign(local.z))
        }
      }
    }
    .turned_y(collider.turn);

    [out.x, out.z]
  }
}
