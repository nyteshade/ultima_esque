//! The corners of a bolt's two ribbons.

use rules::weather::BoltPoint;
use world::wrap::nearest_wrapped_delta;

use super::scene_bolt::SceneBolt;
use crate::camera::Camera;
use crate::narrow::narrow;

/// Every corner of the bolt's ribbons, relative to the camera's place on the map, in
/// meters: for the trunk and then the fork, a pair for each point of its path, one either
/// side of it by the ribbon's half thickness, so each ribbon is a triangle strip. The
/// ribbons lie across the line of sight: the bolt is turned about the upright axis by its
/// bearing, as bolt.js turns its mesh (`rotation.y`), and stands on its foot, which is
/// drawn at its copy nearest `camera` on a map `map_meters` wide and deep.
#[must_use]
pub fn bolt_corners(
  bolt: &SceneBolt<'_>,
  camera: &Camera,
  (width, depth): (f64, f64),
) -> Vec<[f32; 3]> {
  let [foot_east, foot_up, foot_south] = bolt.foot;
  let east = nearest_wrapped_delta(foot_east, camera.east_meters, width);
  let south = nearest_wrapped_delta(foot_south, camera.south_meters, depth);
  let (sin, cos) = bolt.bolt.bearing.sin_cos();
  // A point `across` the ribbon's own width and `height` up, turned by the bearing.
  let corner = |across: f64, height: f64| {
    [
      narrow(east + across * cos),
      narrow(foot_up + height),
      narrow(south - across * sin),
    ]
  };
  let ribbon = |points: &[BoltPoint]| {
    points
      .iter()
      .flat_map(|point| {
        [
          corner(point.across - point.half, point.height),
          corner(point.across + point.half, point.height),
        ]
      })
      .collect::<Vec<_>>()
  };
  let mut corners = ribbon(&bolt.bolt.trunk);

  corners.extend(ribbon(&bolt.bolt.fork));

  corners
}
