//! A small software rasteriser: enough to look at a model without a GPU.

use models::{Mesh, Surface, Vec3};

use crate::view::View;

/// Colour of the picture's background: a light grey in linear light, against which both
/// pale stone and dark timber show.
const BACKGROUND: [f64; 3] = [0.58, 0.62, 0.68];

/// The share of full light every surface gets whichever way it faces: enough to read
/// shapes in shadow.
const AMBIENT: f64 = 0.38;

/// The share of full light a surface gets when it faces the sun squarely, on top of
/// [`AMBIENT`].
const SUNLIGHT: f64 = 0.72;

/// How much dimmer a face seen from behind is drawn: the inside of a wall seen through
/// a cut, so inside and outside can be told apart.
const BACK_FACE: f64 = 0.8;

/// The direction the sun shines from, in the picture's own axes (right, up, toward the
/// camera): over the viewer's left shoulder.
const SUN: Vec3 = Vec3::new(-0.45, 0.65, 0.6);

/// The exponent that takes linear light to what a screen expects: one over the usual
/// display gamma of 2.2.
const DISPLAY_EXPONENT: f64 = 1.0 / 2.2;

/// The largest value of a colour byte.
const BYTE_MAX: f64 = 255.0;

/// A picture being drawn: colour and depth for every pixel.
pub(crate) struct Raster {
  /// Width, in pixels.
  width: usize,
  /// Height, in pixels.
  height: usize,
  /// Linear colour per pixel, row by row from the top.
  color: Vec<[f64; 3]>,
  /// Distance into the scene of what each pixel shows; infinite where nothing is drawn.
  depth: Vec<f64>,
}

/// One corner of a triangle, ready to draw.
#[derive(Clone, Copy)]
struct Corner {
  /// Across the picture, in pixels.
  x: f64,
  /// Down the picture, in pixels.
  y: f64,
  /// Distance into the scene, in metres.
  depth: f64,
  /// Height in the model, in metres, for the cut.
  height: f64,
  /// Linear colour after lighting.
  color: [f64; 3],
}

impl Raster {
  /// An empty picture of the given size.
  pub(crate) fn new(width: usize, height: usize) -> Self {
    Self {
      width,
      height,
      color: vec![BACKGROUND; width * height],
      depth: vec![f64::INFINITY; width * height],
    }
  }

  /// Draws a mesh. `scale` is pixels per metre and `middle` the point of the model that
  /// lands in the middle of the picture.
  pub(crate) fn draw(&mut self, mesh: &Mesh, view: &View, scale: f64, middle: Vec3) {
    let (right, up, into) = view.axes();
    let sun = (right * SUN.x + up * SUN.y - into * SUN.z).unit_or(Vec3::Y);
    let (half_width, half_height) = (to_f64(self.width) / 2.0, to_f64(self.height) / 2.0);

    for triangle in mesh.indices.as_chunks::<3>().0 {
      let Some(corners) = triangle
        .iter()
        .map(|&at| {
          let vertex = mesh.vertices.get(usize::try_from(at).ok()?)?;
          let [x, y, z] = vertex.position.map(f64::from);
          let [nx, ny, nz] = vertex.normal.map(f64::from);
          let (point, normal) = (Vec3::new(x, y, z) - middle, Vec3::new(nx, ny, nz));
          let facing_camera = normal.dot(into) < 0.0;
          let lit = if facing_camera { normal } else { -normal }
            .dot(sun)
            .max(0.0);
          let light = if vertex.surface == Surface::Glow {
            1.0
          } else {
            (AMBIENT + SUNLIGHT * lit) * if facing_camera { 1.0 } else { BACK_FACE }
          };

          Some(Corner {
            x: half_width + point.dot(right) * scale,
            y: half_height - point.dot(up) * scale,
            depth: point.dot(into),
            height: y,
            color: vertex.color.map(|channel| f64::from(channel) * light),
          })
        })
        .collect::<Option<Vec<Corner>>>()
      else {
        continue;
      };

      self.fill(corners[0], corners[1], corners[2], view.cut);
    }
  }

  /// Fills one triangle, keeping for each pixel whatever is nearest the camera and below
  /// the cut.
  fn fill(&mut self, a: Corner, b: Corner, c: Corner, cut: f64) {
    let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);

    if area == 0.0 {
      return;
    }

    let clamp = |value: f64, most: usize| to_usize(value.clamp(0.0, to_f64(most)));
    let (left, across) = (
      clamp(a.x.min(b.x).min(c.x).floor(), self.width),
      clamp(a.x.max(b.x).max(c.x).ceil(), self.width),
    );
    let (top, down) = (
      clamp(a.y.min(b.y).min(c.y).floor(), self.height),
      clamp(a.y.max(b.y).max(c.y).ceil(), self.height),
    );

    for row in top..down {
      for column in left..across {
        let (x, y) = (to_f64(column) + 0.5, to_f64(row) + 0.5);
        let wa = ((b.x - x) * (c.y - y) - (b.y - y) * (c.x - x)) / area;
        let wb = ((c.x - x) * (a.y - y) - (c.y - y) * (a.x - x)) / area;
        let wc = 1.0 - wa - wb;

        if wa < 0.0 || wb < 0.0 || wc < 0.0 {
          continue;
        }

        let depth = a.depth * wa + b.depth * wb + c.depth * wc;
        let height = a.height * wa + b.height * wb + c.height * wc;
        let at = row * self.width + column;

        if height <= cut && depth < self.depth[at] {
          self.depth[at] = depth;
          self.color[at] = [0, 1, 2]
            .map(|channel| a.color[channel] * wa + b.color[channel] * wb + c.color[channel] * wc);
        }
      }
    }
  }

  /// The picture shrunk by `factor` each way (averaging the pixels that merge, which
  /// smooths its edges) as display bytes: red, green, blue per pixel, row by row.
  pub(crate) fn shrunk_bytes(&self, factor: usize) -> (u32, u32, Vec<u8>) {
    let (width, height) = (self.width / factor, self.height / factor);
    let mut bytes = Vec::with_capacity(width * height * 3);

    for row in 0..height {
      for column in 0..width {
        let mut sum = [0.0; 3];

        for dy in 0..factor {
          for dx in 0..factor {
            let pixel = self.color[(row * factor + dy) * self.width + column * factor + dx];

            for channel in 0..3 {
              sum[channel] += pixel[channel];
            }
          }
        }

        for channel in sum {
          let mean = channel / to_f64(factor * factor);
          let shown = mean.clamp(0.0, 1.0).powf(DISPLAY_EXPONENT) * BYTE_MAX;

          bytes.push(u8::try_from(to_usize(shown.round())).unwrap_or(u8::MAX));
        }
      }
    }

    (
      u32::try_from(width).unwrap_or(0),
      u32::try_from(height).unwrap_or(0),
      bytes,
    )
  }
}

/// A pixel count as a number to do arithmetic with.
#[expect(
  clippy::cast_precision_loss,
  reason = "picture sizes are far below 2^53"
)]
pub(crate) fn to_f64(count: usize) -> f64 {
  count as f64
}

/// A pixel coordinate, already clamped to the picture, as a position.
#[expect(
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  reason = "the value was clamped to the picture's size, which is not negative"
)]
fn to_usize(value: f64) -> usize {
  value.max(0.0) as usize
}
