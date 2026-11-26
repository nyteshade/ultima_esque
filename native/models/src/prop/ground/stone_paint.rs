//! The colours of a stone: its beds in differing tones, moss on top, lichen on its sides.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::number::place;
use crate::shape::Shape;

use super::dice::Dice;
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
const BED_TONES: [f64; 3] = [1.0, 0.88, 1.1];

/// How far a stone's colour wanders from point to point, as a share.
const MOTTLE: f64 = 0.08;

/// How much darker a stone's underside is than its top. Same value as the `shade` of
/// 0.3 in `renderer/models/props/rock.js`.
const UNDERSIDE: f64 = 0.3;

/// How squarely a face must look upward before moss takes on it: the cosine of about
/// 50° from upright, since moss needs a face that holds water.
const MOSS_FACING: f64 = 0.62;

/// How squarely a face may look upward and still take lichen rather than moss.
const LICHEN_FACING: f64 = 0.5;

/// The share of the patch pattern's range above which moss grows: about a third of the
/// upward faces.
const MOSS_COVER: f64 = 0.1;

/// The share of the patch pattern's range above which lichen grows: a few blotches.
const LICHEN_COVER: f64 = 0.45;

/// How many patches lie across a stone: the pattern repeats this many times over its
/// width.
const PATCHES_ACROSS: f64 = 1.6;

/// The fewest triangles a stone needs before it is worth painting in bands and patches:
/// below this (a ball cut once) a face is larger than a patch.
const FEWEST_TO_BAND: usize = 320;

/// Which paint a face of a stone takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Coat {
  /// One of the three bed tones.
  Bed(usize),
  /// Moss.
  Moss,
  /// Lichen.
  Lichen,
}

/// Adds a stone to `parts`, painted. A stone of enough triangles is painted bed by bed
/// with patches of moss and lichen; a coarser one in its rock colour alone.
pub(super) fn paint_stone(parts: &mut Parts, stone: &Stone, tones: &StoneTones, dice: &mut Dice) {
  let rock = Paint::new(tones.rock, Surface::Stone)
    .shaded(UNDERSIDE)
    .mottled(MOTTLE);
  let shape = &stone.shape;

  if shape.triangles.len() < FEWEST_TO_BAND {
    parts.solid(shape.clone(), rock, Shading::Soft, false);

    return;
  }

  let (phase_x, phase_z) = (dice.angle(), dice.angle());
  let width = shape
    .points
    .iter()
    .fold(0.0, |most: f64, point| most.max(point.x.abs()));
  let pitch = PATCHES_ACROSS * std::f64::consts::PI / width.max(f64::MIN_POSITIVE);
  let coat_of = |[a, b, c]: [Vec3; 3]| {
    let middle = (a + b + c) * (1.0 / 3.0);
    let facing = (b - a).cross(c - a).unit_or(Vec3::Y).y;
    let patch = (middle.x * pitch + phase_x).sin() * (middle.z * pitch + phase_z).sin();
    let bed = (middle.dot(stone.bedding) / stone.bed)
      .floor()
      .rem_euclid(crate::number::real(BED_TONES.len()));

    if tones.moss.is_some() && facing > MOSS_FACING && patch > MOSS_COVER {
      Coat::Moss
    } else if tones.lichen.is_some()
      && facing < LICHEN_FACING
      && facing > -LICHEN_FACING
      && -patch > LICHEN_COVER
    {
      Coat::Lichen
    } else {
      Coat::Bed(crate::number::whole(bed).min(BED_TONES.len() - 1))
    }
  };
  let coats: Vec<Coat> = shape.corners().map(coat_of).collect();
  let wanted = [
    Coat::Bed(0),
    Coat::Bed(1),
    Coat::Bed(2),
    Coat::Moss,
    Coat::Lichen,
  ];

  for coat in wanted {
    let mut piece = Shape::new();
    let mut slot = vec![u32::MAX; shape.points.len()];

    for (triangle, _) in shape
      .triangles
      .iter()
      .zip(&coats)
      .filter(|(_, own)| **own == coat)
    {
      let corners = triangle.map(|corner| {
        let at = place(corner);
        let (kept, &point) = (slot.get_mut(at)?, shape.points.get(at)?);

        if *kept == u32::MAX {
          *kept = piece.point(point);
        }

        Some(*kept)
      });

      if let [Some(a), Some(b), Some(c)] = corners {
        piece.triangle(a, b, c);
      }
    }

    let paint = match coat {
      Coat::Bed(tone) => rock.toned(BED_TONES.get(tone).copied().unwrap_or(1.0)),
      Coat::Moss => Paint::new(tones.moss.unwrap_or(tones.rock), Surface::Leaf).mottled(MOTTLE),
      Coat::Lichen => {
        Paint::new(tones.lichen.unwrap_or(tones.rock), Surface::Stone).mottled(MOTTLE)
      }
    };

    parts.solid(piece, paint, Shading::Soft, false);
  }
}
