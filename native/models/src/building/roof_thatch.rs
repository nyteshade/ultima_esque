//! A coat of thatch on a gabled roof: thick, rounded over the ridge, ragged and undercut
//! at the eaves, with the straw's ends and strands as geometry.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};
use crate::number::{nearest, real};

use super::building_plan::BuildingPlan;
use super::gable_frame::GableFrame;
use super::lay::{Tones, box_on, loft, pieces_are_laid, rod, vary};

/// Thickness of a coat of thatch, in metres, square to the slope: 14 inches of long
/// straw, between the foot a new coat is laid at and the 16 inches old roofs reach.
pub(super) const THATCH_THICKNESS: f64 = 0.35;

/// How far along the ridge one ring of the coat is from the next up close, in metres: a
/// thatcher lays a strip (a "stulch") about 30 inches wide; a third of that follows the
/// lumps a yealm of straw makes.
const RING_SPACING: f64 = 0.25;

/// How many places across one slope the coat's surface is given, eaves to ridge, up
/// close: one every 20 cm of a 5 m slope.
const SLOPE_PLACES: usize = 24;

/// Radius the coat is rounded to over the ridge, in metres: straw bent over the apex
/// cannot turn sharper than about a hand.
const RIDGE_ROUND: f64 = 0.1;

/// How far the coat's surface wanders in and out from place to place, in metres: a
/// hand-laid coat is true to about an inch.
const LUMP: f64 = 0.014;

/// How far the eaves' edge wanders in and out along its length, in metres: thatch is
/// cut to a line with shears, and holds it to about two inches.
const RAGGED: f64 = 0.045;

/// Straw ends showing in each metre of eaves up close. A bundle's butt is about an inch
/// across; forty a metre in a 35 cm face leaves most of the face as the cut mass and
/// picks out the ends that stand proud.
const ENDS_PER_METRE: f64 = 40.0;

/// How far a straw end stands out of the eaves' face, least and most, in metres.
const END_PROUD: (f64, f64) = (0.015, 0.06);

/// Half the width of a straw end or a strand, in metres: a pinch of straws.
const STRAW: f64 = 0.008;

/// Strands lying proud on each square metre of the coat up close: the combed lines that
/// run down a thatch.
const STRANDS_PER_SQUARE_METRE: f64 = 22.0;

/// Length of a strand lying on the coat, least and most, in metres: long straw is 2 to
/// 3 feet, most of it buried.
const STRAND_LENGTH: (f64, f64) = (0.25, 0.6);

/// How far a strand stands proud of the coat, in metres.
const STRAND_PROUD: f64 = 0.012;

/// How far the ridge's extra coat reaches down each slope, least and most, in metres,
/// measured level: a block ridge is cut to a pattern of scallops 15 to 20 inches deep.
const BLOCK_REACH: (f64, f64) = (0.34, 0.46);

/// Thickness of the ridge's extra coat, in metres: 4 inches of sedge or straw.
const BLOCK_THICKNESS: f64 = 0.1;

/// Length of one scallop of the ridge's lower edge, in metres.
const SCALLOP: f64 = 0.6;

/// Thickness of a ligger, the split hazel rod that pins the ridge, in metres: an inch.
const LIGGER: f64 = 0.025;

/// How far from the ridge's line each ligger lies, measured level, in metres.
const LIGGER_PLACES: [f64; 2] = [0.1, 0.28];

/// How much lighter than the coat the ridge's liggers and spars are: peeled hazel.
const HAZEL_TONE: f64 = 1.25;

/// How much darker and lighter than the coat a straw end or strand may be, as factors.
const STRAW_TONES: (f64, f64) = (0.86, 1.14);

/// How much darker the ridge's extra coat is: sedge, or straw laid crossways.
const BLOCK_TONE: f64 = 0.88;

/// Seeds mixed in for each scattered part of a thatch, so none follows another.
const SEEDS: (u32, u32, u32) = (0x7468_6174, 0x656e_6473, 0x7374_7261);

impl BuildingPlan {
  /// Height above the eaves of the coat's surface at `across` from under the ridge,
  /// before its lumps: the slope's line `lift` above the rafters, rounded over the apex.
  fn thatch_surface(frame: &GableFrame, lift: f64, across: f64) -> f64 {
    frame.rise() + lift - ((across * frame.slope()).powi(2) + RIDGE_ROUND * RIDGE_ROUND).sqrt()
  }

  /// The coat of thatch over a gabled roof: one closed lumpy skin from eaves to eaves
  /// over the ridge, its eaves cut square to the slope so that the thickness shows as a
  /// deep undercut face; nearer to, the straw's ends on that face, strands down the
  /// slopes, and a block ridge pinned with liggers and cross spars.
  pub(super) fn thatch_coat(&self, frame: &GableFrame, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let (sin, cos) = frame.pitch.sin_cos();
    let lift = THATCH_THICKNESS / cos;
    let (reach, half) = (frame.reach(), frame.half_roof());
    let rings = detail
      .bands(nearest(half * 2.0 / RING_SPACING).max(2))
      .max(2);
    let places = detail.bands(SLOPE_PLACES).max(2);
    let lumpy = detail.shows(LUMP);
    let outline = |ring: usize| -> Vec<(f64, f64)> {
      // The eaves' edge wanders along the roof; the two eaves wander apart.
      let ragged = |side: usize| {
        if lumpy {
          (vary(SEEDS.0, ring, side) - 0.5) * 2.0 * RAGGED
        } else {
          0.0
        }
      };
      let (west, east) = (reach + ragged(0), reach + ragged(1));
      let mut points = Vec::with_capacity(places * 2 + 4);

      for place in 0..=places * 2 {
        let share = real(place) / real(places * 2);
        let across = -west + (west + east) * share;
        let lump = if lumpy && place > 0 && place < places * 2 {
          (vary(SEEDS.0, ring, place + 2) - 0.5) * 2.0 * LUMP
        } else {
          0.0
        };

        points.push((across, Self::thatch_surface(frame, lift, across) + lump));
      }

      // Back under the coat: the eaves cut square to the slope, then the rafters' line.
      let under = |across: f64, side: f64| {
        let top = Self::thatch_surface(frame, lift, across);

        (
          side * (across - THATCH_THICKNESS * sin),
          top - THATCH_THICKNESS * cos,
        )
      };

      points.push(under(east, 1.0));
      points.push((0.0, frame.rise()));
      points.push(under(west, -1.0));
      points
    };
    let outlines: Vec<Vec<(f64, f64)>> = (0..=rings).map(outline).collect();
    let skin: Vec<Vec<Vec3>> = outlines
      .iter()
      .enumerate()
      .map(|(ring, outline)| {
        let along = -half + half * 2.0 * real(ring) / real(rings);

        outline
          .iter()
          .map(|&(across, up)| frame.at(along, across, up))
          .collect()
      })
      .collect();

    if let (Some(first), Some(last)) = (outlines.first(), outlines.last()) {
      mesh.add(&loft(&skin, first, last), &made.roof, Shading::Soft);
    }

    if pieces_are_laid(detail) {
      self.thatch_straws(frame, lift, detail, &mut mesh);
    }

    if detail.shows(BLOCK_THICKNESS) {
      self.thatch_ridge(frame, lift, detail, &mut mesh);
    }

    mesh
  }

  /// The straw seen as straw: ends standing out of the eaves' faces and strands lying
  /// down the slopes.
  fn thatch_straws(&self, frame: &GableFrame, lift: f64, detail: Detail, mesh: &mut Mesh) {
    let mut tones = Tones::new(STRAW_TONES);
    let (half, length) = (frame.half_roof(), frame.slope_length());
    let ends = detail.count(nearest(half * 2.0 * ENDS_PER_METRE));
    let strands = detail.count(nearest(half * 2.0 * length * STRANDS_PER_SQUARE_METRE));
    let block = BLOCK_REACH.1 / frame.pitch.cos();

    for (side, turn) in [(-1.0, 0), (1.0, 1)] {
      let face = frame.slope_face(side, lift);

      for end in 0..ends {
        let chance = |what: usize| vary(SEEDS.1 + turn, end, what);
        let along = (chance(0) * 2.0 - 1.0) * (half - STRAW);
        let depth = -STRAW - chance(1) * (THATCH_THICKNESS - STRAW * 3.0);
        let proud = END_PROUD.0 + chance(2) * (END_PROUD.1 - END_PROUD.0);
        let straw = box_on(
          &face,
          (along - STRAW, along + STRAW),
          (-proud + RAGGED, RAGGED * 2.0),
          (depth - STRAW, depth + STRAW),
        );

        tones.put(&straw, chance(3));
      }

      for strand in 0..strands {
        let chance = |what: usize| vary(SEEDS.2 + turn, strand, what);
        let along = (chance(0) * 2.0 - 1.0) * (half - STRAW);
        let long = STRAND_LENGTH.0 + chance(1) * (STRAND_LENGTH.1 - STRAND_LENGTH.0);
        let from = RAGGED * 2.0 + chance(2) * (length - block - long - RAGGED * 2.0).max(0.0);
        let straw = box_on(
          &face,
          (along - STRAW, along + STRAW),
          (from, from + long),
          (-LUMP * 3.0, STRAND_PROUD),
        );

        tones.put(&straw, chance(3));
      }
    }

    tones.paint(mesh, &self.materials.roof, Shading::Flat);
  }

  /// The block ridge: an extra coat over the apex whose lower edges are cut in scallops,
  /// pinned down by two liggers a side with spars crossed between them.
  fn thatch_ridge(&self, frame: &GableFrame, lift: f64, detail: Detail, mesh: &mut Mesh) {
    let made = &self.materials;
    let half = frame.half_roof();
    let rings = nearest(half * 2.0 / SCALLOP).max(1) * SCALLOP_RINGS;
    let top = |across: f64| Self::thatch_surface(frame, lift, across);
    let outline = |ring: usize| -> Vec<(f64, f64)> {
      // The edge swings from its least reach to its most and back once a scallop.
      let phase = real(ring % SCALLOP_RINGS) / real(SCALLOP_RINGS);
      let swing = 1.0 - (phase * 2.0 - 1.0).abs();
      let reach = BLOCK_REACH.0 + (BLOCK_REACH.1 - BLOCK_REACH.0) * swing;
      let mut points: Vec<(f64, f64)> = (0..=BLOCK_PLACES)
        .map(|place| {
          let across = reach * (real(place) / real(BLOCK_PLACES) * 2.0 - 1.0);

          (across, top(across) + BLOCK_THICKNESS)
        })
        .collect();

      points.push((reach, top(reach) - LUMP * 2.0));
      points.push((0.0, top(0.0) - LUMP * 2.0));
      points.push((-reach, top(-reach) - LUMP * 2.0));
      points
    };
    let outlines: Vec<Vec<(f64, f64)>> = (0..=rings).map(outline).collect();
    let skin: Vec<Vec<Vec3>> = outlines
      .iter()
      .enumerate()
      .map(|(ring, outline)| {
        let along = -half + half * 2.0 * real(ring) / real(rings);

        outline
          .iter()
          .map(|&(across, up)| frame.at(along, across, up))
          .collect()
      })
      .collect();

    if let (Some(first), Some(last)) = (outlines.first(), outlines.last()) {
      mesh.add(
        &loft(&skin, first, last),
        &made.roof.toned(BLOCK_TONE),
        Shading::Soft,
      );
    }

    if !detail.shows(LIGGER) {
      return;
    }

    let hazel = made.roof.toned(HAZEL_TONE);
    let on = |along: f64, across: f64| {
      frame.at(along, across, top(across) + BLOCK_THICKNESS + LIGGER / 2.0)
    };
    let spars = nearest(half * 2.0 / SCALLOP).max(1) * 2;

    for side in [-1.0, 1.0] {
      for place in LIGGER_PLACES {
        mesh.add(
          &rod(on(-half, side * place), on(half, side * place), LIGGER),
          &hazel,
          Shading::Flat,
        );
      }

      for spar in 0..spars {
        let (from, to) = (
          -half + half * 2.0 * real(spar) / real(spars),
          -half + half * 2.0 * real(spar + 1) / real(spars),
        );
        let (near, far) = if spar % 2 == 0 {
          (LIGGER_PLACES[0], LIGGER_PLACES[1])
        } else {
          (LIGGER_PLACES[1], LIGGER_PLACES[0])
        };

        mesh.add(
          &rod(
            on(from, side * near) + Vec3::Y * LIGGER,
            on(to, side * far) + Vec3::Y * LIGGER,
            LIGGER,
          ),
          &hazel,
          Shading::Flat,
        );
      }
    }
  }
}

/// How many rings of the ridge's coat make one scallop: four, so its edge is cut as a
/// zigzag of straight runs.
const SCALLOP_RINGS: usize = 4;

/// How many places across the ridge's coat its surface is given: eight follow the
/// rounding of the apex.
const BLOCK_PLACES: usize = 8;
