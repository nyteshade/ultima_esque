//! Puts a shader's text together: constants from Rust, shared declarations, then the shader.

use std::fmt::Write;

use crate::narrow::narrow;

/// A value a shader needs that is fixed in Rust. It reaches the shader as a WGSL `const` line
/// written from the Rust `const`, so the number is typed once (guideline rule 17).
#[derive(Debug, Clone)]
pub(crate) enum WgslConstant {
  /// An unsigned whole number: its WGSL name and its value.
  U32(&'static str, u32),
  /// A whole number a shader counts or loops with, as a WGSL `i32`: its name and its value.
  I32(&'static str, u32),
  /// A float: its WGSL name and its value.
  F32(&'static str, f32),
  /// A yes or no: its WGSL name and its value.
  Bool(&'static str, bool),
  /// Two floats, such as a size east and south: the WGSL name and the values.
  Vec2(&'static str, [f32; 2]),
  /// Three floats, such as a colour or a row of a matrix: the WGSL name and the values.
  Vec3(&'static str, [f32; 3]),
  /// A list of floats, such as a weight for each of several pictures: the WGSL name and the
  /// values. It becomes a fixed-size array of `f32` and, under the name with `_COUNT`
  /// added, its length as an `i32`.
  Floats(&'static str, Vec<f64>),
  /// The same for pairs, such as the stops of a fade, as an array of `vec2<f32>`.
  Pairs(&'static str, Vec<[f64; 2]>),
  /// The same for threes, as an array of `vec3<f32>`.
  Triples(&'static str, Vec<[f64; 3]>),
}

/// The WGSL `const` lines of a list of rows of floats: an array of `kind` and its length.
fn array_lines(name: &str, kind: &str, rows: &[&[f64]]) -> String {
  let count = rows.len();
  let listed: Vec<String> = rows
    .iter()
    .map(|row| {
      let parts: Vec<String> = row
        .iter()
        // `{:?}` always writes a decimal point or an exponent, which WGSL needs in a float.
        .map(|part| format!("{:?}", narrow(*part)))
        .collect();

      // A lone float is written as it is; a pair or a three is wrapped in its vector.
      if let [only] = parts.as_slice() {
        only.clone()
      } else {
        format!("{kind}({})", parts.join(", "))
      }
    })
    .collect();

  format!(
    "const {name}: array<{kind}, {count}> = array<{kind}, {count}>({});\nconst {name}_COUNT: \
     i32 = {count};",
    listed.join(", ")
  )
}

/// Builds a shader module from generated `const` lines followed by each of `parts` in order.
/// A mistake in the WGSL is reported to the device's error handler, not raised as a panic.
pub(crate) fn shader_module(
  device: &wgpu::Device,
  label: &str,
  constants: &[WgslConstant],
  parts: &[&str],
) -> wgpu::ShaderModule {
  let mut text = String::new();

  for constant in constants {
    // Writing to a String cannot fail, so there is no error to return.
    let _ = match constant {
      WgslConstant::U32(name, value) => writeln!(text, "const {name}: u32 = {value}u;"),
      WgslConstant::I32(name, value) => writeln!(text, "const {name}: i32 = {value};"),
      // `{:?}` always writes a decimal point or an exponent, which WGSL needs in a float.
      WgslConstant::F32(name, value) => writeln!(text, "const {name}: f32 = {value:?};"),
      WgslConstant::Bool(name, value) => writeln!(text, "const {name}: bool = {value};"),
      WgslConstant::Vec2(name, [x, y]) => {
        writeln!(text, "const {name}: vec2<f32> = vec2<f32>({x:?}, {y:?});")
      }
      WgslConstant::Vec3(name, [x, y, z]) => writeln!(
        text,
        "const {name}: vec3<f32> = vec3<f32>({x:?}, {y:?}, {z:?});"
      ),
      WgslConstant::Floats(name, floats) => {
        let rows: Vec<&[f64]> = floats.iter().map(std::slice::from_ref).collect();

        writeln!(text, "{}", array_lines(name, "f32", &rows))
      }
      WgslConstant::Pairs(name, pairs) => {
        let rows: Vec<&[f64]> = pairs.iter().map(<[f64; 2]>::as_slice).collect();

        writeln!(text, "{}", array_lines(name, "vec2<f32>", &rows))
      }
      WgslConstant::Triples(name, triples) => {
        let rows: Vec<&[f64]> = triples.iter().map(<[f64; 3]>::as_slice).collect();

        writeln!(text, "{}", array_lines(name, "vec3<f32>", &rows))
      }
    };
  }

  for part in parts {
    text.push_str(part);
    text.push('\n');
  }

  device.create_shader_module(wgpu::ShaderModuleDescriptor {
    label: Some(label),
    source: wgpu::ShaderSource::Wgsl(text.into()),
  })
}
