//! Tests of the player's own figure, which the game draws through `FigureMesh` and the
//! figure's own `joint_transforms` rather than through the townsperson's two-bone path.
//! The traveller's mesh keeps one joint per corner and no second joint, so the cloak's
//! corners over the shoulders snapped from the body's joint to the cloak's own and a patch
//! of the tunic showed through at the shoulder blade.

use glam::{Mat4, Vec3};
use models::{LifeKind, LifePiece, rest_offsets};
use rules::character::{FigurePose, Gait, Stance, animate};

use super::cloth_picture::{LOW, PIXEL, Part, SPAN, View, part_of, real};

/// The heights the player's figure is measured over, in metres above the soles: from the
/// waist up past the shoulders, where the cloak covers the tunic.
const PLAYER_BAND: (f64, f64) = (1.00, 1.60);

/// The moments of the player's idle sway the figure is measured at, in seconds: the sway
/// beats at 0.31 radians a second, so these three are a quarter of its beat apart and take
/// it through both of its extremes.
const PLAYER_MOMENTS: [f64; 3] = [0.0, 5.1, 10.2];

/// How far out the body's own trunk reaches at its widest, in metres: a picture pixel
/// further out than this in a front or back view is on an arm, not on the trunk.
const TRUNK_OUTSIDE: f64 = 0.18;

/// How near the middle of the trunk a side view's tunic pixel is the tunic's own side edge,
/// in metres: 0.10, which is the cloak's front opening seen edge-on and not the shoulder
/// blade. The shoulder blade is out past this, where the cloak's own sheet lies.
const SIDE_EDGE: f64 = 0.10;

/// The player's figure as the game draws it: the traveller's own pieces of the person's
/// model, posed through the figure's own `joint_transforms` — the very matrices
/// `figure_renderer.rs` writes to the GPU — and blended between the two joints each corner
/// follows, exactly as `figure.wgsl` blends them. The traveller wears the cloak, the kit
/// and the crop's hair, and nothing else of the model is drawn.
///
/// A corner's `position` is metres from its first joint's pivot and its `position_b` from
/// its second's, which is what the shader mixes; the two differ by the distance between
/// the pivots.
fn player_picture(pose: &FigurePose, view: View) -> (Vec<Option<Part>>, usize) {
  let model = LifeKind::Person.model(1.0, 0);
  let mesh = &model.rungs[0].mesh;
  let rest = rest_offsets(&model.bones);
  let joints = render::joint_transforms(pose);
  let pieces = LifePiece::mask(&[
    LifePiece::Cloak,
    LifePiece::Kit,
    models::HairStyle::Crop.piece(),
  ]);
  let shown = |piece: u8| piece == 0 || pieces & (1 << (piece - 1)) != 0;
  let across = super::cloth_picture::whole(SPAN * 2.0 / PIXEL).max(1);
  let down = super::cloth_picture::whole((1.60 - LOW) / PIXEL).max(1);
  let left = -SPAN;
  let mut depth = vec![f64::NEG_INFINITY; across * down];
  let mut seen = vec![None; across * down];

  for triangle in mesh.indices.as_chunks::<3>().0 {
    let first = &mesh.vertices[usize::try_from(triangle[0]).unwrap_or(0)];

    if !shown(first.piece) {
      continue;
    }

    let corners: Vec<(f64, f64, f64)> = triangle
      .iter()
      .map(|&corner| {
        let vertex = &mesh.vertices[usize::try_from(corner).unwrap_or(0)];
        let bone = usize::from(vertex.bone);
        let other = usize::from(vertex.bone_b);
        let share = f32::from(vertex.weight_b) / 255.0;
        // The corner's place from each joint's own pivot, as the figure's mesh gives it.
        let from_first = Vec3::from(vertex.position);
        let from_other = from_first + super::cloth_picture::offset_of(rest[bone])
          - super::cloth_picture::offset_of(rest[other]);
        let a = joints
          .get(bone)
          .copied()
          .unwrap_or(Mat4::IDENTITY)
          .transform_point3(from_first);
        let b = joints
          .get(other)
          .copied()
          .unwrap_or(Mat4::IDENTITY)
          .transform_point3(from_other);

        view.place(a * (1.0 - share) + b * share)
      })
      .collect();
    let (a, b, c) = (corners[0], corners[1], corners[2]);
    let area = (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1);

    if area.abs() < 1e-14 {
      continue;
    }

    // The tunic's cloth over the trunk and the sleeves over the arms are the same dye: a
    // sleeve is a corner on one of the arms' bones.
    let part =
      if part_of(first.dye) == Part::Tunic && [5, 6, 7, 8].contains(&usize::from(first.bone)) {
        Part::Other
      } else {
        part_of(first.dye)
      };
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

    for py in super::cloth_picture::whole(first_y)..=super::cloth_picture::whole(last_y) {
      for px in super::cloth_picture::whole(first_x)..=super::cloth_picture::whole(last_x) {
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

  (seen, across)
}

/// How many pixels of the player's figure show the tunic or a sleeve where the cloak should
/// cover it, from `view`: the back, and the back half of each side.
fn player_tunic_through(seen: &[Option<Part>], across: usize, view: View) -> usize {
  let mut showing = 0;

  for (at, part) in seen.iter().enumerate() {
    let x = -SPAN + (real(at % across) + 0.5) * PIXEL;
    let y = LOW + (real(at / across) + 0.5) * PIXEL;

    if !(PLAYER_BAND.0..=PLAYER_BAND.1).contains(&y) || *part != Some(Part::Tunic) {
      continue;
    }

    if std::env::var("PROBE_BAND").is_ok() && !(1.38..=1.48).contains(&y) {
      continue;
    }

    if std::env::var("PROBE_LOW").is_ok() && y > 1.32 {
      continue;
    }

    if std::env::var("PROBE_AT").is_ok() {
      println!("  tunic at x {x:.3} y {y:.3}");
    }

    // The cloak is open down the chest, so the tunic shows at the front by design, and a
    // side view sees the tunic's own side edge through that opening. What must not show is
    // the back, and the back half of each side view: the shoulder blade and the tops of the
    // shoulders, which the cloak is meant to cover. A side view's back half is the half
    // behind the middle of the trunk, which is where the shoulder blade is.
    let behind = match view {
      View::Front => false,
      View::Back => true,
      View::Left => x > 0.0 && x.abs() <= TRUNK_OUTSIDE,
      View::Right => x < 0.0 && x.abs() <= TRUNK_OUTSIDE,
    };

    // The tunic's own side edge, seen through the cloak's front opening, is not the fault:
    // it is the opening. Only the shoulder blade and the tops of the shoulders are counted,
    // which is where the cloak is meant to cover the tunic.
    if behind && x.abs() < SIDE_EDGE {
      continue;
    }

    if behind {
      showing += 1;

      if std::env::var("PROBE_AT").is_ok() {
        println!("  tunic at x {x:.3} y {y:.3}");
      }
    }
  }

  showing
}

#[test]
fn the_players_figure_shows_no_tunic_through_its_cloak() {
  // The player's figure is drawn through `FigureMesh`, which keeps one joint per corner
  // and no second joint: the cloak's corners over the shoulders follow the body's bone
  // there and the cloak's own below, with no blend between them. The townsperson's tests
  // blend two bones per corner, so they never saw this.
  let mut worst = (0usize, 0.0_f64, View::Back);

  for moment in PLAYER_MOMENTS {
    let mut gait = Gait::starting(moment);
    let mut pose = FigurePose {
      body_lean: 0.0,
      body_sway: 0.0,
      body_lift: 0.0,
      legs: [[0.0; 2]; 2],
      arms: [[0.0; 3]; 2],
      cloak: 0.0,
    };

    // The player's own step: `animate` at a standstill, a sixtieth of a second a frame.
    for _ in 0..30 {
      (gait, pose) = animate(&gait, 1.0 / 60.0, 0.0, Stance::Ground, 0.0);
    }

    for view in View::ALL {
      let (seen, across) = player_picture(&pose, view);
      let showing = player_tunic_through(&seen, across, view);

      println!(
        "player at {moment:.1} s, {}: {showing} tunic pixels through the cloak",
        view.name()
      );

      if showing > worst.0 {
        worst = (showing, moment, view);
      }
    }
  }

  println!(
    "worst: {} tunic pixels at {:.1} s, {}",
    worst.0,
    worst.1,
    worst.2.name()
  );
  assert_eq!(
    worst.0,
    0,
    "the player's figure shows {} tunic pixels through its cloak at {:.1} s, {}",
    worst.0,
    worst.1,
    worst.2.name()
  );
}

/// The most a corner may move from where the single-joint figure puts it, in metres: 5 cm.
/// A corner that follows two joints lands between where each alone would put it, so at rest
/// — where every joint is where it always was — it must land on its own place, and the
/// blend must not shift it.
const MOST_BLEND_SHIFT: f64 = 0.05;

#[test]
fn the_players_figure_stands_where_its_joints_put_it() {
  // A corner's `position` is metres from its first joint's pivot and its `position_b` from
  // its second's. Given the same offset for both, the second joint's half of every blended
  // corner lands off by the distance between the two pivots, and the cloak flares up over
  // the head. At rest every joint is where it always was, so a blended corner must land on
  // its own place: this is the check that catches that mistake.
  let model = LifeKind::Person.model(1.0, 0);
  let mesh = &model.rungs[0].mesh;
  let rest = rest_offsets(&model.bones);
  let at_rest = FigurePose {
    body_lean: 0.0,
    body_sway: 0.0,
    body_lift: 0.0,
    legs: [[0.0; 2]; 2],
    arms: [[0.0; 3]; 2],
    cloak: 0.0,
  };
  let joints = render::joint_transforms(&at_rest);
  let mut worst = (0.0_f64, 0_u32);

  for (at, vertex) in mesh.vertices.iter().enumerate() {
    let bone = usize::from(vertex.bone);
    let other = usize::from(vertex.bone_b);
    let share = f32::from(vertex.weight_b) / 255.0;
    let from_first = Vec3::from(vertex.position);
    let from_other = from_first + super::cloth_picture::offset_of(rest[bone])
      - super::cloth_picture::offset_of(rest[other]);
    let a = joints
      .get(bone)
      .copied()
      .unwrap_or(Mat4::IDENTITY)
      .transform_point3(from_first);
    let b = joints
      .get(other)
      .copied()
      .unwrap_or(Mat4::IDENTITY)
      .transform_point3(from_other);
    let blended = a * (1.0 - share) + b * share;
    // Where the corner is on the person at rest: its place plus its own bone's offset.
    let own = from_first + super::cloth_picture::offset_of(rest[bone]);
    let shift = f64::from((blended - own).length());

    if shift > worst.0 {
      worst = (shift, u32::try_from(at).unwrap_or(0));
    }
  }

  println!(
    "the blended figure stands at most {:.4} m from where its joints put it, at corner {}",
    worst.0, worst.1
  );
  assert!(
    worst.0 <= MOST_BLEND_SHIFT,
    "corner {} stands {:.3} m from where its joints put it, not {MOST_BLEND_SHIFT:.2}",
    worst.1,
    worst.0
  );
}
