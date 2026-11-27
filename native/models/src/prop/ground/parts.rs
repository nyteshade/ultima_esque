//! The pieces of a prop, gathered before they are sized and painted.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Wind};
use crate::model::Model;
use crate::number::{narrow, place};
use crate::shape::Shape;

/// One piece waiting to be painted.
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
  /// How bright each corner is against the paint, by where it is in the shape as it
  /// was added, if the piece is toned from point to point.
  tone: Option<Tone>,
  /// Which way the piece runs at each point of the shape as it was added, for its
  /// grain, if it bends.
  flow: Option<Flow>,
  /// True for a solid that stands for a mass of leaves and is lit as they are.
  leafy: bool,
}

/// A rule giving the brightness of a point of a piece against its paint: 1 is the
/// paint's own colour.
type Tone = Box<dyn Fn(Vec3) -> f64>;

/// A rule giving the direction a bending piece runs at a point of it.
type Flow = Box<dyn Fn(Vec3) -> Vec3>;

/// The pieces of one prop. A grower adds bare shapes; [`Parts::grown_to`] then scales the
/// whole plant to its height and paints it, so a prop is exactly as tall as its size says
/// however its curves fell.
#[derive(Default)]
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
      tone: None,
      flow: None,
      leafy: false,
    });
  }

  /// Adds a closed solid that the wind does not move, whose colour is the paint's made
  /// brighter or darker at each corner by `tone` of where the corner is: a pattern too
  /// fine to give each band its own piece.
  pub(super) fn toned_solid(
    &mut self,
    shape: Shape,
    paint: Paint,
    shading: Shading,
    tone: impl Fn(Vec3) -> f64 + 'static,
  ) {
    self.parts.push(Part {
      shape,
      paint,
      shading,
      blown: false,
      sheet: false,
      tone: Some(Box::new(tone)),
      flow: None,
      leafy: false,
    });
  }

  /// Adds a closed solid that stands for a mass of leaves from far off and is moved by
  /// the wind: its normals are leaned toward the sky as every leaf's are, so the mass is
  /// lit as the leaves it replaces, and `tone` makes it brighter or darker from point to
  /// point as [`Parts::toned_solid`]'s does.
  pub(super) fn leafy_solid(
    &mut self,
    shape: Shape,
    paint: Paint,
    shading: Shading,
    tone: impl Fn(Vec3) -> f64 + 'static,
  ) {
    self.parts.push(Part {
      shape,
      paint,
      shading,
      blown: true,
      sheet: false,
      tone: Some(Box::new(tone)),
      flow: None,
      leafy: true,
    });
  }

  /// Adds a closed solid that bends, such as a stem in a current: `flow` says which way
  /// it runs at each of its points, for the renderer to lay its grain along.
  pub(super) fn flowing_solid(
    &mut self,
    shape: Shape,
    paint: Paint,
    shading: Shading,
    blown: bool,
    flow: impl Fn(Vec3) -> Vec3 + 'static,
  ) {
    self.parts.push(Part {
      shape,
      paint,
      shading,
      blown,
      sheet: false,
      tone: None,
      flow: Some(Box::new(flow)),
      leafy: false,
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
      tone: None,
      flow: None,
      leafy: false,
    });
  }

  /// The low and high corners of the box every piece fits in, or `None` with no pieces.
  pub(super) fn reach(&self) -> Option<(Vec3, Vec3)> {
    let mut points = self.parts.iter().flat_map(|part| &part.shape.points);
    let first = *points.next()?;

    Some(points.fold((first, first), |(low, high), point| {
      (
        Vec3::new(low.x.min(point.x), low.y.min(point.y), low.z.min(point.z)),
        Vec3::new(
          high.x.max(point.x),
          high.y.max(point.y),
          high.z.max(point.z),
        ),
      )
    }))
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

  /// The model scaled evenly about the origin by `factor`, whatever its top then is: for
  /// a plant whose levels of detail do not all reach the same point, which must each be
  /// scaled alike. What the wind moves is free at `height` metres up.
  pub(super) fn grown_by(self, factor: f64, height: f64) -> Model {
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
      let mut shape = part.shape.bent(|point: Vec3| point * factor);

      if part.sheet {
        // A renderer lights a sheet by its own normal from both sides and never turns
        // it over, so a leaf whose face looked down or into the plant would be dark
        // from everywhere. Every triangle of a sheet is wound so that it faces up and
        // out of the plant.
        let points = &shape.points;

        for triangle in &mut shape.triangles {
          let corner = |at: usize| points.get(place(triangle[at])).copied();
          let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else {
            continue;
          };
          let middle = (a + b + c) * (1.0 / 3.0);
          let lit =
            Vec3::Y + Vec3::new(middle.x, 0.0, middle.z).unit_or(Vec3::ZERO) * SHEET_OUTWARD;

          if (b - a).cross(c - a).dot(lit) < 0.0 {
            triangle.swap(1, 2);
          }
        }
      }

      let mesh = if part.sheet {
        &mut model.sheets
      } else {
        &mut model.solid
      };

      let first = mesh.vertices.len();

      if let Some(flow) = &part.flow {
        mesh.add_along(&shape, &paint, part.shading, |point| {
          flow(point * (1.0 / factor))
        });
      } else {
        mesh.add(&shape, &paint, part.shading);
      }

      if part.sheet || part.leafy {
        // Every sheet's normal is then leaned toward the sky, as the light that
        // reaches a leaf through its neighbours does.
        for vertex in mesh.vertices.get_mut(first..).unwrap_or_default() {
          let [nx, ny, nz] = vertex.normal.map(f64::from);
          let normal = (Vec3::new(nx, ny, nz) + Vec3::Y * SHEET_SKYWARD).unit_or(Vec3::Y);

          vertex.normal = [narrow(normal.x), narrow(normal.y), narrow(normal.z)];
        }
      }

      if let (Some(tone), Some(added)) = (&part.tone, mesh.vertices.get_mut(first..)) {
        for vertex in added {
          let [x, y, z] = vertex.position.map(f64::from);
          let bright = tone(Vec3::new(x, y, z) * (1.0 / factor));

          vertex.color = vertex.color.map(|part| narrow(f64::from(part) * bright));
        }
      }
    }

    model
  }
}

/// How much the way out of the plant counts beside the way up when choosing which way
/// a sheet's triangles face: half, so a leaf on the plant's flank faces outward and
/// one on its top faces up.
const SHEET_OUTWARD: f64 = 0.5;

/// How far a sheet's normal is leaned toward the sky, as a share of its own length
/// added upward before it is made one long again: 0.6 turns a leaf standing on edge 31°
/// up, so that no leaf is lit only from the horizon.
const SHEET_SKYWARD: f64 = 0.6;
