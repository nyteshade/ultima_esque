//! The ground one shadow map covers.

use glam::{DMat4, DVec3, DVec4, Mat4};

use super::ground_span::GroundSpan;

/// How nearly straight overhead the light may be before "up" stops telling the map which
/// way round to lie, as the cosine of its angle from the vertical. `rules::daylight` never
/// lifts the sun past 0.93, so this only guards a light from elsewhere.
const NEARLY_OVERHEAD: f64 = 0.999;

/// The corners of a box: each takes the low or the high value on each axis.
const BOX_CORNERS: [[bool; 3]; 8] = [
  [false, false, false],
  [true, false, false],
  [false, true, false],
  [true, true, false],
  [false, false, true],
  [true, false, true],
  [false, true, true],
  [true, true, true],
];

/// One shadow map's share of the world: a square column along the light, centred on a
/// point and closed off toward the sun and away from it where the ground ends.
///
/// Like the camera's matrix it works relative to the camera's place on the map: x meters
/// east of the camera, y meters above sea level, z meters south of the camera.
///
/// The centre is moved, by less than a texel, onto a grid of whole texels that is fixed to
/// the map and not to the camera. A shadow's edge then falls on the same texels from frame
/// to frame as the camera moves, and does not shimmer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowCascade {
  /// The column's centre, after it was moved onto the texel grid.
  center: DVec3,
  /// Unit vector across the map, square to the light and level.
  across: DVec3,
  /// Unit vector up the map, square to the light and to `across`.
  up: DVec3,
  /// Unit vector the light travels along: away from the sun.
  along: DVec3,
  /// How far the column reaches either side of its centre, in meters.
  half_meters: f64,
  /// How far toward the sun from the centre the map begins, in meters.
  toward_meters: f64,
  /// How far beyond the centre the map ends, in meters.
  away_meters: f64,
  /// Texels along one side of the map.
  map_texels: f64,
}

impl ShadowCascade {
  /// The column lit from `light_direction` (a unit vector toward the sun, above the
  /// horizon) that reaches `half_meters` either side of `focus`, for a map `map_texels`
  /// wide.
  ///
  /// `focus` is relative to the camera's place, which is `camera_place` meters east and
  /// south of the map's corner. `span` is how low and how high the things in the column
  /// reach; the map looks no further toward the sun or beyond than they need, and in no
  /// case further than `most_meters`, beyond which there is no ground to draw.
  #[must_use]
  pub fn fit(
    light_direction: [f64; 3],
    focus: [f64; 3],
    camera_place: (f64, f64),
    half_meters: f64,
    span: GroundSpan,
    most_meters: f64,
    map_texels: f64,
  ) -> Self {
    let toward_sun = DVec3::from(light_direction).normalize_or(DVec3::Y);
    let along = -toward_sun;
    let level_guide = if toward_sun.y.abs() > NEARLY_OVERHEAD {
      DVec3::Z
    } else {
      DVec3::Y
    };
    let across = along.cross(level_guide).normalize();
    let up = across.cross(along);
    let texel = 2.0 * half_meters / map_texels;
    let focus = DVec3::from(focus);
    // Where the focus is on the map itself, where the texel grid is fixed.
    let on_the_map = focus + DVec3::new(camera_place.0, 0.0, camera_place.1);
    let slip = |axis: DVec3| {
      let along_axis = on_the_map.dot(axis);

      (along_axis / texel).floor() * texel - along_axis
    };
    let center = focus + across * slip(across) + up * slip(up);
    // The column leans with the light: its top edge is `rise` higher than its centre.
    let rise = half_meters * up.y;
    let climb = toward_sun.y.max(f64::MIN_POSITIVE);
    let reach = |height: f64| (height / climb).clamp(half_meters, most_meters.max(half_meters));

    Self {
      center,
      across,
      up,
      along,
      half_meters,
      toward_meters: reach(span.highest_meters - center.y + rise),
      away_meters: reach(center.y - span.lowest_meters + rise),
      map_texels,
    }
  }

  /// The side of one texel of the map, in meters, measured square to the light.
  #[must_use]
  pub fn texel_meters(&self) -> f64 {
    2.0 * self.half_meters / self.map_texels
  }

  /// How far the column reaches either side of its centre, in meters.
  #[must_use]
  pub fn half_meters(&self) -> f64 {
    self.half_meters
  }

  /// Where a point is in the column: meters across from the centre, meters up from it, and
  /// meters along the light from it (negative is toward the sun).
  #[must_use]
  pub fn place_of(&self, point: [f64; 3]) -> [f64; 3] {
    let from_center = DVec3::from(point) - self.center;

    [
      from_center.dot(self.across),
      from_center.dot(self.up),
      from_center.dot(self.along),
    ]
  }

  /// The matrix in double precision: x and y run -1 to 1 across and up the map, z runs 0 at
  /// the end nearest the sun to 1 at the far end.
  fn clip_matrix(&self) -> DMat4 {
    let depth = self.toward_meters + self.away_meters;
    let row = |axis: DVec3, scale: f64, shift: f64| {
      (axis / scale).extend((shift - self.center.dot(axis)) / scale)
    };

    DMat4::from_cols(
      row(self.across, self.half_meters, 0.0),
      row(self.up, self.half_meters, 0.0),
      row(self.along, depth, self.toward_meters),
      DVec4::W,
    )
    .transpose()
  }

  /// The matrix that takes a point to the map as it is drawn: clip space, with depth 0 at
  /// the end nearest the sun.
  #[must_use]
  pub fn to_clip(&self) -> Mat4 {
    self.clip_matrix().as_mat4()
  }

  /// The matrix that takes a point to the map as it is read: x and y run 0 to 1 across and
  /// down it, z is the depth it was drawn at.
  #[must_use]
  pub fn to_map(&self) -> Mat4 {
    // Clip space runs -1 to 1 with y up; a texture runs 0 to 1 with y down.
    let to_texture = DMat4::from_cols(
      DVec4::new(0.5, 0.0, 0.0, 0.0),
      DVec4::new(0.0, -0.5, 0.0, 0.0),
      DVec4::Z,
      DVec4::new(0.5, 0.5, 0.0, 1.0),
    );

    (to_texture * self.clip_matrix()).as_mat4()
  }

  /// Whether any part of a box may lie in the column, and so may cast into the map. `low`
  /// and `high` are opposite corners, each as x, y, z, with every entry of `low` at most
  /// that of `high`.
  ///
  /// Never says no to a box that is in the column. It can say yes to one just outside a
  /// corner, which costs a little drawing and nothing else.
  #[must_use]
  pub fn may_hold_box(&self, low: [f64; 3], high: [f64; 3]) -> bool {
    let mut least = [f64::INFINITY; 3];
    let mut most = [f64::NEG_INFINITY; 3];

    for corner in BOX_CORNERS {
      let point = [0, 1, 2].map(|axis| if corner[axis] { high[axis] } else { low[axis] });

      for ((least, most), part) in least.iter_mut().zip(&mut most).zip(self.place_of(point)) {
        *least = least.min(part);
        *most = most.max(part);
      }
    }

    let [
      (least_across, most_across),
      (least_up, most_up),
      (least_along, most_along),
    ] = [0, 1, 2].map(|axis| (least[axis], most[axis]));

    least_across <= self.half_meters
      && most_across >= -self.half_meters
      && least_up <= self.half_meters
      && most_up >= -self.half_meters
      && least_along <= self.away_meters
      && most_along >= -self.toward_meters
  }

  /// Whether any part of a ball may lie in the column, and so may cast into the map:
  /// `center` as x, y, z and `radius` in meters. Never says no to a ball that is in the
  /// column.
  #[must_use]
  pub fn may_hold_ball(&self, center: [f64; 3], radius: f64) -> bool {
    let [across, up, along] = self.place_of(center);
    let side = self.half_meters + radius;

    across.abs() <= side
      && up.abs() <= side
      && along <= self.away_meters + radius
      && along >= -self.toward_meters - radius
  }
}
