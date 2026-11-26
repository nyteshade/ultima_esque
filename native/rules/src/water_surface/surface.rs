//! Where the sea's surface is drawn. Mirrors `seaSurfaceAt` in
//! `renderer/water-surface.js`.

use super::swell::sea_rise_at;
use super::water_grid::WaterGrid;

/// How far the sea's surface stands above mean sea level at a point and a moment as it is
/// drawn, in meters: [`sea_rise_at`] at the corners of the cell of [`WaterGrid`] the point
/// is in, and straight between them across each of the cell's two triangles, which is how
/// a mesh joins its corners. A cell is some tens of meters across and the swell's shortest
/// wave under a hundred long, so the drawn surface stands up to a few centimeters off
/// [`sea_rise_at`] between corners: on a gentle beach that is the best part of a meter up
/// or down the sand. Whatever must sit in the surface that is seen (the foam at its edge, a
/// swimmer, a ring, a floe underfoot) asks this.
///
/// The grid's corners are at whole numbers of cells from the map's corner
/// ([`WaterGrid::snapped`] keeps them there, `WATER_CELLS` being even), and each cell is cut
/// from its south-west corner to its north-east, as `WaterMesh` in the render crate cuts
/// it. `x` and `z` are the point, in meters east and south; `seconds` is the time; `tide`
/// is how far the tide stands above mean sea level, in meters.
#[must_use]
pub fn sea_surface_at(
  x: f64,
  z: f64,
  seconds: f64,
  tide: f64,
  width_of_map: f64,
  depth_of_map: f64,
) -> f64 {
  let grid = WaterGrid::of(width_of_map, depth_of_map);
  let west = (x / grid.across).floor();
  let north = (z / grid.along).floor();
  // How far into its cell the point is, 0-1 each way.
  let east = x / grid.across - west;
  let south = z / grid.along - north;
  let corner = |i: f64, j: f64| {
    sea_rise_at(
      (west + i) * grid.across,
      (north + j) * grid.along,
      seconds,
      tide,
      width_of_map,
      depth_of_map,
    )
  };

  // The north-west triangle of the cell, then the south-east one.
  if east + south <= 1.0 {
    let north_west = corner(0.0, 0.0);

    return north_west
      + (corner(1.0, 0.0) - north_west) * east
      + (corner(0.0, 1.0) - north_west) * south;
  }

  let south_east = corner(1.0, 1.0);

  south_east
    + (corner(0.0, 1.0) - south_east) * (1.0 - east)
    + (corner(1.0, 0.0) - south_east) * (1.0 - south)
}
