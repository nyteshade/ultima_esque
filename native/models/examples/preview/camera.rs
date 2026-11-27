//! Where a scene is looked at from, and how points land in the picture.

use models::Vec3;

use crate::number::to_f64;

/// The nearest a point may be to a standing camera and still be drawn, in metres: five
/// centimetres, nearer than a face ever comes to a wall.
const NEAR: f64 = 0.05;

/// How a camera turns distance into size.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Lens {
  /// No perspective: `scale` pixels to the metre at every distance. For looking at a
  /// model as a drawing.
  Flat {
    /// Pixels per metre.
    scale: f64,
  },
  /// Perspective, as an eye sees: `focal` pixels across for a thing as wide as it is far.
  Deep {
    /// Pixels a metre covers at one metre's distance.
    focal: f64,
  },
}

/// A camera: where it stands, which way it looks and how large its picture is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Camera {
  /// Where the camera stands.
  pub(crate) eye: Vec3,
  /// The picture's right, as a direction in the scene.
  pub(crate) right: Vec3,
  /// The picture's up.
  pub(crate) up: Vec3,
  /// From the camera into the scene.
  pub(crate) into: Vec3,
  /// Flat or with perspective.
  lens: Lens,
  /// Width of the picture, in pixels.
  pub(crate) width: usize,
  /// Height of the picture, in pixels.
  pub(crate) height: usize,
  /// Nothing above this height is drawn, in metres; infinite to draw everything.
  pub(crate) cut: f64,
}

/// The three directions of a picture taken from a compass bearing and a height above
/// level, both in degrees: right, up the picture, and from the camera into the scene.
/// Bearing 0 stands to the south (looking at a model's front), 90 to the east; pitch 90
/// looks straight down.
pub(crate) fn orbit_axes(yaw: f64, pitch: f64) -> (Vec3, Vec3, Vec3) {
  let (yaw, pitch) = (yaw.to_radians(), pitch.to_radians());
  let toward_camera = Vec3::new(
    yaw.sin() * pitch.cos(),
    pitch.sin(),
    yaw.cos() * pitch.cos(),
  );
  // Looking straight down there is no "right" square to the vertical; take the one a
  // level camera at this bearing would have.
  let right = Vec3::Y
    .cross(toward_camera)
    .unit_or(Vec3::new(yaw.cos(), 0.0, -yaw.sin()));

  (right, toward_camera.cross(right), -toward_camera)
}

impl Camera {
  /// A flat camera with the given axes that fits `points` into `fill` of a picture
  /// `width` by `height` pixels, at no more than `most_scale` pixels to the metre.
  pub(crate) fn fitted(
    (right, up, into): (Vec3, Vec3, Vec3),
    points: impl Iterator<Item = Vec3>,
    (width, height): (usize, usize),
    fill: f64,
    most_scale: f64,
  ) -> Self {
    let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);

    for point in points {
      for (axis, direction) in [right, up, into].into_iter().enumerate() {
        low[axis] = low[axis].min(point.dot(direction));
        high[axis] = high[axis].max(point.dot(direction));
      }
    }

    if low[0] > high[0] {
      (low, high) = ([0.0; 3], [1.0; 3]);
    }

    let span = |axis: usize| (high[axis] - low[axis]).max(f64::MIN_POSITIVE);
    let scale = ((to_f64(width) / span(0)).min(to_f64(height) / span(1)) * fill).min(most_scale);
    let eye = right * f64::midpoint(low[0], high[0])
      + up * f64::midpoint(low[1], high[1])
      + into * (low[2] - 1.0);

    Self {
      eye,
      right,
      up,
      into,
      lens: Lens::Flat { scale },
      width,
      height,
      cut: f64::INFINITY,
    }
  }

  /// A camera with perspective standing at `eye` and looking along `toward`, seeing
  /// `field` degrees from the top of the picture to its foot.
  pub(crate) fn standing(
    eye: Vec3,
    toward: Vec3,
    field: f64,
    (width, height): (usize, usize),
  ) -> Self {
    let into = toward.unit_or(-Vec3::Z);
    let right = into.cross(Vec3::Y).unit_or(Vec3::X);

    Self {
      eye,
      right,
      up: right.cross(into),
      into,
      lens: Lens::Deep {
        focal: to_f64(height) / 2.0 / (field.to_radians() / 2.0).tan(),
      },
      width,
      height,
      cut: f64::INFINITY,
    }
  }

  /// The same camera, drawing nothing above `cut` metres.
  pub(crate) fn cut_at(self, cut: f64) -> Self {
    Self { cut, ..self }
  }

  /// True for a camera with perspective.
  pub(crate) fn is_deep(&self) -> bool {
    matches!(self.lens, Lens::Deep { .. })
  }

  /// Pixels per metre of a flat camera; zero for one with perspective.
  pub(crate) fn scale(&self) -> f64 {
    match self.lens {
      Lens::Flat { scale } => scale,
      Lens::Deep { .. } => 0.0,
    }
  }

  /// A point of the scene in the camera's own axes: metres right, up and into the scene.
  pub(crate) fn seen(&self, point: Vec3) -> Vec3 {
    let from_eye = point - self.eye;

    Vec3::new(
      from_eye.dot(self.right),
      from_eye.dot(self.up),
      from_eye.dot(self.into),
    )
  }

  /// The nearest depth this camera draws, in metres: nothing is too near a flat one.
  pub(crate) fn nearest(&self) -> f64 {
    match self.lens {
      Lens::Flat { .. } => f64::NEG_INFINITY,
      Lens::Deep { .. } => NEAR,
    }
  }

  /// Where a point given in the camera's axes lands: pixels across and down the
  /// picture, and one over its depth for a camera with perspective (1 for a flat one).
  pub(crate) fn landed(&self, seen: Vec3) -> (f64, f64, f64) {
    let (half_width, half_height) = (to_f64(self.width) / 2.0, to_f64(self.height) / 2.0);

    match self.lens {
      Lens::Flat { scale } => (
        half_width + seen.x * scale,
        half_height - seen.y * scale,
        1.0,
      ),
      Lens::Deep { focal } => {
        let shrink = focal / seen.z.max(NEAR);

        (
          half_width + seen.x * shrink,
          half_height - seen.y * shrink,
          1.0 / seen.z.max(NEAR),
        )
      }
    }
  }

  /// The pixel a point of the scene lands on and its depth, or `None` if it is outside
  /// the picture or behind the camera.
  pub(crate) fn spot(&self, point: Vec3) -> Option<(usize, f64)> {
    let seen = self.seen(point);

    if seen.z < self.nearest() {
      return None;
    }

    let (x, y, _) = self.landed(seen);

    if x < 0.0 || y < 0.0 || x >= to_f64(self.width) || y >= to_f64(self.height) {
      return None;
    }

    Some((
      crate::number::to_usize(y) * self.width + crate::number::to_usize(x),
      seen.z,
    ))
  }

  /// The direction from a point of the scene toward the camera.
  pub(crate) fn toward(&self, point: Vec3) -> Vec3 {
    match self.lens {
      Lens::Flat { .. } => -self.into,
      Lens::Deep { .. } => (self.eye - point).unit_or(-self.into),
    }
  }

  /// The direction a pixel looks along.
  pub(crate) fn ray(&self, column: usize, row: usize) -> Vec3 {
    match self.lens {
      Lens::Flat { .. } => self.into,
      Lens::Deep { focal } => {
        let across = (to_f64(column) + 0.5 - to_f64(self.width) / 2.0) / focal;
        let down = (to_f64(row) + 0.5 - to_f64(self.height) / 2.0) / focal;

        (self.into + self.right * across - self.up * down).unit_or(self.into)
      }
    }
  }
}
