//! Tests of the three faults left on the clothes after they were made to hang as cloth: a
//! patch of the tunic showing through the cloak at the shoulder blade when the figure
//! sways, the collar band sitting inside the neck, and the sleeves swinging out past the
//! cloak mid-walk. Each is measured as a picture at 2 mm a pixel ([`cloth_picture`]) or as
//! the surfaces themselves.

use glam::Vec3;
use models::{LifeKind, LifeModel, LifePiece, rest_offsets};
use render::LivingPose;
use rules::character::{FigurePose, Gait, Stance, animate};

use super::cloth_picture::{
  ARM_OUTSIDE, LOW, PIXEL, Part, SPAN, View, part_of, picture, poses, real,
};

/// The heights the tunic is measured over, in metres above the soles: from the waist up
/// past the shoulders, where a cloak covers it.
const TUNIC_BAND: (f64, f64) = (1.00, 1.55);

/// How far out the body's own trunk reaches at its widest, in metres: a picture pixel
/// further out than this in a front or back view is on an arm, not on the trunk.
const TRUNK_OUTSIDE: f64 = 0.18;

/// The least the collar may stand outside the neck's own skin, in metres: 2 mm.
const COLLAR_LEAST: f64 = 0.002;

/// The most the collar may stand outside it, in metres: 8 mm, so it reads as a band on the
/// neck and not as a ring held off it.
const COLLAR_MOST: f64 = 0.008;

/// The heights the collar is measured over, in metres above the soles: its own band.
const COLLAR_BAND: (f64, f64) = (1.50, 1.565);

/// The most sleeve pixels that may show outside the cloak's silhouette mid-walk, at 2 mm a
/// pixel: 1,000, which is a sliver at the cuff and not a bare arm.
const MOST_SLEEVE_OUTSIDE: usize = 1_000;

/// The idle pose the player's figure stands in: the figure at rest, swaying from foot to
/// foot as `animate` sways it. The sway is what lifts the tunic's edge above the cloak's.
fn idle_pose() -> LivingPose {
  let mut gait = Gait::starting(0.0);
  let mut pose = FigurePose {
    body_lean: 0.0,
    body_sway: 0.0,
    body_lift: 0.0,
    legs: [[0.0; 2]; 2],
    arms: [[0.0; 3]; 2],
    cloak: 0.0,
  };

  // Half a second of standing still: the sway has reached its full reach by then.
  for _ in 0..30 {
    (gait, pose) = animate(&gait, 1.0 / 60.0, 0.0, Stance::Ground, 0.0);
  }

  LivingPose::Figure(pose)
}

/// How many pixels of the picture show the tunic on the trunk, from `view`, between the
/// waist and the shoulders. A pixel out past the trunk's own width is on an arm, and is
/// counted by the sleeves' own test instead.
fn tunic_on_the_trunk(seen: &[Option<Part>], across: usize, view: View) -> usize {
  let mut trunk = 0;

  for (at, part) in seen.iter().enumerate() {
    let x = -SPAN + (real(at % across) + 0.5) * PIXEL;
    let y = LOW + (real(at / across) + 0.5) * PIXEL;

    if !(TUNIC_BAND.0..=TUNIC_BAND.1).contains(&y) {
      continue;
    }

    // The cloak is open down the chest, so the tunic shows at the front by design. What
    // must not show is the back, and the back half of each side view: from the -x side the
    // back is picture x > 0, and from the +x side it is x < 0.
    let on_trunk = match view {
      View::Front => false,
      View::Back => x.abs() <= TRUNK_OUTSIDE,
      View::Left => x > 0.0,
      View::Right => x < 0.0,
    };

    if on_trunk && *part == Some(Part::Tunic) {
      trunk += 1;
    }
  }

  trunk
}

#[test]
fn no_tunic_shows_through_the_cloak_in_the_idle_pose() {
  // The tunic's top edge and the cloak's follow one line in x and y, the cloak's at a wider
  // reach. A figure that sways about its z axis lifts the tunic's edge, which is the nearer
  // the middle, above the cloak's, and a patch of tunic shows at the shoulder blade. The
  // tunic's edge is tucked below the cloak's so that it cannot.
  let model = LifeKind::Person.model(1.0, 0);
  let pose = idle_pose();

  for view in View::ALL {
    let (seen, across, _low) = picture(&model, &pose, view);
    let trunk = tunic_on_the_trunk(&seen, across, view);

    println!("idle, {}: {trunk} tunic pixels on the trunk", view.name());
    assert_eq!(
      trunk,
      0,
      "idle, {}: {trunk} tunic pixels show through the cloak",
      view.name()
    );
  }
}

/// The body's own skin at `y` metres up, as (half-width, half-depth) in metres: the
/// ellipse its rings make, taken from the skin's own corners. The corners are grouped by
/// the ring they lie on, each ring's widest across and deepest front to back, and the two
/// rings either side of `y` are joined in a straight line, which is the surface the skin is
/// drawn as.
fn neck_at(model: &LifeModel, y: f64) -> Option<(f64, f64)> {
  let mesh = &model.rungs[0].mesh;
  let rest = rest_offsets(&model.bones);
  let mut rings: std::collections::BTreeMap<usize, (f64, f64)> = std::collections::BTreeMap::new();

  for vertex in &mesh.vertices {
    // The trunk and the neck: the skin on the body's own bone, following no other.
    if part_of(vertex.dye) != Part::Skin || vertex.bone != 0 || vertex.weight_b != 0 {
      continue;
    }

    let offset = rest
      .get(usize::from(vertex.bone))
      .copied()
      .unwrap_or_default();
    let at = Vec3::from(vertex.position) + super::cloth_picture::offset_of(offset);
    let ring = super::cloth_picture::millimetres(f64::from(at.y));
    let entry = rings.entry(ring).or_insert((0.0, 0.0));

    entry.0 = entry.0.max(f64::from(at.x.abs()));
    entry.1 = entry.1.max(f64::from(at.z.abs()));
  }

  let at = super::cloth_picture::millimetres(y);
  let below = rings.range(..=at).next_back();
  let above = rings.range(at..).next();

  match (below, above) {
    (Some((low, &(low_across, low_depth))), Some((high, &(high_across, high_depth)))) => {
      let share = if high == low {
        0.0
      } else {
        real(at - low) / real(high - low)
      };

      Some((
        low_across + (high_across - low_across) * share,
        low_depth + (high_depth - low_depth) * share,
      ))
    }
    (Some((_, &(across, depth))), None) | (None, Some((_, &(across, depth)))) => {
      Some((across, depth))
    }
    (None, None) => None,
  }
}

/// Every corner of the collar's band, as (how far up, how far round, how far out) in
/// metres and radians: the cloak's dye on the body's own bone, close to the neck. The
/// cloak's own sheet is the same dye on the same bone, but stands far out from the neck,
/// so only the corners within a hand's width of the skin are the band.
fn collar_corners(model: &LifeModel) -> Vec<(f64, f64, f64)> {
  let mesh = &model.rungs[0].mesh;
  let rest = rest_offsets(&model.bones);
  let mut corners = Vec::new();

  for vertex in &mesh.vertices {
    // The collar is the cloak's piece: the hood is the same dye on the same bone, and its
    // own corners sit round the head.
    if part_of(vertex.dye) != Part::Cloak
      || vertex.bone != 0
      || vertex.piece != LifePiece::Cloak.number()
    {
      continue;
    }

    let offset = rest
      .get(usize::from(vertex.bone))
      .copied()
      .unwrap_or_default();
    let at = Vec3::from(vertex.position) + super::cloth_picture::offset_of(offset);
    let (y, out) = (f64::from(at.y), f64::from(at.x).hypot(f64::from(at.z)));

    if !(COLLAR_BAND.0..=COLLAR_BAND.1).contains(&y) || out > 0.16 {
      continue;
    }

    // The band is a closed loft round the neck, so every one of its corners is within a
    // few centimetres of the skin. The cloak's own top rows are the same dye on the same
    // bone but reach out over the shoulders, so they are not the band.
    if out > 0.16 {
      continue;
    }

    corners.push((y, f64::from(at.z).atan2(f64::from(at.x)), out));
  }

  corners
}

#[test]
fn the_collar_sits_on_the_neck_all_the_way_round() {
  // The collar was a lathe of fixed radii, 0.115 m at 1.50 m up, where the trapezius is
  // 0.143 m wide: it sat 16 mm inside the neck and the skin showed through it. It is built
  // from the body's own outline at each of its heights instead.
  let model = LifeKind::Person.model(1.0, 0);
  let corners = collar_corners(&model);
  let mut worst = (f64::MAX, 0.0_f64, 0.0_f64);
  let mut most = (f64::MIN, 0.0_f64, 0.0_f64);

  for &(y, angle, out) in &corners {
    let Some((across, depth)) = neck_at(&model, y) else {
      continue;
    };
    // The skin's own reach along the ray, as the ellipse the trunk's rings make.
    let (sin, cos) = angle.sin_cos();
    let skin = 1.0 / ((cos / across).powi(2) + (sin / depth).powi(2)).sqrt();
    let gap = out - skin;

    if gap < worst.0 {
      worst = (gap, y, angle);
    }

    if gap > most.0 {
      most = (gap, y, angle);
      println!("  most: y {y:.3} angle {angle:.2} out {out:.4} skin {skin:.4}");
    }
  }

  println!(
    "the collar stands {:.1} to {:.1} mm outside the neck, over {} corners",
    worst.0 * 1000.0,
    most.0 * 1000.0,
    corners.len()
  );
  assert!(
    corners.len() > 60,
    "only {} collar corners measured",
    corners.len()
  );
  assert!(
    worst.0 >= COLLAR_LEAST,
    "the collar sits {:.1} mm inside the neck at {:.3} m up, {:.0} degrees round",
    worst.0 * 1000.0,
    worst.1,
    worst.2.to_degrees()
  );
  assert!(
    most.0 <= COLLAR_MOST,
    "the collar stands {:.1} mm off the neck at {:.3} m up, {:.0} degrees round",
    most.0 * 1000.0,
    most.1,
    most.2.to_degrees()
  );
}

/// How many pixels of the picture show a sleeve outside the cloak's own silhouette, seen
/// from behind: a sleeve pixel out past the trunk's own width, which the cloak does not
/// cover. This is the count `person_cloak_arms` makes, and the one the fault was measured
/// by.
fn sleeve_outside_the_cloak(seen: &[Option<Part>], across: usize) -> usize {
  let mut outside = 0;

  for (at, part) in seen.iter().enumerate() {
    let x = -SPAN + (real(at % across) + 0.5) * PIXEL;
    let y = LOW + (real(at / across) + 0.5) * PIXEL;

    if !(0.84..=1.55).contains(&y) || x.abs() <= ARM_OUTSIDE {
      continue;
    }

    if *part == Some(Part::Tunic) {
      outside += 1;
    }
  }

  outside
}

#[test]
fn the_cloak_follows_the_arm_mid_walk() {
  // Mid-walk the arms swing about 1.4 cm outside the cloak, which a cloak hung from the
  // shoulders cannot cover without standing 4 cm off at rest. The cloak's side corners
  // below the shoulder follow the upper arm a little instead, fading out toward the front
  // and back edges and toward the hem, so the cloth is pressed out as the arm swings.
  let model = LifeKind::Person.model(1.0, 0);

  for (pose_name, pose) in poses() {
    let (seen, across, _low) = picture(&model, &pose, View::Back);
    let outside = sleeve_outside_the_cloak(&seen, across);

    println!("{pose_name}: {outside} sleeve pixels outside the cloak");

    if pose_name == "mid-walk" {
      assert!(
        outside <= MOST_SLEEVE_OUTSIDE,
        "{pose_name}: {outside} sleeve pixels outside the cloak, not {MOST_SLEEVE_OUTSIDE}"
      );
    }
  }
}

/// How many of the cloak's triangles face inward, in `pose`: a triangle whose outward face
/// points back toward the body's middle, which is a fold turned inside out.
fn cloak_triangles_facing_in(model: &LifeModel, pose: &LivingPose) -> (usize, usize) {
  let mesh = &model.rungs[0].mesh;
  let rest = rest_offsets(&model.bones);
  let matrices = render::rest_matrices(&model.bones, pose);
  let number = LifePiece::Cloak.number();
  let mut inward = 0;
  let mut total = 0;

  for triangle in mesh.indices.as_chunks::<3>().0 {
    if mesh.vertices[usize::try_from(triangle[0]).unwrap_or(0)].piece != number {
      continue;
    }

    let corners: Vec<Vec3> = triangle
      .iter()
      .map(|&corner| {
        let vertex = &mesh.vertices[usize::try_from(corner).unwrap_or(0)];
        let bone = usize::from(vertex.bone);
        let offset = rest.get(bone).copied().unwrap_or_default();
        let at_rest = Vec3::from(vertex.position) + super::cloth_picture::offset_of(offset);
        let share = f32::from(vertex.weight_b) / 255.0;
        let other = usize::from(vertex.bone_b);
        let a = matrices
          .get(bone)
          .copied()
          .unwrap_or(glam::Mat4::IDENTITY)
          .transform_point3(at_rest);
        let b = matrices
          .get(other)
          .copied()
          .unwrap_or(glam::Mat4::IDENTITY)
          .transform_point3(at_rest);

        a * (1.0 - share) + b * share
      })
      .collect();

    let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
    let middle = (corners[0] + corners[1] + corners[2]) / 3.0;

    total += 1;

    if normal.dot(Vec3::new(middle.x, 0.0, middle.z)) < 0.0 {
      inward += 1;
    }
  }

  (inward, total)
}

#[test]
fn the_cloak_does_not_turn_inside_out_when_it_follows_the_arm() {
  // The cloak is a sheet with two faces, so half its triangles face inward by construction.
  // What must not happen is that following the arm turns any more of them: a fold that has
  // been pulled through itself.
  let model = LifeKind::Person.model(1.0, 0);
  let mut counts = Vec::new();

  for (pose_name, pose) in poses() {
    let (inward, total) = cloak_triangles_facing_in(&model, &pose);

    println!("{pose_name}: {inward} of {total} cloak triangles face inward");
    counts.push((pose_name, inward, total));
  }

  let (_, at_rest, total) = counts[0];

  // The cloak is a sheet, so its inner face is half its triangles. Following the arm may
  // turn a fold a little, but it must not turn the cloth through itself: a few triangles
  // more than at rest is a fold, a great many is the cloak inside out.
  for (pose_name, inward, _) in &counts[1..] {
    assert!(
      *inward <= at_rest + total / 20,
      "{pose_name}: {inward} of {total} cloak triangles face inward, {at_rest} at rest"
    );
  }
}
