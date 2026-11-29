//! Every part of a figure in one mesh.

use models::{Bone, HairStyle, LifeKind, LifeMesh, LifePiece, rest_offsets};
use rules::character::{Figure, Material};
use rules::color::srgb_to_linear;

use super::figure_vertex::FigureVertex;
use super::solid::Solid;
use crate::narrow::narrow;
use crate::render_error::RenderError;

/// Where a corner is, in meters from the SECOND joint it follows: its place from the first
/// joint's pivot, moved by the distance between the two pivots. A joint's matrix takes a
/// point given from its own pivot, so a corner that follows two joints needs its place from
/// each of them; the two differ by the distance between the pivots, which is the difference
/// of the joints' rest offsets.
fn from_other_joint(rest: &[models::Vec3], vertex: &models::LifeVertex) -> [f32; 3] {
  let first = rest
    .get(usize::from(vertex.bone))
    .copied()
    .unwrap_or_default();
  let other = rest
    .get(usize::from(vertex.bone_b))
    .copied()
    .unwrap_or_default();
  let [x, y, z] = vertex.position;

  [
    narrow(f64::from(x) + first.x - other.x),
    narrow(f64::from(y) + first.y - other.y),
    narrow(f64::from(z) + first.z - other.z),
  ]
}

/// The traveller's eyes, as sRGB bytes: a mid brown, as most people of a northern country
/// have.
const TRAVELLER_EYES: [u8; 3] = [0x5a, 0x3f, 0x28];

/// The traveller's own number, which picks the head's proportions and the hair style the
/// traveller wears.
const TRAVELLER_NUMBER: u64 = 0;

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
    Self::of_parts(figure)
  }

  /// The traveller the player walks the world as: the person of `models::LifeKind` at its
  /// nearest step of detail, in the traveller's own colours (`rules::character::Material`,
  /// the browser's palette), with a cloak and the kit of satchel and lantern.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`] if the person has more corners than 16-bit vertex
  /// numbers reach. It has about ten thousand.
  pub fn traveller() -> Result<Self, RenderError> {
    // The traveller is person 0, a man, whose hair is the crop.
    let style = HairStyle::of(TRAVELLER_NUMBER, false);
    let model = LifeKind::Person.model(1.0, style.number());
    let Some(near) = model.rungs.first() else {
      return Ok(Self {
        vertices: Vec::new(),
        indices: Vec::new(),
      });
    };
    // In the order of `models::Dye::SLOTS`: skin, hair, tunic, hose, cloak, the lantern,
    // and the traveller's own eye colour.
    let dyes = [
      Material::Skin,
      Material::Hair,
      Material::Tunic,
      Material::Hose,
      Material::Cloak,
      Material::LampGlass,
    ]
    .map(|material| srgb_to_linear(material.color()))
    .into_iter()
    .chain([srgb_to_linear(TRAVELLER_EYES)])
    .collect::<Vec<_>>();

    Self::of_living(
      &near.mesh,
      &model.bones,
      &dyes,
      LifePiece::mask(&[LifePiece::Cloak, LifePiece::Kit, style.piece()]),
    )
  }

  /// A living thing's mesh as the figure draws it: only the pieces in `pieces`
  /// (`LifePiece::mask`), each dyed corner's shading times its dye's colour from `dyes`
  /// (linear, in the order of `models::Dye::SLOTS`).
  ///
  /// # Errors
  ///
  /// As [`FigureMesh::traveller`].
  pub fn of_living(
    mesh: &LifeMesh,
    bones: &[Bone],
    dyes: &[[f64; 3]],
    pieces: u32,
  ) -> Result<Self, RenderError> {
    // A corner's place is given from its first joint's pivot, and a corner that follows two
    // joints needs its place from each of them. The two differ by the distance between the
    // pivots, which is the difference of the joints' rest offsets.
    let rest = rest_offsets(bones);
    let shown = |piece: u8| piece == 0 || pieces & (1 << (piece - 1)) != 0;
    let mut renumbered: Vec<Option<u16>> = Vec::with_capacity(mesh.vertices.len());
    let mut figure = Self {
      vertices: Vec::new(),
      indices: Vec::new(),
    };

    for vertex in &mesh.vertices {
      if !shown(vertex.piece) {
        renumbered.push(None);

        continue;
      }

      let number =
        u16::try_from(figure.vertices.len()).map_err(|_| RenderError::UnsupportedWorld {
          what: "a figure's vertex number",
          found: figure.vertices.len().to_string(),
          expected: "at most 65535",
        })?;
      let dye = usize::from(vertex.dye)
        .checked_sub(1)
        .and_then(|slot| dyes.get(slot));
      let color = match dye {
        Some(dye) => [0, 1, 2].map(|channel| vertex.color[channel] * narrow(dye[channel])),
        None => vertex.color,
      };

      renumbered.push(Some(number));
      figure.vertices.push(FigureVertex {
        position: vertex.position,
        normal: vertex.normal,
        color,
        joint: u32::from(vertex.bone),
        roughness: vertex.roughness,
        // A corner near a joint follows the joint above it and the one below at once, so
        // the surface bends over the joint instead of creasing at it. The townsperson's
        // mesh carries that blend, and the figure must keep it: without it the cloak's
        // corners over the shoulders snap from the body's joint to the cloak's own, and a
        // patch of the tunic shows through at the shoulder blade.
        joint_b: u32::from(vertex.bone_b),
        share_b: f32::from(vertex.weight_b) / 255.0,
        position_b: from_other_joint(&rest, vertex),
      });
    }

    for triangle in mesh.indices.as_chunks::<3>().0 {
      let corners = triangle.map(|corner| {
        usize::try_from(corner)
          .ok()
          .and_then(|at| renumbered.get(at).copied().flatten())
      });

      if let [Some(a), Some(b), Some(c)] = corners {
        figure.indices.extend([a, b, c]);
      }
    }

    Ok(figure)
  }

  /// The figure's own parts, as `rules::character` lists them: the browser's figure.
  fn of_parts(figure: &Figure) -> Result<Self, RenderError> {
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
          // The browser's figure is one solid per part, each on one joint.
          joint_b: joint,
          share_b: 0.0,
          position_b: [narrow(x + px), narrow(y + py), narrow(z + pz)],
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
