//! Every part of a figure in one mesh.

use rules::character::Figure;
use rules::color::srgb_to_linear;

use super::figure_vertex::FigureVertex;
use super::solid::Solid;
use crate::narrow::narrow;
use crate::render_error::RenderError;

/// A figure ready to upload: plain data, built without a GPU. Each vertex is given in the
/// frame of the joint it moves with, so posing the figure moves no vertex data, only the
/// joints.
#[derive(Debug, Clone, PartialEq)]
pub struct FigureMesh {
  /// The corners of every part.
  pub vertices: Vec<FigureVertex>,
  /// The triangles, three vertex numbers each, counter-clockwise seen from outside.
  pub indices: Vec<u16>,
}

impl FigureMesh {
  /// Builds the mesh of a figure from its parts: each part's form, moved to where the part
  /// hangs from its joint and turned as the part is turned, in the part's colour.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`] if the figure has more corners than 16-bit vertex
  /// numbers reach. The traveller has under two thousand.
  pub fn build(figure: &Figure) -> Result<Self, RenderError> {
    let mut mesh = Self {
      vertices: Vec::new(),
      indices: Vec::new(),
    };

    for part in &figure.parts {
      let solid = Solid::of(part.shape);
      let first = mesh.vertices.len();
      let color = srgb_to_linear(part.material.color()).map(narrow);
      let roughness = narrow(part.material.roughness());
      let (sin, cos) = part.turn_y.sin_cos();
      // A turn about the vertical axis, as `rotation.y` in three.js turns a mesh.
      let turned = |[x, y, z]: [f64; 3]| [x * cos + z * sin, y, z * cos - x * sin];
      // The joints of a figure number ten, so this never falls back.
      let joint = u32::try_from(part.joint.index()).unwrap_or(0);

      for (position, normal) in solid.positions.iter().zip(&solid.normals) {
        let [x, y, z] = turned(*position);
        let [px, py, pz] = part.position;

        mesh.vertices.push(FigureVertex {
          position: [narrow(x + px), narrow(y + py), narrow(z + pz)],
          normal: turned(*normal).map(narrow),
          color,
          joint,
          roughness,
        });
      }

      for corner in solid.triangles.iter().flatten() {
        let vertex = first + *corner as usize;

        mesh.indices.push(
          u16::try_from(vertex).map_err(|_| RenderError::UnsupportedWorld {
            what: "a figure's vertex number",
            found: vertex.to_string(),
            expected: "at most 65535",
          })?,
        );
      }
    }

    Ok(mesh)
  }
}
