//! The inside of one room, as the light sees it.

/// The inside of one room of a building near the camera: a box, turned with its building,
/// within which the light all round is the room's own (`rules::interiors::room_light`)
/// instead of the sky's, and only the room's own lamps shine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LitRoom {
  /// The middle of the box: meters east of the map's west edge, above sea level and south
  /// of its north edge.
  pub middle: [f64; 3],
  /// Half its size along its own width, height and depth, in meters, reaching into the
  /// walls round it as far as their outside faces: the sides of its doorways and windows
  /// are in it, and its walls' outside faces, which face out of it, are not its own
  /// (`wall`).
  pub half: [f64; 3],
  /// How its building is turned about the vertical, in radians: a quarter turn carries a
  /// front that faces south to face east, as `models::Vec3::turned_y` turns.
  pub turn: f64,
  /// How thick the walls round it are, in meters. A point within this of the box's side
  /// belongs to the room only if its surface faces into the room: the inside face of a
  /// wall does, and an outside face that lies within the box (a panel set back between a
  /// timber frame's posts, the face under an upper storey's overhang) faces out and is lit
  /// as out of doors.
  pub wall: f64,
  /// How much of the room's full light all round it has this frame: as much as its lamps
  /// and the day at its openings throw back from its walls, floor and ceiling, so a room
  /// with nothing lit is dark. 1 is a room fully lit by its lamps; the day can bring a
  /// well-glazed room above that.
  pub all_round: f64,
}
