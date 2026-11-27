//! The colours of a stone: its beds in differing tones, moss on top, lichen on its
//! sides, damp at its foot and dark in its cracks.

use rules::color::srgb_to_linear;

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::number::{place, real, whole};

use super::dice::Dice;
use super::parted::parted;
use super::parts::Parts;
use super::stone::Stone;

/// The colours of one kind of stone, as sRGB bytes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct StoneTones {
  /// The rock itself.
  pub(super) rock: [u8; 3],
  /// What grows on its upper faces, if anything does.
  pub(super) moss: Option<[u8; 3]>,
  /// What crusts its sides, if anything does.
  pub(super) lichen: Option<[u8; 3]>,
}

/// How bright each of three successive beds is against the rock's own colour: one as it
/// is, one darker, one paler, so the bedding reads as bands.
const BED_TONES: [f64; 3] = [1.0, 0.86, 1.1];

/// How bright the foot of a stone is against its colour: the band next to the ground
/// stays damp and stained by soil.
const DAMP_TONE: f64 = 0.7;

/// How bright the floor of a crack is against the rock's colour: it never sees the sky.
const CRACK_TONE: f64 = 0.4;

/// Height of the damp band at a stone's foot, as a share of its height.
const DAMP_SHARE: f64 = 0.1;

/// How far into a crack a face must lie to be painted as its floor, 0–1.
const CRACK_FLOOR: f64 = 0.15;

/// How far a stone's colour wanders from point to point, as a share.
pub(super) const MOTTLE: f64 = 0.1;

/// How much darker a stone's underside is than its top. Same value as the `shade` of
/// 0.3 in `renderer/models/props/rock.js`.
pub(super) const UNDERSIDE: f64 = 0.3;

/// How squarely a face must look upward before moss takes on it: the cosine of about
/// 50° from upright, since moss needs a face that holds water.
const MOSS_FACING: f64 = 0.62;

/// How squarely a face may look upward and still take lichen rather than moss.
const LICHEN_FACING: f64 = 0.5;

/// The share of the patch pattern's range above which moss grows: about a third of the
/// upward faces.
const MOSS_COVER: f64 = 0.1;

/// The share of the patch pattern's range above which lichen grows: a few blotches.
const LICHEN_COVER: f64 = 0.55;

/// How many patches lie across a stone: the pattern repeats this many times over its
/// width.
const PATCHES_ACROSS: f64 = 3.1;

/// The fewest triangles a stone needs before it is worth painting in bands and patches:
/// below this a face is larger than a patch and the patches turn to tiles.
const FEWEST_TO_BAND: usize = 1_200;

/// The coats a stone's faces are sorted into, in the order they are painted: three beds,
/// moss, lichen, the damp foot, the floor of a crack.
const COATS: usize = 7;

/// Adds a stone to `parts`, painted. A stone of enough triangles is painted bed by bed
/// with patches of moss and lichen, a damp foot and dark cracks; a coarser one in its
/// rock colour alone.
pub(super) fn paint_stone(parts: &mut Parts, stone: &Stone, tones: &StoneTones, dice: &mut Dice) {
  let rock = Paint::new(tones.rock, Surface::Stone)
    .shaded(UNDERSIDE)
    .mottled(MOTTLE);
  let shape = &stone.shape;
  let (phase_x, phase_z) = (dice.angle(), dice.angle());

  if shape.triangles.len() < FEWEST_TO_BAND {
    // Too coarse for patches: the faces moss would grow on take the colour the moss
    // and the rock between its patches blur to, so the stone keeps its cast from afar.
    let mossy = tones.moss.map_or(rock, |moss| {
      let (moss, bare) = (srgb_to_linear(moss), srgb_to_linear(tones.rock));

      Paint::linear(
        [0, 1, 2].map(|channel| bare[channel] + (moss[channel] - bare[channel]) * MOSS_BLUR),
        Surface::Stone,
      )
      .mottled(MOTTLE)
    });
    let pieces = parted(shape, 2, |_, [a, b, c]| {
      usize::from((b - a).cross(c - a).unit_or(Vec3::Y).y > MOSS_FACING)
    });

    let crusted = tones.lichen.map_or(rock, |lichen| {
      let (lichen, bare) = (srgb_to_linear(lichen), srgb_to_linear(tones.rock));

      Paint::linear(
        [0, 1, 2].map(|channel| bare[channel] + (lichen[channel] - bare[channel]) * LICHEN_BLUR),
        Surface::Stone,
      )
      .shaded(UNDERSIDE)
      .mottled(MOTTLE)
    });

    for (piece, paint) in pieces.into_iter().zip([
      crusted.toned(COARSE_TONE - LEDGE_SHADE * stone.ledge),
      mossy,
    ]) {
      parts.solid(piece, paint, Shading::Soft, false);
    }

    return;
  }

  let (width, top) = shape
    .points
    .iter()
    .fold((0.0, 0.0), |most: (f64, f64), point| {
      (most.0.max(point.x.abs()), most.1.max(point.y))
    });
  let pitch = PATCHES_ACROSS * std::f64::consts::PI / width.max(f64::MIN_POSITIVE);
  // How far into a crack each triangle lies: as far as the shallowest of its corners,
  // so only faces wholly on a crack's floor are painted as it.
  let sunk: Vec<f64> = shape
    .triangles
    .iter()
    .map(|triangle| {
      triangle
        .iter()
        .filter_map(|corner| stone.cracked.get(place(*corner)).copied())
        .fold(1.0, f64::min)
    })
    .collect();
  let coat_of = |at: usize, [a, b, c]: [Vec3; 3]| {
    let middle = (a + b + c) * (1.0 / 3.0);
    let facing = (b - a).cross(c - a).unit_or(Vec3::Y).y;
    let patch = (middle.x * pitch + phase_x).sin() * (middle.z * pitch + phase_z).sin()
      + (middle.y * pitch * 2.0 + phase_x).sin() * PATCH_BREAKUP;
    let bed = (middle.dot(stone.bedding) / stone.bed)
      .floor()
      .rem_euclid(real(BED_TONES.len()));

    if sunk.get(at).copied().unwrap_or(0.0) > CRACK_FLOOR {
      6
    } else if tones.moss.is_some() && facing > MOSS_FACING && patch > MOSS_COVER {
      3
    } else if tones.lichen.is_some() && facing.abs() < LICHEN_FACING && -patch > LICHEN_COVER {
      4
    } else if middle.y < top * DAMP_SHARE {
      5
    } else {
      whole(bed).min(BED_TONES.len() - 1)
    }
  };
  let pieces = parted(shape, COATS, coat_of);
  let paints = [
    rock.toned(BED_TONES[0]),
    rock.toned(BED_TONES[1]),
    rock.toned(BED_TONES[2]),
    Paint::new(tones.moss.unwrap_or(tones.rock), Surface::Stone).mottled(MOTTLE),
    Paint::new(tones.lichen.unwrap_or(tones.rock), Surface::Stone).mottled(MOTTLE),
    rock.toned(DAMP_TONE),
    rock.toned(CRACK_TONE),
  ];

  for (piece, paint) in pieces.into_iter().zip(paints) {
    parts.solid(piece, paint, Shading::Soft, false);
  }
}

/// How much a second, finer pattern running up the stone breaks the edges of the
/// patches, as a share of the patch pattern's range.
const PATCH_BREAKUP: f64 = 0.35;

/// The share of moss in the colour a stone's upward faces blur to from afar: moss grows
/// on the half of the patch pattern above [`MOSS_COVER`], a little under half of them.
const MOSS_BLUR: f64 = 0.45;

/// The share of lichen in the colour a stone's sides blur to from afar: lichen crusts
/// the part of the patch pattern past [`LICHEN_COVER`], about a seventh of them.
const LICHEN_BLUR: f64 = 0.15;

/// How bright the sides of a smooth stone painted without bands are against one
/// painted with them: the darker beds, the damp foot and the cracks take a tenth off.
const COARSE_TONE: f64 = 0.9;

/// How much darker still the sides are for each share of the radius that the beds stand
/// out by: the ledges of a bedded slab shade the beds under them, which a stone too
/// coarse to have ledges must carry as colour. Measured on the slab, whose ledges of
/// 0.09 take another eighth off.
const LEDGE_SHADE: f64 = 1.5;
