//! The roof over a building.

use crate::mesh::Surface;

/// Which way a gabled roof's ridge runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RidgeAxis {
  /// East–west: the gables are the east and west walls.
  AlongX,
  /// North–south: the gables are the front and the back.
  AlongZ,
}

/// The form of a roof.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RoofForm {
  /// Two slopes meeting at a ridge, with a triangle of wall under each end.
  Gable {
    /// Which way the ridge runs.
    ridge: RidgeAxis,
    /// How steep the slopes are, in degrees from level.
    pitch_degrees: f64,
  },
  /// Four slopes meeting at a point or a short ridge: the cap of a square tower.
  Hip {
    /// How steep the slopes are, in degrees from level.
    pitch_degrees: f64,
  },
  /// A cone: the cap of a round tower.
  Cone {
    /// How steep the cone is, in degrees from level.
    pitch_degrees: f64,
  },
  /// A flat roof behind a low plain parapet, as mud-brick houses have in dry country.
  Flat,
  /// A flat roof behind a toothed parapet of merlons and gaps, to be fought from.
  Battlements,
  /// No roof: the walls stand open to the sky, as a ruin's do.
  Open,
}

/// A building's roof: its form and what it is covered with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Roof {
  /// Its form.
  pub form: RoofForm,
  /// What it is covered with: thatch, tile, timber shingle (wood) or stone.
  pub cover: Surface,
}

/// Pitch of a thatched roof, in degrees. Thatch needs 45° or steeper to shed rain before
/// it soaks in; 50 is the usual figure for long straw.
pub const THATCH_PITCH: f64 = 50.0;

/// Pitch of a tiled or slated roof, in degrees: plain clay tiles are laid at 40° or more.
pub const TILE_PITCH: f64 = 42.0;

/// Pitch of a tower's pointed cap, in degrees. Same proportion as `tower` in
/// `renderer/models/landmarks/parts.js`, whose cone is two radii tall over a base of 1.2
/// radii: atan(2 / 1.2) = 59°, rounded to 60.
pub const SPIRE_PITCH: f64 = 60.0;
