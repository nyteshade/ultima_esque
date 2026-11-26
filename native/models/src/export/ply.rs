//! A model as a PLY file with vertex colours, which Blender, MeshLab and most viewers
//! open as they are.

use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

use rules::color::Rgb;

use crate::mesh::Mesh;
use crate::model::Model;

/// The largest value of a colour byte.
const BYTE_MAX: f64 = 255.0;

/// The exponent that takes linear light to roughly what a screen expects, as one over
/// the usual display gamma of 2.2. A viewer shows PLY colours as they are, so they are
/// written encoded; the exact sRGB curve is not needed to judge a model by eye.
const DISPLAY_EXPONENT: f64 = 1.0 / 2.2;

/// A colour in linear light as three bytes a viewer shows directly.
fn display_bytes(color: Rgb) -> [u8; 3] {
  color.map(|channel| {
    let encoded = channel.clamp(0.0, 1.0).powf(DISPLAY_EXPONENT) * BYTE_MAX;

    // The value is clamped to a byte's range before the conversion.
    u8::try_from(crate::number::nearest(encoded)).unwrap_or(u8::MAX)
  })
}

/// The whole model (solid, sheets and moving parts in their resting places) as the text
/// of an ASCII PLY file: positions, normals, colours as bytes and the surface number as
/// a `material` property per vertex. The model's own axes are kept: y is up.
#[must_use]
pub fn ply_bytes(model: &Model) -> Vec<u8> {
  let meshes: Vec<&Mesh> = [&model.solid, &model.sheets]
    .into_iter()
    .chain(
      model
        .moving
        .iter()
        .flat_map(|part| [&part.mesh, &part.sheets]),
    )
    .collect();
  let vertices: usize = meshes.iter().map(|mesh| mesh.vertices.len()).sum();
  let faces: usize = meshes.iter().map(|mesh| mesh.triangle_count()).sum();
  let mut text = String::new();

  // Writing to a String cannot fail, so the results are dropped.
  let _ = write!(
    text,
    "ply\nformat ascii 1.0\nelement vertex {vertices}\nproperty float x\nproperty float y\n\
     property float z\nproperty float nx\nproperty float ny\nproperty float nz\n\
     property uchar red\nproperty uchar green\nproperty uchar blue\nproperty uchar material\n\
     element face {faces}\nproperty list uchar uint vertex_indices\nend_header\n"
  );

  for vertex in meshes.iter().flat_map(|mesh| &mesh.vertices) {
    let [x, y, z] = vertex.position;
    let [nx, ny, nz] = vertex.normal;
    let [red, green, blue] = display_bytes(vertex.color.map(f64::from));
    let _ = writeln!(
      text,
      "{x} {y} {z} {nx} {ny} {nz} {red} {green} {blue} {}",
      vertex.surface.id()
    );
  }

  let mut first = 0;

  for mesh in meshes {
    for triangle in mesh.indices.as_chunks::<3>().0 {
      let _ = writeln!(
        text,
        "3 {} {} {}",
        first + crate::number::place(triangle[0]),
        first + crate::number::place(triangle[1]),
        first + crate::number::place(triangle[2])
      );
    }

    first += mesh.vertices.len();
  }

  text.into_bytes()
}

/// Writes the model to `path` as a PLY file, making the folder if it is missing.
///
/// # Errors
///
/// Whatever the file system reports when the folder cannot be made or the file written.
pub fn write_ply(model: &Model, path: &Path) -> io::Result<()> {
  if let Some(folder) = path.parent() {
    fs::create_dir_all(folder)?;
  }

  fs::write(path, ply_bytes(model))
}
