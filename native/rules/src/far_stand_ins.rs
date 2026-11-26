//! What stands in for a tree seen from far away: which shape, how tall, what colour and
//! where. Mirrors `renderer/far-stand-ins.js`.

use world::{Manifest, PropRecord, WorldSampler};

use crate::color::{Rgb, scale, srgb_to_linear};

/// The shape of a stand-in. Each is one meter tall with its base on the ground, and is
/// scaled by the tree's height in every direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandInShape {
  /// A cone, for a conifer. `'spire'` in far-stand-ins.js.
  Spire,
  /// A ball on a short trunk's worth of air, for any other tree. `'ball'` there.
  Ball,
}

impl StandInShape {
  /// The shape's name as far-stand-ins.js spells it.
  pub fn id(self) -> &'static str {
    match self {
      Self::Spire => "spire",
      Self::Ball => "ball",
    }
  }
}

/// What stands in for one kind of tree. Mirrors the `StandIn` typedef in
/// far-stand-ins.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StandIn {
  /// The part of a model's ID that marks it as this kind of tree.
  pub named: &'static str,
  /// The shape drawn.
  pub shape: StandInShape,
  /// How tall the stand-in is at scale 1, in meters.
  pub height: f64,
  /// Its colour, as sRGB bytes.
  pub color: [u8; 3],
}

/// Which stand-in each tree model uses. The first whose name the model's ID holds is the
/// one, so the snowy conifer comes before the plain. Same table as `STAND_INS` in
/// far-stand-ins.js, in its order; the colours are its `#55705f`, `#2c5238`, `#3a7a30`,
/// `#4c8431`, `#7a9442` and `#4f8a3c`.
pub const STAND_INS: [StandIn; 6] = [
  StandIn {
    named: "conifer_snow",
    shape: StandInShape::Spire,
    height: 8.5,
    color: [0x55, 0x70, 0x5f],
  },
  StandIn {
    named: "conifer",
    shape: StandInShape::Spire,
    height: 8.5,
    color: [0x2c, 0x52, 0x38],
  },
  StandIn {
    named: "jungle",
    shape: StandInShape::Ball,
    height: 13.0,
    color: [0x3a, 0x7a, 0x30],
  },
  StandIn {
    named: "palm",
    shape: StandInShape::Ball,
    height: 8.0,
    color: [0x4c, 0x84, 0x31],
  },
  StandIn {
    named: "acacia",
    shape: StandInShape::Ball,
    height: 6.5,
    color: [0x7a, 0x94, 0x42],
  },
  StandIn {
    named: "broadleaf",
    shape: StandInShape::Ball,
    height: 7.5,
    color: [0x4f, 0x8a, 0x3c],
  },
];

/// One tree's stand-in as it is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FarStandIn {
  /// East of the chunk's corner, in meters.
  pub x: f64,
  /// Height of its foot, in meters.
  pub y: f64,
  /// South of the chunk's corner, in meters.
  pub z: f64,
  /// Its height, in meters, which the unit-tall shape is scaled by in every direction.
  pub size: f64,
  /// Its colour, as linear light: the kind's colour made darker or lighter by the tree's
  /// own tint. The sRGB curve goes through `Math.pow`, so a channel can differ from
  /// JavaScript's in the last place.
  pub color: Rgb,
}

/// Says what stands in for a model from far away, by its ID in the manifest. `None` for a
/// model that is no tree, which is not seen from afar.
pub fn stand_in_for(id: &str) -> Option<&'static StandIn> {
  STAND_INS.iter().find(|kind| id.contains(kind.named))
}

/// Says where one tree's stand-in is and how large: in the tree's place, in the chunk in
/// column `cx` and row `cy`, and at its size. `kind` is what [`stand_in_for`] says of the
/// tree's model.
pub fn far_stand_in(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  cx: i32,
  cy: i32,
  record: &PropRecord,
  kind: &StandIn,
) -> FarStandIn {
  let chunk_tiles = f64::from(manifest.chunk_tiles);
  let ts = manifest.tile_size_meters;
  let span = chunk_tiles * ts;
  let tx = (f64::from(cx) + record.local_x) * chunk_tiles;
  let ty = (f64::from(cy) + record.local_z) * chunk_tiles;

  FarStandIn {
    x: record.local_x * span,
    y: sampler.height_at(tx, ty) * ts,
    z: record.local_z * span,
    size: kind.height * record.scale,
    color: scale(srgb_to_linear(kind.color), record.tint),
  }
}
