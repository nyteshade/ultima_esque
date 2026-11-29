//! A person drawn orthographically into a depth buffer, at 2 mm a pixel, so that a
//! garment is measured as a picture rather than as a formula: which part of the person each
//! pixel shows, and where. The tests beside this file count the pixels.

use glam::{Mat4, Vec3};
use models::{LifeModel, rest_offsets};
use render::{LivingPose, narrow, rest_matrices};
use rules::character::{FigurePose, Gait, Stance, animate};

/// How wide one pixel of the picture is, in metres: 2 mm.
pub(crate) const PIXEL: f64 = 0.002;

/// How far either side of the middle a picture reaches, in metres: wide enough for the
/// cloak at its widest.
pub(crate) const SPAN: f64 = 0.62;

/// The heights a picture covers, in metres above the soles: from under the hands up past
/// the shoulders.
pub(crate) const LOW: f64 = 0.84;
/// See [`LOW`].
pub(crate) const HIGH: f64 = 1.56;

/// How far out the body's own trunk reaches at its widest, in metres: a picture pixel
/// further out than this in a front or back view is on an arm.
pub(crate) const ARM_OUTSIDE: f64 = 0.18;

/// The bones of the two arms, as places in a person's list: the shoulders and the elbows.
pub(crate) const ARMS: [usize; 4] = [5, 6, 7, 8];

/// The skin dye's number.
pub(crate) const SKIN: u8 = 1;

/// The tunic dye's number: the tunic and the sleeves are painted with it.
pub(crate) const TUNIC: u8 = 3;

/// The cloak's bone: the sheet hangs on its own bone, blended onto the body over the
/// shoulders; the collar is the body's.
pub(crate) const CLOAK_BONE: u8 = 9;

/// A figure standing still with nothing moving.
pub(crate) const AT_ATTENTION: FigurePose = FigurePose {
  body_lean: 0.0,
  body_sway: 0.0,
  body_lift: 0.0,
  legs: [[0.0; 2]; 2],
  arms: [[0.0; 3]; 2],
  cloak: 0.0,
};

/// What a pixel of the picture shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
  Skin,
  Tunic,
  Cloak,
  Other,
}

/// Which way a picture looks at the person: from the front, the back, or one side. The
/// person stands facing +z, so the front is seen from -z.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum View {
  Front,
  Back,
  Left,
  Right,
}

impl View {
  /// Every view a picture is taken from.
  pub(crate) const ALL: [Self; 4] = [Self::Front, Self::Back, Self::Left, Self::Right];

  /// What the view is called in a test's message.
  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Front => "front",
      Self::Back => "back",
      Self::Left => "-x side",
      Self::Right => "+x side",
    }
  }

  /// Where a point of the person lands in the picture: how far across and how far up, in
  /// metres, and how near it is (greater is nearer).
  pub(crate) fn place(self, at: Vec3) -> (f64, f64, f64) {
    match self {
      Self::Front => (-f64::from(at.x), f64::from(at.y), f64::from(at.z)),
      Self::Back => (f64::from(at.x), f64::from(at.y), -f64::from(at.z)),
      Self::Left => (-f64::from(at.z), f64::from(at.y), -f64::from(at.x)),
      Self::Right => (f64::from(at.z), f64::from(at.y), f64::from(at.x)),
    }
  }
}

/// Which part a corner of the mesh belongs to, from its dye.
pub(crate) fn part_of(dye: u8) -> Part {
  match dye {
    SKIN => Part::Skin,
    TUNIC => Part::Tunic,
    number if number == models::Dye::Cloak.number() => Part::Cloak,
    _ => Part::Other,
  }
}

/// The person's corners where the pose puts them, in the figure's own space, and which
/// part each belongs to.
pub(crate) fn placed(model: &LifeModel, pose: &LivingPose) -> (Vec<Vec3>, Vec<Part>) {
  let mesh = &model.rungs[0].mesh;
  let rest = rest_offsets(&model.bones);
  let matrices: Vec<Mat4> = rest_matrices(&model.bones, pose);
  let mut points = Vec::with_capacity(mesh.vertices.len());
  let mut parts = Vec::with_capacity(mesh.vertices.len());

  for vertex in &mesh.vertices {
    let bone = usize::from(vertex.bone);
    let offset = rest.get(bone).copied().unwrap_or_default();
    let from = Vec3::from(vertex.position);
    let at_rest = Vec3::new(
      from.x + narrow(offset.x),
      from.y + narrow(offset.y),
      from.z + narrow(offset.z),
    );
    let share = f32::from(vertex.weight_b) / 255.0;
    let other = usize::from(vertex.bone_b);
    let a = matrices
      .get(bone)
      .copied()
      .unwrap_or(Mat4::IDENTITY)
      .transform_point3(at_rest);
    let b = matrices
      .get(other)
      .copied()
      .unwrap_or(Mat4::IDENTITY)
      .transform_point3(at_rest);

    points.push(a * (1.0 - share) + b * share);
    parts.push(part_of(vertex.dye));
  }

  (points, parts)
}

/// The picture: for each pixel, the part of the nearest triangle there, or `None` where
/// nothing is drawn. It carries how many pixels across it is and where its lowest row is.
pub(crate) fn picture(
  model: &LifeModel,
  pose: &LivingPose,
  view: View,
) -> (Vec<Option<Part>>, usize, f64) {
  let (seen, _depth, across) = picture_of(model, pose, view);
  (seen, across, LOW)
}

pub(crate) fn picture_of(
  model: &LifeModel,
  pose: &LivingPose,
  view: View,
) -> (Vec<Option<Part>>, Vec<f64>, usize) {
  let (points, parts) = placed(model, pose);
  let mesh = &model.rungs[0].mesh;
  let across = whole(SPAN * 2.0 / PIXEL).max(1);
  let down = whole((HIGH - LOW) / PIXEL).max(1);
  let left = -SPAN;
  let mut depth = vec![f64::NEG_INFINITY; across * down];
  let mut seen = vec![None; across * down];

  for triangle in mesh.indices.as_chunks::<3>().0 {
    let corners: Vec<(f64, f64, f64)> = triangle
      .iter()
      .map(|&corner| view.place(points[usize::try_from(corner).unwrap_or(0)]))
      .collect();
    let (a, b, c) = (corners[0], corners[1], corners[2]);
    let area = (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1);

    if area.abs() < 1e-14 {
      continue;
    }

    let part = parts[usize::try_from(triangle[0]).unwrap_or(0)];
    let first_x = ((a.0.min(b.0).min(c.0) - left) / PIXEL).floor().max(0.0);
    let last_x = ((a.0.max(b.0).max(c.0) - left) / PIXEL)
      .floor()
      .min(real(across - 1));
    let first_y = ((a.1.min(b.1).min(c.1) - LOW) / PIXEL).floor().max(0.0);
    let last_y = ((a.1.max(b.1).max(c.1) - LOW) / PIXEL)
      .floor()
      .min(real(down - 1));

    if last_x < first_x || last_y < first_y {
      continue;
    }

    for py in whole(first_y)..=whole(last_y) {
      for px in whole(first_x)..=whole(last_x) {
        let x = left + (real(px) + 0.5) * PIXEL;
        let y = LOW + (real(py) + 0.5) * PIXEL;
        let w0 = ((b.0 - x) * (c.1 - y) - (c.0 - x) * (b.1 - y)) / area;
        let w1 = ((c.0 - x) * (a.1 - y) - (a.0 - x) * (c.1 - y)) / area;
        let w2 = 1.0 - w0 - w1;

        if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
          continue;
        }

        let z = a.2 * w0 + b.2 * w1 + c.2 * w2;
        let at = py * across + px;

        if z > depth[at] {
          depth[at] = z;
          seen[at] = Some(part);
        }
      }
    }
  }

  (seen, depth, across)
}

/// A whole number as one the picture's arrays can be indexed with.
pub(crate) fn real(value: usize) -> f64 {
  f64::from(u32::try_from(value).unwrap_or(0))
}

/// A bone's place at rest as a glam point.
pub(crate) fn offset_of(offset: models::Vec3) -> Vec3 {
  Vec3::new(narrow(offset.x), narrow(offset.y), narrow(offset.z))
}

/// A distance in metres as a whole number of pixels.
#[expect(
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  reason = "the value is rounded and clamped to zero first"
)]
pub(crate) fn whole(value: f64) -> usize {
  value.round().max(0.0) as usize
}

/// A height in metres as whole millimetres: what rings are matched up by.
#[expect(
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  reason = "a height on a person is a small positive number of metres"
)]
pub(crate) fn millimetres(y: f64) -> usize {
  (y * 1000.0).round() as usize
}

/// The poses a person is measured in: standing still, and one frame of a walk.
pub(crate) fn poses() -> Vec<(&'static str, LivingPose)> {
  let mut gait = Gait::starting(0.0);
  let mut pose = AT_ATTENTION;

  for _ in 0..120 {
    (gait, pose) = animate(&gait, 1.0 / 120.0, 1.4, Stance::Ground, 0.0);
  }

  let walk = LivingPose::Figure(pose);
  vec![
    ("at rest", LivingPose::Figure(AT_ATTENTION)),
    ("mid-walk", walk),
  ]
}
