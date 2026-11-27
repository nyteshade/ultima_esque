//! Modelled flesh and cloth: a skin drawn over oval sections, as a sculptor's figure or
//! a full sack is.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::number::{index, real};
use crate::shape::Shape;

/// The fewest sides a lofted skin may have and still enclose a volume.
const FEWEST_SIDES: usize = 3;

/// One oval section of a lofted body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Section {
  /// The middle of the section, in metres.
  pub(crate) at: Vec3,
  /// Half its width, as a vector along its own x.
  pub(crate) across: Vec3,
  /// Half its depth, as a vector along its own z.
  pub(crate) deep: Vec3,
}

impl Section {
  /// A level section at `at`: `across` metres to each side and `deep` metres to front
  /// and back, turned by `turn` radians about the vertical.
  pub(crate) fn level(at: Vec3, across: f64, deep: f64, turn: f64) -> Self {
    Self {
      at,
      across: (Vec3::X * across).turned_y(turn),
      deep: (Vec3::Z * deep).turned_y(turn),
    }
  }
}

/// A closed skin over `sections`, which are given from the foot upward (each section's
/// z-axis crossed with its x-axis points onward, as a level section's does upward). Both
/// ends close to a point at the end sections' middles. `relief` scales the radius of
/// section number `.0` at the angle `.1` radians round from its x-axis toward its
/// z-axis: 1 leaves the oval, more pushes the skin out into a fold.
pub(crate) fn loft(
  sections: &[Section],
  sides: usize,
  relief: impl Fn(usize, f64) -> f64,
) -> Shape {
  let sides = sides.max(FEWEST_SIDES);
  let mut shape = Shape::new();
  let (Some(first), Some(last)) = (sections.first(), sections.last()) else {
    return shape;
  };
  let foot = shape.point(first.at);

  for (number, section) in sections.iter().enumerate() {
    for side in 0..sides {
      let angle = TAU * real(side) / real(sides);
      let reach = relief(number, angle);

      shape.point(section.at + (section.across * angle.cos() + section.deep * angle.sin()) * reach);
    }
  }

  let top = shape.point(last.at);
  let around = index(sides);
  let ring = |number: usize, side: u32| 1 + index(number * sides) + side % around;

  for side in 0..around {
    shape.triangle(foot, ring(0, side), ring(0, side + 1));

    for number in 1..sections.len() {
      shape.quad(
        ring(number - 1, side),
        ring(number, side),
        ring(number, side + 1),
        ring(number - 1, side + 1),
      );
    }

    shape.triangle(
      ring(sections.len() - 1, side),
      top,
      ring(sections.len() - 1, side + 1),
    );
  }

  shape
}
