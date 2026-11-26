//! The pieces of a prop, gathered before they are sized and painted.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Wind};
use crate::model::Model;
use crate::shape::Shape;

/// One piece waiting to be painted.
#[derive(Debug, Clone)]
struct Part {
  /// Its shape.
  shape: Shape,
  /// Its paint.
  paint: Paint,
  /// How its faces meet.
  shading: Shading,
  /// True when the wind moves it.
  blown: bool,
  /// True for a thin sheet, false for a closed solid.
  sheet: bool,
}

/// The pieces of one prop. A grower adds bare shapes; [`Parts::grown_to`] then scales the
/// whole plant to its height and paints it, so a prop is exactly as tall as its size says
/// however its curves fell.
#[derive(Debug, Clone, Default)]
pub(super) struct Parts {
  /// Every piece added so far.
  parts: Vec<Part>,
}

impl Parts {
  /// No pieces yet.
  pub(super) fn new() -> Self {
    Self::default()
  }

  /// Adds a closed solid. `blown` says whether the wind moves it.
  pub(super) fn solid(&mut self, shape: Shape, paint: Paint, shading: Shading, blown: bool) {
    self.parts.push(Part {
      shape,
      paint,
      shading,
      blown,
      sheet: false,
    });
  }

  /// Adds a thin sheet: a blade, a leaf, a frond. `blown` says whether the wind moves it.
  pub(super) fn sheet(&mut self, shape: Shape, paint: Paint, blown: bool) {
    self.parts.push(Part {
      shape,
      paint,
      shading: Shading::Soft,
      blown,
      sheet: true,
    });
  }

  /// The highest point of any piece, in metres.
  fn top(&self) -> f64 {
    self
      .parts
      .iter()
      .flat_map(|part| &part.shape.points)
      .fold(0.0, |top, point| point.y.max(top))
  }

  /// The model, scaled evenly about the origin so its top is `height` metres up. What
  /// the wind moves is held fast at the ground and free at the top.
  pub(super) fn grown_to(self, height: f64) -> Model {
    let top = self.top();
    let factor = if top > 0.0 { height / top } else { 1.0 };

    self.painted(factor, height)
  }

  /// The model as it was built, with nothing rescaled: for a stone, which is shaped to
  /// its size. What the wind moves is free at `height` metres up.
  pub(super) fn built(self, height: f64) -> Model {
    self.painted(1.0, height)
  }

  /// Paints every piece into a model after scaling it by `factor`.
  fn painted(self, factor: f64, height: f64) -> Model {
    let mut model = Model::new();
    let sway = Wind::Rising {
      foot: 0.0,
      top: height,
    };

    for part in self.parts {
      let paint = if part.blown {
        part.paint.blown(sway)
      } else {
        part.paint
      };
      let shape = part.shape.bent(|point: Vec3| point * factor);
      let mesh = if part.sheet {
        &mut model.sheets
      } else {
        &mut model.solid
      };

      mesh.add(&shape, &paint, part.shading);
    }

    model
  }
}
