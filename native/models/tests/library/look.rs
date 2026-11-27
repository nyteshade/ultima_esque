//! What a model looks like from one side, lit as the game lights it: its mean colour
//! and the share of each surface in what is seen. What the tests hold a level of
//! detail's colour and materials to.

use models::{Bounds, Mesh, Model, Surface, Vec3};

use crate::support::{real, whole};

/// The share of full light a surface gets whichever way it faces: the sky's part of
/// daylight on open ground, about a third.
const SKY_SHARE: f64 = 0.35;

/// The direction toward the sun the look is lit from (east, up, south): high and a
/// little to the south-east, so that a face turned down or inward is in shade, as it is
/// in the game's daylight.
const TOWARD_SUN: Vec3 = Vec3::new(0.3, 0.86, 0.41);

/// One cell of a look: how near the camera its surface is, its lit colour and what it
/// is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cell {
  /// Distance toward the camera along its line of sight, in metres; larger is nearer.
  nearness: f64,
  /// Linear colour times light.
  color: [f64; 3],
  /// The surface's number.
  surface: u8,
}

/// How many surfaces there are: one share of what shows for each.
const SURFACES: usize = Surface::ALL.len();

/// What a model shows seen from one side.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Look {
  /// How many cells show the model.
  pub(crate) covered: usize,
  /// The mean lit colour of those cells, linear.
  pub(crate) color: [f64; 3],
  /// The share of those cells that show each surface, by [`Surface::id`].
  pub(crate) surfaces: [f64; SURFACES],
}

impl Look {
  /// The look of `model` from the direction `toward_camera` (a unit vector from the
  /// model toward the eye, along x, y or z), on cells `cell` metres across within the
  /// box `within`. Solids are seen from outside only, sheets from both sides; a sheet is
  /// lit on the side looked at, except a leaf, which the game lights by its own normal
  /// from both sides.
  pub(crate) fn of(model: &Model, toward_camera: Vec3, cell: f64, within: &Bounds) -> Self {
    let across = if toward_camera.y.abs() > 0.5 {
      Vec3::X
    } else {
      Vec3::Y.cross(toward_camera)
    };
    let up = toward_camera.cross(across);
    let corners = [within.min, within.max].map(|[x, y, z]| Vec3::new(x, y, z));
    let low = |axis: Vec3| corners[0].dot(axis).min(corners[1].dot(axis));
    let high = |axis: Vec3| corners[0].dot(axis).max(corners[1].dot(axis));
    let origin = (low(across), low(up));
    let columns = whole(((high(across) - origin.0) / cell).ceil()) + 1;
    let rows = whole(((high(up) - origin.1) / cell).ceil()) + 1;
    let mut cells: Vec<Option<Cell>> = vec![None; columns * rows];
    let meshes = [(&model.solid, false), (&model.sheets, true)]
      .into_iter()
      .chain(
        model
          .moving
          .iter()
          .flat_map(|part| [(&part.mesh, false), (&part.sheets, true)]),
      );

    for (mesh, two_sided) in meshes {
      draw(
        mesh,
        two_sided,
        (across, up, toward_camera),
        (origin, cell, columns, rows),
        &mut cells,
      );
    }

    let (mut covered, mut color, mut surfaces) = (0, [0.0; 3], [0.0; SURFACES]);

    for shown in cells.iter().flatten() {
      covered += 1;

      for channel in 0..3 {
        color[channel] += shown.color[channel];
      }

      surfaces[usize::from(shown.surface) % SURFACES] += 1.0;
    }

    let all = real(covered.max(1));

    Self {
      covered,
      color: color.map(|sum| sum / all),
      surfaces: surfaces.map(|count| count / all),
    }
  }
}

/// Draws one mesh into `cells`, keeping in each cell what is nearest the camera.
fn draw(
  mesh: &Mesh,
  two_sided: bool,
  (across, up, toward_camera): (Vec3, Vec3, Vec3),
  (origin, cell, columns, rows): ((f64, f64), f64, usize, usize),
  cells: &mut [Option<Cell>],
) {
  let sun = TOWARD_SUN.unit_or(Vec3::Y);

  for triangle in mesh.indices.as_chunks::<3>().0 {
    let corner = |at: usize| mesh.vertices.get(usize::try_from(triangle[at]).ok()?);
    let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else {
      continue;
    };
    let vector = |[x, y, z]: [f32; 3]| Vec3::new(f64::from(x), f64::from(y), f64::from(z));
    let points = [a, b, c].map(|vertex| vector(vertex.position));
    let front = (points[1] - points[0])
      .cross(points[2] - points[0])
      .dot(toward_camera)
      > 0.0;

    if !front && !two_sided {
      continue;
    }

    let leaf = a.surface == Surface::Leaf;
    let lit = [a, b, c].map(|vertex| {
      let normal = vector(vertex.normal);
      let facing = if front || leaf { normal } else { -normal };
      let light = SKY_SHARE + (1.0 - SKY_SHARE) * facing.dot(sun).max(0.0);

      vertex.color.map(|channel| f64::from(channel) * light)
    });
    let flat = points.map(|point| {
      (
        (point.dot(across) - origin.0) / cell,
        (point.dot(up) - origin.1) / cell,
        point.dot(toward_camera),
      )
    });
    let [p, q, r] = flat;
    let area = (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);

    if area == 0.0 {
      continue;
    }

    let span = |low: f64, high: f64, most: usize| {
      (whole(low.floor()).min(most), whole(high.ceil()).min(most))
    };
    let (left, right) = span(p.0.min(q.0).min(r.0), p.0.max(q.0).max(r.0), columns);
    let (foot, top) = span(p.1.min(q.1).min(r.1), p.1.max(q.1).max(r.1), rows);

    for row in foot..top {
      for column in left..right {
        let (x, y) = (real(column) + 0.5, real(row) + 0.5);
        let wp = ((q.0 - x) * (r.1 - y) - (q.1 - y) * (r.0 - x)) / area;
        let wq = ((r.0 - x) * (p.1 - y) - (r.1 - y) * (p.0 - x)) / area;
        let wr = 1.0 - wp - wq;

        if wp < 0.0 || wq < 0.0 || wr < 0.0 {
          continue;
        }

        let nearness = p.2 * wp + q.2 * wq + r.2 * wr;
        let shown = &mut cells[row * columns + column];

        if shown.is_none_or(|other| nearness > other.nearness) {
          *shown = Some(Cell {
            nearness,
            color: [0, 1, 2]
              .map(|channel| lit[0][channel] * wp + lit[1][channel] * wq + lit[2][channel] * wr),
            surface: a.surface.id(),
          });
        }
      }
    }
  }
}
