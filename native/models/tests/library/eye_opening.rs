//! Tests of what an eye looks like from straight in front: the mesh is rasterized
//! orthographically into a depth buffer, and the pixels of the opening are counted, so
//! that the white, the iris and the pupil are measured as a picture rather than as a
//! formula.

use crate::support::{real, whole};
use models::{Detail, Dye, HeadMeasure, LifeMesh, Lod, Vec3, eye_fit, head_only, skull_distance};

/// How wide one pixel of the picture is, in metres: a quarter of a millimetre, so a
/// 10 mm opening is forty pixels tall.
const PIXEL: f64 = 0.00025;

/// How far either side of an eye's middle the picture reaches, in metres.
const SPAN: f64 = 0.030;

/// The least and most the visible opening may be across, in metres.
const LEAST_OPENING_WIDE: f64 = 0.024;
/// See [`LEAST_OPENING_WIDE`].
const MOST_OPENING_WIDE: f64 = 0.030;

/// The least and most the visible opening may be tall, in metres.
const LEAST_OPENING_TALL: f64 = 0.009;
/// See [`LEAST_OPENING_TALL`].
const MOST_OPENING_TALL: f64 = 0.012;

/// The least share of the opening's pixels that must be white or iris.
const LEAST_LIGHT_SHARE: f64 = 0.55;

/// The least share of the eye white's own colour a corner of the ball may keep.
const LEAST_WHITE_KEPT: f64 = 0.75;

/// The least and most the lash line along the upper lid may be wide, in metres: a thin
/// dark edge, not a band across the eye.
const LEAST_LASH: f64 = 0.001;
/// See [`LEAST_LASH`].
const MOST_LASH: f64 = 0.0015;

/// The eye white's colour in linear light, as the paint gives it.
const EYE_WHITE_LINEAR: [f64; 3] = [0.79, 0.76, 0.68];

/// What a pixel of the picture shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
  White,
  Iris,
  Pupil,
  Lid,
  Lash,
  Socket,
  Other,
}

/// The mean of a corner's colour, as one number.
fn mean(color: [f32; 3]) -> f64 {
  (f64::from(color[0]) + f64::from(color[1]) + f64::from(color[2])) / 3.0
}

/// Which part a triangle of `mesh` belongs to, from its first corner. The skin of the
/// socket is the skull's own surface; a lid is a sheet standing off it, so the two are
/// told apart by how far the corner lies outside the skull.
fn part_of(mesh: &LifeMesh, triangle: usize, measure: &HeadMeasure) -> Part {
  let corner = mesh.vertices[usize::try_from(mesh.indices[triangle * 3]).unwrap_or(0)];
  let [x, y, z] = corner.position.map(f64::from);
  let at = Vec3::new(x, y, z);
  let shade = mean(corner.color);

  if corner.dye == Dye::Eye.number() {
    return Part::Iris;
  }

  if corner.dye == Dye::Own.number() {
    return if shade > 0.4 {
      Part::White
    } else {
      Part::Pupil
    };
  }

  if corner.dye == Dye::Skin.number() {
    if shade < 0.4 {
      return Part::Lash;
    }

    return if skull_distance(measure, at).abs() < 0.0005 {
      Part::Socket
    } else {
      Part::Lid
    };
  }

  Part::Other
}

/// The picture of the eye at `centre`: for each pixel, the part of the front-most
/// triangle there, or `None` where nothing is drawn.
fn picture(mesh: &LifeMesh, measure: &HeadMeasure, centre: Vec3) -> (Vec<Option<Part>>, usize) {
  let across = whole(SPAN * 2.0 / PIXEL).max(1);
  let mut depth = vec![f64::NEG_INFINITY; across * across];
  let mut seen = vec![None; across * across];
  let left = centre.x - SPAN;
  let bottom = centre.y - SPAN;

  for triangle in 0..mesh.indices.len() / 3 {
    let part = part_of(mesh, triangle, measure);
    let points: Vec<Vec3> = (0..3)
      .map(|corner| {
        let vertex =
          mesh.vertices[usize::try_from(mesh.indices[triangle * 3 + corner]).unwrap_or(0)];
        let [x, y, z] = vertex.position.map(f64::from);

        Vec3::new(x, y, z)
      })
      .collect();
    let (a, b, c) = (points[0], points[1], points[2]);
    let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);

    if area.abs() < 1e-12 {
      continue;
    }

    let low_x = a.x.min(b.x).min(c.x);
    let high_x = a.x.max(b.x).max(c.x);
    let low_y = a.y.min(b.y).min(c.y);
    let high_y = a.y.max(b.y).max(c.y);
    let first_x = whole((low_x - left) / PIXEL);
    let last_x = whole((high_x - left) / PIXEL + 1.0);
    let first_y = whole((low_y - bottom) / PIXEL);
    let last_y = whole((high_y - bottom) / PIXEL + 1.0);

    for py in first_y..=last_y.min(across - 1) {
      for px in first_x..=last_x.min(across - 1) {
        let x = left + (real(px) + 0.5) * PIXEL;
        let y = bottom + (real(py) + 0.5) * PIXEL;
        let w0 = ((b.x - x) * (c.y - y) - (c.x - x) * (b.y - y)) / area;
        let w1 = ((c.x - x) * (a.y - y) - (a.x - x) * (c.y - y)) / area;
        let w2 = 1.0 - w0 - w1;

        if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
          continue;
        }

        let z = a.z * w0 + b.z * w1 + c.z * w2;
        let at = py * across + px;

        if z > depth[at] {
          depth[at] = z;
          seen[at] = Some(part);
        }
      }
    }
  }

  (seen, across)
}

/// The counts of each part inside the opening, and the opening's width and height in
/// metres. The opening is the almond the lids leave: its outline is the lids' own edge,
/// and a pixel of it is open where the front-most surface there is not a lid.
fn opening_of(
  mesh: &LifeMesh,
  measure: &HeadMeasure,
  fit: &models::EyeFit,
) -> ([usize; 7], f64, f64) {
  let (seen, across) = picture(mesh, measure, fit.centre);
  let mut counts = [0usize; 7];
  let mut low = (f64::MAX, f64::MAX);
  let mut high = (f64::MIN, f64::MIN);
  let half_wide = fit.opening_width / 2.0;
  let half_tall = fit.opening_height / 2.0;

  for (at, part) in seen.iter().enumerate() {
    let (px, py) = (at % across, at / across);
    let x = (real(px) + 0.5) * PIXEL - SPAN;
    let y = (real(py) + 0.5) * PIXEL - SPAN;
    let almond = (x / half_wide).powi(2) + (y / half_tall).powi(2);

    if almond > 1.0 {
      continue;
    }

    let Some(part) = part else { continue };
    let index = match part {
      Part::White => 0,
      Part::Iris => 1,
      Part::Pupil => 2,
      Part::Lid => 3,
      Part::Lash => 4,
      Part::Socket => 5,
      Part::Other => 6,
    };

    counts[index] += 1;

    if !matches!(part, Part::Lid | Part::Lash) {
      low = (low.0.min(real(px)), low.1.min(real(py)));
      high = (high.0.max(real(px)), high.1.max(real(py)));
    }
  }

  let wide = if high.0 >= low.0 {
    (high.0 - low.0 + 1.0) * PIXEL
  } else {
    0.0
  };
  let tall = if high.1 >= low.1 {
    (high.1 - low.1 + 1.0) * PIXEL
  } else {
    0.0
  };

  (counts, wide, tall)
}

#[test]
fn the_opening_reads_as_an_open_eye() {
  for number in 0..10 {
    for woman in [false, true] {
      let measure = HeadMeasure::of(number, woman);
      let mesh = head_only(&Detail::stock(Lod::Near), number, woman);

      for side in [-1.0, 1.0] {
        let fit = eye_fit(&measure, side);
        let (counts, wide, tall) = opening_of(&mesh, &measure, &fit);
        let opening: usize = counts[0] + counts[1] + counts[2];
        let light = real(counts[0] + counts[1]) / real(opening.max(1));

        println!(
          "{number} {}: side {side} opening {:.1} x {:.1} mm, white {} iris {} pupil {} lid {} lash {} socket {} other {}; light {:.0}%",
          if woman { "woman" } else { "man" },
          wide * 1000.0,
          tall * 1000.0,
          counts[0],
          counts[1],
          counts[2],
          counts[3],
          counts[4],
          counts[5],
          counts[6],
          light * 100.0
        );

        assert!(
          (LEAST_OPENING_WIDE..=MOST_OPENING_WIDE).contains(&wide),
          "{number}: the opening is {:.1} mm wide",
          wide * 1000.0
        );
        assert!(
          (LEAST_OPENING_TALL..=MOST_OPENING_TALL).contains(&tall),
          "{number}: the opening is {:.1} mm tall",
          tall * 1000.0
        );
        assert!(
          light >= LEAST_LIGHT_SHARE,
          "{number}: only {:.0}% of the opening is white or iris",
          light * 100.0
        );
      }
    }
  }
}

#[test]
fn the_lash_line_is_a_thin_edge_on_the_upper_lid() {
  for number in 0..10 {
    for woman in [false, true] {
      let measure = HeadMeasure::of(number, woman);
      let mesh = head_only(&Detail::stock(Lod::Near), number, woman);

      for side in [-1.0, 1.0] {
        let fit = eye_fit(&measure, side);
        let (seen, across) = picture(&mesh, &measure, fit.centre);
        // The column through the middle of the eye: the lash line's thickness there.
        let column = whole(SPAN / PIXEL);
        let mut upper = 0;
        let mut lower = 0;

        for py in 0..across {
          let y = (real(py) + 0.5) * PIXEL - SPAN;

          if seen[py * across + column] == Some(Part::Lash) {
            if y > 0.0 {
              upper += 1;
            } else {
              lower += 1;
            }
          }
        }

        let wide = real(upper) * PIXEL;

        println!(
          "{number} {}: side {side} upper lash {:.2} mm, lower {:.2} mm",
          if woman { "woman" } else { "man" },
          wide * 1000.0,
          real(lower) * PIXEL * 1000.0
        );
        assert!(
          (LEAST_LASH..=MOST_LASH).contains(&wide),
          "{number}: the upper lash line is {:.2} mm wide",
          wide * 1000.0
        );
        assert!(
          lower > 0,
          "{number}: the lower lid on side {side} has no lash line"
        );
      }
    }
  }
}

#[test]
fn the_white_of_an_eye_keeps_its_own_colour() {
  for number in 0..10 {
    for woman in [false, true] {
      let measure = HeadMeasure::of(number, woman);
      let mesh = head_only(&Detail::stock(Lod::Near), number, woman);

      for side in [-1.0, 1.0] {
        let fit = eye_fit(&measure, side);
        let mut worst = f64::MAX;

        for vertex in &mesh.vertices {
          if vertex.dye != Dye::Own.number() {
            continue;
          }

          let [x, y, z] = vertex.position.map(f64::from);
          let at = Vec3::new(x, y, z);

          if (at - fit.centre).length() > fit.radius + 0.0005 || mean(vertex.color) < 0.4 {
            continue;
          }

          for (channel, &white) in vertex.color.iter().zip(&EYE_WHITE_LINEAR) {
            worst = worst.min(f64::from(*channel) / white);
          }
        }

        assert!(
          worst >= LEAST_WHITE_KEPT,
          "{number}: a corner of the eye white keeps only {worst:.2} of its colour"
        );
      }
    }
  }
}
