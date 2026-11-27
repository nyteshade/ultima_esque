//! The inside of one room, as the light sees it.

/// The inside of one room of a building near the camera: a box, turned with its building,
/// within which the light all round is the room's own (`rules::interiors::room_light`)
/// instead of the sky's, and only the room's own lamps shine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LitRoom {
  /// The middle of the box: meters east of the map's west edge, above sea level and south
  /// of its north edge.
  pub middle: [f64; 3],
  /// Half its size along its own width, height and depth, in meters, reaching halfway into
  /// the walls round it: its inside faces are in it and its outside faces are not.
  pub half: [f64; 3],
  /// How its building is turned about the vertical, in radians: a quarter turn carries a
  /// front that faces south to face east, as `models::Vec3::turned_y` turns.
  pub turn: f64,
}
