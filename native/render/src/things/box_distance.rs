//! How far the eye is from the box a turned, scaled copy of a model fills.

/// How far a point is from the box a copy of a model fills, in meters: the box from `low`
/// to `high` (the model's bounds, in meters at the copy's scale, east, up and south of its
/// origin) turned by the unit quaternion `turn` (x, y, z, w) about the copy's origin.
/// `from` is the point relative to that origin, in meters east, up and south. 0 inside.
///
/// The level of detail a thing is drawn with follows how far its nearest part is: the ball
/// that holds a model reaches past its box at every corner and past a tree's crown and a
/// building's walls on every side, so measured to the ball a thing is taken for nearer than
/// any part of it is, and drawn finer than its size on screen asks.
#[must_use]
pub fn distance_to_turned_box(
  from: [f64; 3],
  turn: [f32; 4],
  low: [f32; 3],
  high: [f32; 3],
) -> f64 {
  let [x, y, z, w] = turn.map(f64::from);
  // Turned back by the quaternion's conjugate: the point in the model's own frame.
  let (qx, qy, qz) = (-x, -y, -z);
  let [px, py, pz] = from;
  // v' = v + 2w(q × v) + 2 q × (q × v), for the conjugate's vector part q.
  let (cx, cy, cz) = (qy * pz - qz * py, qz * px - qx * pz, qx * py - qy * px);
  let (ddx, ddy, ddz) = (qy * cz - qz * cy, qz * cx - qx * cz, qx * cy - qy * cx);
  let local = [
    px + 2.0 * (w * cx + ddx),
    py + 2.0 * (w * cy + ddy),
    pz + 2.0 * (w * cz + ddz),
  ];
  let outside =
    |at: f64, low: f32, high: f32| (f64::from(low) - at).max(at - f64::from(high)).max(0.0);
  let [east, up, south] = [0, 1, 2].map(|axis| outside(local[axis], low[axis], high[axis]));

  (east * east + up * up + south * south).sqrt()
}
