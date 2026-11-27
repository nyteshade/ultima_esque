//! A recumbent effigy: a knight in harness lying on his tomb, hands joined in prayer.

use std::f64::consts::FRAC_PI_4;

use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading};

use super::super::super::form::{Ring, rounded, rounded_block};
use super::super::super::kit::Kit;
use super::canon::{
  CHEST, CHEST_DEPTH_HALF, CHEST_HALF, CHIN, CROTCH, HEAD_HALF, HEADS, HIP_HALF, SHOULDER_HALF,
  SHOULDERS, WAIST, WAIST_DEPTH_HALF, WAIST_HALF,
};
use super::effigy_limbs::{HANDS_HEIGHT, limbs};

/// How much larger than the bare head the helm is carved: a bascinet over an arming cap.
const HELM: f64 = 1.12;

/// How far the head is raised off the slab on its cushions, in heads, to the nape.
const HEAD_RAISED: f64 = 0.18;

/// The lower cushion: its width, thickness and length, in heads.
const CUSHION: [f64; 3] = [1.7, 0.12, 1.15];

/// The side of the upper cushion, set cornerwise on the lower, in heads.
const UPPER_CUSHION: f64 = 0.95;

/// How round the cushions' edges are, in heads.
const CUSHION_EDGE: f64 = 0.05;

/// How far the harness stands off the body, in heads: plate over an arming doublet.
pub(super) const PLATE: f64 = 0.06;

/// How far the skirt of the surcoat falls below the crotch, in heads.
const SKIRT: f64 = 0.55;

/// Sides of the body's and the limbs' cross-sections up close.
pub(super) const SIDES: (usize, usize) = (20, 12);

/// The height above the slab the effigy rises to, as a share of the figure's height:
/// its fingertips, a fifth of its length.
pub(super) const EFFIGY_RISE: f64 = HANDS_HEIGHT.1 / HEADS;

/// A recumbent knight of `paint`, `height` metres tall, lying on his back with the
/// crown of his head at `crown` on the slab and his feet to the south: his helmed head
/// on two cushions, a mail aventail over his shoulders, a breastplate and a short
/// surcoat, his arms bent to join his hands in prayer over his breast, a sword at his
/// side, his legs straight in plate with a cop on each knee and his feet upturned.
/// Every measure is taken from the canon of seven and a half heads.
pub(super) fn effigy(kit: &mut Kit, paint: &Paint, crown: Vec3, height: f64) {
  let head = height / HEADS;
  // A point of the figure: `along` heads from the crown, `aside` east and `up`
  // above the slab.
  let at = |along: f64, aside: f64, up: f64| crown + Vec3::new(aside, up, along) * head;
  // A cross-section of something lying on the slab: its underside rests there.
  let lying = |along: f64, aside: f64, half_width: f64, half_height: f64| Ring {
    center: at(along, aside, half_height),
    across: Vec3::X * (half_width * head),
    up: Vec3::Y * (half_height * head),
  };
  let sides = SIDES;

  // The trunk: shoulders, chest, waist, hips and the skirt of the surcoat.
  let mut trunk = vec![Ring::tip(at(SHOULDERS - TRUNK_ENDS, 0.0, CHEST_DEPTH_HALF))];

  trunk.extend(TRUNK.iter().map(|&(along, half_width, half_depth)| {
    lying(along, 0.0, half_width + PLATE, half_depth + PLATE)
  }));
  trunk.push(Ring::tip(at(
    CROTCH + SKIRT + TRUNK_ENDS,
    0.0,
    WAIST_DEPTH_HALF,
  )));

  kit.body(paint, &trunk, sides.0);

  // The head in its helm, and the mail that falls from it over the shoulders.
  let skull = HEAD_RAISED + HEAD_HALF.1 * HELM;
  let helm: Vec<(Vec3, f64, f64)> = HELM_SECTIONS
    .iter()
    .map(|&(along, share)| {
      (
        at(CHIN * along, 0.0, skull),
        HEAD_HALF.0 * HELM * head * share,
        HEAD_HALF.1 * HELM * head * share,
      )
    })
    .collect();

  kit.body(paint, &rounded(&helm, Vec3::X, Vec3::Y, HELM_ENDS), sides.0);

  if kit.shows(VISOR.0 * head) {
    // The visor: a blunt snout of plate over the face, which looks straight up.
    kit.turned(
      paint,
      &[
        (VISOR.0 * head, 0.0),
        (VISOR.0 * head * VISOR_SNOUT, VISOR.1 * head * VISOR_SNOUT),
        (0.0, VISOR.1 * head),
      ],
      sides.1,
      at(
        CHIN * HELM_SECTIONS[1].0,
        0.0,
        skull + HEAD_HALF.1 * HELM * VISOR_SET,
      ),
    );
  }
  // The aventail: from under the helm out over the shoulders.
  kit.body(
    paint,
    &[
      Ring {
        center: at(CHIN * HELM_SECTIONS[2].0, 0.0, skull),
        across: Vec3::X * (HEAD_HALF.0 * head),
        up: Vec3::Y * (HEAD_HALF.1 * head * HELM_SECTIONS[2].1),
      },
      lying(
        SHOULDERS + TRUNK_ENDS,
        0.0,
        SHOULDER_HALF * AVENTAIL,
        CHEST_DEPTH_HALF * AVENTAIL + PLATE,
      ),
    ],
    sides.0,
  );

  if kit.shows(CUSHION[1] * head) {
    cushions(kit, paint, at(CHIN / 2.0, 0.0, 0.0), head);
  }

  limbs(kit, paint, crown, head);
}

/// The two cushions under the head: one square to the slab, one cornerwise on it.
fn cushions(kit: &mut Kit, paint: &Paint, under: Vec3, head: f64) {
  let steps = kit.detail.bands(CUSHION_STEPS);
  let lower = CUSHION.map(|part| part * head);

  kit.solid(
    rounded_block(lower, CUSHION_EDGE * head, steps).moved(under),
    paint,
    Shading::Round,
  );

  let upper = [
    UPPER_CUSHION * head,
    HEAD_RAISED * head - lower[1],
    UPPER_CUSHION * head,
  ];
  let cornerwise = Frame::IDENTITY
    .turned_y(FRAC_PI_4)
    .moved(under + Vec3::Y * lower[1]);

  kit.solid(
    rounded_block(upper, CUSHION_EDGE * head, steps).placed(&cornerwise),
    paint,
    Shading::Round,
  );
}

/// How many steps round each end of the helm off.
const HELM_ENDS: usize = 4;

/// How many strips a cushion's edge is rounded in, up close.
const CUSHION_STEPS: usize = 3;

/// The trunk as cross-sections, each (heads from the crown, half-width, half-depth in
/// heads) before the harness is added: the shoulders, the chest, the ribs, the waist,
/// the hips and the hem of the surcoat's skirt.
const TRUNK: [(f64, f64, f64); 6] = [
  (SHOULDERS, SHOULDER_HALF - 0.1, CHEST_DEPTH_HALF - 0.08),
  (CHEST, CHEST_HALF, CHEST_DEPTH_HALF),
  (
    (CHEST + WAIST) / 2.0,
    (CHEST_HALF + WAIST_HALF) / 2.0,
    CHEST_DEPTH_HALF - 0.03,
  ),
  (WAIST, WAIST_HALF, WAIST_DEPTH_HALF),
  (CROTCH, HIP_HALF, WAIST_DEPTH_HALF),
  (CROTCH + SKIRT, HIP_HALF + PLATE, WAIST_DEPTH_HALF - 0.08),
];

/// How far beyond its first and last cross-sections the trunk is closed, in heads.
const TRUNK_ENDS: f64 = 0.1;

/// The helm as cross-sections, each (share of the head's length from the crown, share
/// of the helm's full girth): the brow, the temples and the jaw.
const HELM_SECTIONS: [(f64, f64); 3] = [(0.3, 0.85), (0.55, 1.0), (0.82, 0.82)];

/// How wide the aventail spreads on the shoulders, as a share of their width.
const AVENTAIL: f64 = 0.8;

/// The visor: its radius where it meets the helm and how far it stands out over the
/// face, in heads. The blunt snout of a bascinet of about 1400.
const VISOR: (f64, f64) = (0.3, 0.3);

/// How far along the visor its snout begins to round off, as a share of its length.
const VISOR_SNOUT: f64 = 0.6;

/// How far up from the middle of the helm the visor is set, as a share of the helm's
/// half-depth: just under the surface, so it grows out of the skull.
const VISOR_SET: f64 = 0.75;
