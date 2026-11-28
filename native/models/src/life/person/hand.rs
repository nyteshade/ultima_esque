//! A hand: a palm with its heel and a slight hollow, four fingers and a thumb, curled
//! gently when it hangs and closed round a handle when it holds one. Its pieces are
//! `hand_shape.rs`; this file sizes it, turns it onto the person and says how it is held.
//!
//! The lengths are real ones, from measurements of adult hands: a hand is 18 to 19.5 cm
//! from the wrist crease to the middle fingertip on a man and 16.5 to 18 cm on a woman,
//! and the palm is a little over half of that. The hand is built in its own space — x
//! toward the thumb, y up toward the wrist, z out of the palm — and then turned and moved
//! onto the person, so that the left hand is the right one mirrored.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::shape::Shape;

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::hand_shape::{FINGER_INSET, add_block, add_line, add_mitt, finger_line, thumb_line};
use super::palm::{MIDDLE_FINGER_SHARE, PALM_DEPTH_SHARE, Palm, add_palm};
use super::parts::{ELBOWS, SIDES};

/// How far from the middle of the body the arm hangs, in metres: the same value as the
/// elbow's `side * 0.25` in `rules::character::Joint::pivot`.
const ARM_OUT: f64 = 0.25;

/// How high the wrist crease is above the soles, in metres: the bare wrist of the arm
/// (`WRIST` in `limbs.rs`) ends at 0.9 m, and the hand hangs from there.
const WRIST_HEIGHT: f64 = 0.9;

/// How far forward of the body's middle the wrist crease is, in metres: the arm's own
/// forward lean at the wrist.
const WRIST_FORWARD: f64 = 0.006;

/// The radius of the largest handle a person carries, in metres: the hoe's and the spear's
/// shaft (`carried.rs`).
pub(super) const HANDLE_RADIUS: f64 = 0.017;

/// How far out of the palm the middle of that handle lies, in metres, in the hand's own
/// space: clear of the palm's face, so that the fingers reach round it. The shaft runs
/// along the hand's own x, the tunnel a hanging hand's closed fingers make.
pub(super) const HANDLE_OUT: f64 = 0.030;

/// A hand's size in metres: how long it is from the wrist crease to the middle fingertip,
/// and how wide the palm is across the knuckles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandSize {
  /// Wrist crease to the tip of the middle finger, in metres.
  pub length: f64,
  /// The palm across the knuckles, in metres.
  pub width: f64,
}

impl HandSize {
  /// An adult man's hand at the middle of the measured range: 18.75 cm long and 8.5 cm
  /// across the knuckles. The measured ranges are 18–19.5 cm and 8–9 cm.
  pub const MANS: Self = Self {
    length: 0.1875,
    width: 0.085,
  };

  /// An adult woman's hand at the middle of the measured range: 17.25 cm long and 7.5 cm
  /// across the knuckles. The measured ranges are 16.5–18 cm and 7–8 cm.
  pub const WOMANS: Self = Self {
    length: 0.1725,
    width: 0.075,
  };

  /// The one hand every drawn person shares, since one mesh serves them all: 18 cm long
  /// and 8 cm across, which is inside both the men's and the women's measured ranges.
  pub const SHARED: Self = Self {
    length: 0.18,
    width: 0.08,
  };

  /// The hand of the person numbered `number`: a man's or a woman's, chosen by the number
  /// itself. A drawn person shares one mesh, so this is for measuring a hand and for a
  /// mesh built for one person rather than for a crowd.
  #[must_use]
  pub fn of_number(number: u64) -> Self {
    if number.is_multiple_of(2) {
      Self::MANS
    } else {
      Self::WOMANS
    }
  }

  /// How long the palm is, wrist crease to the knuckles, in metres.
  pub(super) fn palm(self) -> f64 {
    self.length * (1.0 - MIDDLE_FINGER_SHARE)
  }

  /// How thick the palm is front to back, in metres.
  pub(super) fn depth(self) -> f64 {
    self.width * PALM_DEPTH_SHARE
  }
}

/// How a hand is held.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HandGrip {
  /// Hanging at rest: the fingers curled gently.
  Relaxed,
  /// Closed round a carried handle of the size `carried.rs` gives a shaft. One mesh serves
  /// every person, so the hand a person is drawn with hangs at rest; this is the pose the
  /// carried shafts are placed to meet, and what a hand built for one person uses.
  Holding,
}

/// The shaft a closed hand wraps round: the line its middle runs along and its radius, in
/// the person's own space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handle {
  /// One end of the shaft's middle line.
  pub from: Vec3,
  /// The other end.
  pub to: Vec3,
  /// The shaft's radius, in metres.
  pub radius: f64,
}

/// A built hand: its mesh on the person's bones, and the measurements it was built from,
/// which the tests hold against real hands.
#[derive(Debug, Clone, PartialEq)]
pub struct Hand {
  /// The hand's mesh, placed on the person as it stands at rest.
  pub mesh: LifeMesh,
  /// Wrist crease to the middle fingertip along the finger, in metres.
  pub length: f64,
  /// The palm across the knuckles, in metres.
  pub width: f64,
  /// Where each fingertip ends, in the person's own space: the index, middle, ring and
  /// little fingers, then the thumb.
  pub fingertips: [Vec3; 5],
  /// The middle line of each of the four fingers, from its knuckle to its tip, in the
  /// person's own space.
  pub fingers: [Vec<Vec3>; 4],
  /// The middle line of the thumb.
  pub thumb: Vec<Vec3>,
  /// Where the wrist crease is on the person, in metres: the hand hangs from it.
  pub wrist: Vec3,
  /// The handle the hand closes round, for a [`HandGrip::Holding`] hand.
  pub handle: Option<Handle>,
}

/// Where a point of the hand's own space lies in the person's: turned so that the palm
/// faces the body and the thumb points forward, then moved to the wrist.
fn place(side: f64, local: Vec3) -> Vec3 {
  Vec3::new(
    side.mul_add(-local.z, ARM_OUT * side),
    WRIST_HEIGHT + local.y,
    WRIST_FORWARD + local.x,
  )
}

/// A shape of the hand's own space, placed on the person on `side`. The left hand is the
/// right one mirrored, which turns its faces inward, so its triangles are turned back.
pub(super) fn put(shape: Shape, side: f64) -> Shape {
  let placed = shape.bent(|point| place(side, point));

  if side < 0.0 {
    placed.inside_out()
  } else {
    placed
  }
}

/// One hand of a person on `hung`, on `side` (-1 for the left, 1 for the right), at
/// `detail`'s step of detail, held as `grip` says and as big as `size` says.
#[must_use]
pub fn hand(side: f64, detail: Detail, grip: HandGrip, size: HandSize, hung: Hung) -> Hand {
  let mut mesh = LifeMesh::new();
  let palm = Palm::of(size);
  let mut fingertips = [Vec3::ZERO; 5];
  let mut fingers: [Vec<Vec3>; 4] = std::array::from_fn(|_| Vec::new());

  let mut lines: [Vec<(Vec3, f64)>; 4] = std::array::from_fn(|_| Vec::new());

  for (at, &out) in FINGER_INSET.iter().enumerate() {
    let line = finger_line(&palm, size, at, out, grip);

    fingertips[at] = place(side, last_point(&line));
    fingers[at] = line.iter().map(|&(at, _)| place(side, at)).collect();
    lines[at] = line;
  }

  let thumb = thumb_line(&palm, size, grip);

  fingertips[4] = place(side, last_point(&thumb));
  add_palm(&mut mesh, &detail, side, &palm, hung);

  // Up close every finger is its own tube; across a street the four are one block; further
  // off a hand is a mitt with a thumb.
  if detail.lod == Lod::Near {
    for line in &lines {
      add_line(&mut mesh, &detail, side, line, hung);
    }
  } else if detail.lod == Lod::Middle {
    add_block(&mut mesh, &detail, side, &lines[1], &palm, hung);
  } else {
    add_mitt(&mut mesh, &detail, side, &lines[1], &palm, hung);
  }

  add_line(&mut mesh, &detail, side, &thumb, hung);

  Hand {
    mesh,
    length: size.length,
    width: palm.width,
    fingertips,
    fingers,
    thumb: thumb.iter().map(|&(at, _)| place(side, at)).collect(),
    wrist: place(side, Vec3::ZERO),
    handle: match grip {
      HandGrip::Holding => {
        let (across, down) = (palm.width * 0.6, -palm.length);

        Some(Handle {
          from: place(side, Vec3::new(-across, down, HANDLE_OUT)),
          to: place(side, Vec3::new(across, down, HANDLE_OUT)),
          radius: HANDLE_RADIUS,
        })
      }
      HandGrip::Relaxed => None,
    },
  }
}

/// Adds both hands to a person's mesh, each on the elbow's bone as the arm's is, both
/// hanging at rest. One mesh serves every person, so the rest pose is the one drawn; the
/// closed grip is what `carried.rs` places its shafts to meet.
pub(super) fn add_hands(mesh: &mut LifeMesh, detail: &Detail) {
  for (index, side) in SIDES.into_iter().enumerate() {
    let built = hand(
      side,
      *detail,
      HandGrip::Relaxed,
      HandSize::SHARED,
      Hung::on(ELBOWS[index]).dyed(Dye::Skin),
    );

    mesh.absorb(built.mesh);
  }
}

/// The point a finger ends at: the last place it has a thickness.
fn last_point(line: &[(Vec3, f64)]) -> Vec3 {
  line
    .iter()
    .rev()
    .find(|&&(_, radius)| radius > 0.0)
    .map(|&(at, _)| at)
    .unwrap_or(Vec3::ZERO)
}
