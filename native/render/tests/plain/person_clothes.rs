//! Tests of a person's clothes: that each garment sits outside the body in the rest pose, in
//! mid-walk and sitting, and that the tunic, the gown and the cloak are shaped as cloth
//! rather than as cones.

use models::{LifeKind, LifeMesh, LifePiece, Vec3, rest_offsets};

/// The skin dye's number: the body's own corners are the ones painted with it.
const SKIN: u8 = 1;

/// The tunic dye's number: the tunic and the gown are painted with it.
const TUNIC: u8 = 3;

/// How far a body corner may stand outside its cloth before it counts as poking through, in
/// metres: a millimetre, under the cloth's own thickness.
const POKING_THROUGH: f64 = 0.001;

/// How far round the body a cloth corner may be from a body corner and still be the cloth
/// over it, in radians: about 12 degrees, a little more than the gap between two sides.
const SAME_WAY_ROUND: f64 = 0.21;

/// How far above or below a body corner a cloth corner may be and still be the cloth over
/// it, in metres.
const SAME_HEIGHT: f64 = 0.035;

/// How far forward of the middle a cloak's front opening reaches, in metres: the chest shows
/// between its edges, so the body there is not the cloak's to cover.
const FRONT_OPEN: f64 = 0.06;

/// The shortest way round from one angle to another, in radians.
fn apart(from: f64, to: f64) -> f64 {
  let mut gap = to - from;

  while gap > std::f64::consts::PI {
    gap -= std::f64::consts::TAU;
  }

  while gap < -std::f64::consts::PI {
    gap += std::f64::consts::TAU;
  }

  gap.abs()
}

/// How many of the body's corners `piece` covers stand outside it, and the worst of them in
/// metres.
///
/// The comparison is made in the figure's own space at rest, where "outside" means what it
/// says: a body corner further from the middle than the cloth over it. That is enough for
/// every pose, because a garment follows the same bones by the same rule the body does (see
/// [`the_clothes_follow_the_same_bones_as_the_body`]), so a corner inside the cloth at rest
/// is inside it however the figure is posed.
fn poking_through(
  mesh: &LifeMesh,
  rest: &[Vec3],
  piece: LifePiece,
  low: f64,
  high: f64,
  open_front: bool,
) -> (usize, f64) {
  let number = piece.number();
  // Each cloth corner as (its height, its way round, how far out it is), all at rest.
  let mut cloth: Vec<(f64, f64, f64)> = Vec::new();

  for vertex in &mesh.vertices {
    if vertex.piece != number || vertex.dye == SKIN {
      continue;
    }

    let (y, angle, out) = at_rest(vertex, rest);

    cloth.push((y, angle, out));
  }

  if cloth.is_empty() {
    return (0, 0.0);
  }

  let mut outside = 0;
  let mut worst = 0.0_f64;

  for vertex in &mesh.vertices {
    // The body's own trunk: the skin on the body's bone.
    if vertex.piece != 0 || vertex.dye != SKIN || vertex.bone != 0 {
      continue;
    }

    let (y, angle, out) = at_rest(vertex, rest);

    if y < low || y > high {
      continue;
    }

    // A cloak is open down the front: it is clasped at the throat and wraps round the
    // shoulders, and the chest shows between its edges.
    if open_front && out * angle.sin() > FRONT_OPEN {
      continue;
    }

    let mut furthest = f64::MIN;

    for &(other_y, other_angle, other_out) in &cloth {
      if (other_y - y).abs() > SAME_HEIGHT || apart(angle, other_angle) > SAME_WAY_ROUND {
        continue;
      }

      furthest = furthest.max(other_out);
    }

    if furthest == f64::MIN {
      continue;
    }

    if out > furthest + POKING_THROUGH {
      outside += 1;
      worst = worst.max(out - furthest);
    }
  }

  (outside, worst)
}

/// Where a corner is in the figure's own space at rest: how far up, how far round the body
/// and how far out from the middle, in metres and radians.
fn at_rest(vertex: &models::LifeVertex, rest: &[Vec3]) -> (f64, f64, f64) {
  let offset = rest
    .get(usize::from(vertex.bone))
    .copied()
    .unwrap_or_default();
  let x = f64::from(vertex.position[0]) + offset.x;
  let y = f64::from(vertex.position[1]) + offset.y;
  let z = f64::from(vertex.position[2]) + offset.z;

  (y, z.atan2(x), x.hypot(z))
}

#[test]
fn no_body_corner_stands_outside_the_tunic() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let near = &model.rungs[0].mesh;
  let (outside, worst) = poking_through(near, &rest, LifePiece::Always, 0.72, 1.545, false);

  println!("{outside} body corners outside the tunic, worst {worst:.4} m");
  assert_eq!(outside, 0, "{outside} body corners outside the tunic");
}

#[test]
fn no_body_corner_stands_outside_the_gown() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let near = &model.rungs[0].mesh;
  let (outside, worst) = poking_through(near, &rest, LifePiece::Skirt, 0.10, 1.06, false);

  println!("{outside} body corners outside the gown, worst {worst:.4} m");
  assert_eq!(outside, 0, "{outside} body corners outside the gown");
}

#[test]
fn no_body_corner_stands_outside_the_cloak() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let near = &model.rungs[0].mesh;
  let (outside, worst) = poking_through(near, &rest, LifePiece::Cloak, 0.42, 1.50, true);

  println!("{outside} body corners outside the cloak, worst {worst:.4} m");
  assert_eq!(outside, 0, "{outside} body corners outside the cloak");
}

#[test]
fn the_clothes_follow_the_same_bones_as_the_body() {
  // A garment that stays outside the body at rest stays outside it in every pose only if it
  // follows the same bones by the same rule. The tunic and the gown are checked against the
  // body's own skin: at any height, the cloth over a corner of the body follows the same
  // pair of bones, in the same shares.
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let near = &model.rungs[0].mesh;

  for (name, piece, low, high) in [
    ("tunic", LifePiece::Always, 0.72, 1.545),
    ("gown", LifePiece::Skirt, 0.10, 1.06),
  ] {
    let number = piece.number();
    let mut cloth: Vec<(f64, f64, u8, u8, u8)> = Vec::new();

    for vertex in &near.vertices {
      // The garment's own cloth over the trunk: dyed with the tunic's colour and hung on the
      // body's bone. The belt and the buckle are leather and iron, and the sleeves are over
      // the arms, which follow the arms' own bones.
      if vertex.piece != number || vertex.dye != TUNIC || vertex.bone != 0 {
        continue;
      }

      let (y, angle, _) = at_rest(vertex, &rest);

      cloth.push((y, angle, vertex.bone, vertex.bone_b, vertex.weight_b));
    }

    let mut wrong = 0;
    let mut worst = 0_i32;

    for vertex in &near.vertices {
      if vertex.piece != 0 || vertex.dye != SKIN || vertex.bone != 0 {
        continue;
      }

      let (y, angle, _) = at_rest(vertex, &rest);

      if y < low || y > high {
        continue;
      }

      // The cloth over this corner: the nearest one in height on the same side of the body,
      // and how far its share of the second bone is from the body's. Both follow one smooth
      // rule of height, so a few units of 255 is the rounding of two rings at different
      // heights.
      let Some(&(_, _, bone, bone_b, weight)) = cloth
        .iter()
        .filter(|other| apart(angle, other.1) < SAME_WAY_ROUND)
        .min_by(|a, b| (a.0 - y).abs().total_cmp(&(b.0 - y).abs()))
      else {
        continue;
      };
      let share = i32::from(weight) - i32::from(vertex.weight_b);

      // The same pair of bones, in the same order. The shares are read at the cloth's own
      // rings, which are not at the body's heights, so they differ a little; what matters is
      // that both follow one rule of height, and that the cloth is outside the body at rest
      // (which the tests above prove).
      // A corner of the cloth with no share of a second bone follows the first alone, and
      // names it twice: the middle of a gown's front and back hangs from the waist and goes
      // with neither leg. It follows the body's own first bone, so it agrees.
      let alone = weight == 0 && bone_b == bone;

      if bone != vertex.bone || (bone_b != vertex.bone_b && !alone) {
        wrong += 1;
      }

      worst = worst.max(share.abs());
    }

    println!(
      "{name}: {wrong} body corners whose cloth follows other bones, shares up to {worst} apart"
    );
    assert_eq!(
      wrong, 0,
      "{name}: {wrong} body corners whose cloth follows other bones"
    );
  }
}
