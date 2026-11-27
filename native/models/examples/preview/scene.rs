//! Everything a picture is taken of: the model's triangles, the ground and the lamps.

use models::{Bounds, Frame, MarkerKind, Mesh, Model, Motion, Paint, Surface, Vec3};

/// How a triangle is lit and drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
  /// Lit by the sun and the sky on the side that faces out.
  Lit,
  /// A leaf: lit on both sides, and glowing a little with the sun behind it.
  Leaf,
  /// Gives its own light: drawn at its own colour.
  Glow,
  /// The ground the model stands on.
  Ground,
  /// The inside of a solid laid open by the cut: drawn dark, as a section is hatched.
  Section,
}

/// One triangle of the scene.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Face {
  /// Its corners, in metres.
  pub(crate) corners: [Vec3; 3],
  /// The way the surface faces at each corner.
  pub(crate) normals: [Vec3; 3],
  /// Linear colour at each corner.
  pub(crate) colors: [[f64; 3]; 3],
  /// How it is lit.
  pub(crate) kind: Kind,
  /// True for a sheet, seen from both sides; false for the skin of a solid, which the
  /// game draws from outside only.
  pub(crate) two_sided: bool,
}

/// A lamp or flame that lights what is round it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Lamp {
  /// Where it is.
  pub(crate) at: Vec3,
  /// Its linear colour times its power.
  pub(crate) light: [f64; 3],
}

/// How far the ground reaches beyond the model each way, as a multiple of the model's
/// largest measure: far enough that its edge is outside any picture taken from above.
const GROUND_REACH: f64 = 6.0;

/// The least the ground reaches from the model's middle, in metres: to the haze of a
/// picture taken standing, where a nearer edge would show as a line.
const GROUND_LEAST: f64 = 400.0;

/// How far under y = 0 the ground lies, in metres: a millimetre, so that paving and
/// thresholds built exactly at ground level are not lost in it.
const GROUND_UNDER: f64 = 0.001;

/// A scene to take pictures of.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Scene {
  /// Every triangle.
  pub(crate) faces: Vec<Face>,
  /// Every lamp.
  pub(crate) lamps: Vec<Lamp>,
  /// The box the model fits in, ground and figure left out.
  pub(crate) bounds: Bounds,
}

impl Scene {
  /// The scene of one model: its solids, its sheets, its moving parts and its lights.
  /// The moving parts are as they rest, or with every door swung wide if `doors_open`.
  pub(crate) fn of(model: &Model, doors_open: bool) -> Self {
    let mut scene = Self {
      faces: Vec::new(),
      lamps: Vec::new(),
      bounds: model.bounds().unwrap_or(Bounds {
        min: [0.0; 3],
        max: [1.0; 3],
      }),
    };

    scene.add(&model.solid, false);
    scene.add(&model.sheets, true);

    for part in &model.moving {
      let (mut mesh, mut sheets) = (Mesh::new(), Mesh::new());
      let swing = match part.motion {
        Motion::Door { swing } if doors_open => swing,
        _ => 0.0,
      };
      let frame = Frame::at(-part.pivot)
        .turned_about(part.axis, swing)
        .moved(part.pivot);

      mesh.append_placed(&part.mesh, &frame);
      sheets.append_placed(&part.sheets, &frame);
      scene.add(&mesh, false);
      scene.add(&sheets, true);
    }

    for marker in &model.markers {
      if let MarkerKind::Light { color, power, .. } = marker.kind {
        scene.lamps.push(Lamp {
          at: marker.at,
          light: Paint::new(color, Surface::Glow)
            .color
            .map(|channel| channel * power),
        });
      }
    }

    scene
  }

  /// Adds a mesh's triangles, as sheets if `two_sided`.
  pub(crate) fn add(&mut self, mesh: &Mesh, two_sided: bool) {
    for triangle in mesh.indices.as_chunks::<3>().0 {
      let corner = |at: usize| mesh.vertices.get(usize::try_from(triangle[at]).ok()?);
      let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else {
        continue;
      };
      let vector = |[x, y, z]: [f32; 3]| Vec3::new(f64::from(x), f64::from(y), f64::from(z));

      self.faces.push(Face {
        corners: [a, b, c].map(|vertex| vector(vertex.position)),
        normals: [a, b, c].map(|vertex| vector(vertex.normal)),
        colors: [a, b, c].map(|vertex| vertex.color.map(f64::from)),
        kind: match a.surface {
          Surface::Glow => Kind::Glow,
          Surface::Leaf => Kind::Leaf,
          _ => Kind::Lit,
        },
        two_sided,
      });
    }
  }

  /// Lays the ground under the model: one great square just under y = 0.
  pub(crate) fn lay_ground(&mut self) {
    let size = self.bounds.size();
    let reach = (size[0].max(size[1]).max(size[2]) * GROUND_REACH).max(GROUND_LEAST);
    let middle = Vec3::new(
      f64::midpoint(self.bounds.min[0], self.bounds.max[0]),
      -GROUND_UNDER,
      f64::midpoint(self.bounds.min[2], self.bounds.max[2]),
    );
    let corner = |east: f64, south: f64| middle + Vec3::new(east * reach, 0.0, south * reach);
    let [a, b, c, d] = [
      corner(-1.0, 1.0),
      corner(1.0, 1.0),
      corner(1.0, -1.0),
      corner(-1.0, -1.0),
    ];

    for corners in [[a, b, c], [a, c, d]] {
      self.faces.push(Face {
        corners,
        normals: [Vec3::Y; 3],
        colors: [[0.0; 3]; 3],
        kind: Kind::Ground,
        two_sided: false,
      });
    }
  }

  /// The eight corners of the model's box, none higher than `cut`.
  pub(crate) fn box_corners(&self, cut: f64) -> impl Iterator<Item = Vec3> + '_ {
    (0..8_usize).map(move |corner| {
      let pick = |axis: usize| {
        if corner >> axis & 1 == 0 {
          self.bounds.min[axis]
        } else {
          self.bounds.max[axis]
        }
      };

      Vec3::new(pick(0), pick(1).min(cut), pick(2))
    })
  }
}
