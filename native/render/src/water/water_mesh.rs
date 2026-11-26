//! The flat grid the water's surface is drawn as.

use rules::water_surface::WaterGrid;

use crate::narrow::narrow;
use crate::render_error::RenderError;

/// Half of the grid's cells lie each side of its middle.
const HALVES: f64 = 2.0;

/// The surface of the sea before the swell lifts it: a level grid of quads centred on its
/// own middle, ready to upload. Plain data, built without a GPU. Each frame it is set down
/// at the cell corner nearest the camera (`WaterGrid::snapped`), so its corners stay at
/// fixed places on the map and the swell does not shimmer under them.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterMesh {
  /// The corners, row by row from the north-west, `cells + 1` to a row: each as meters
  /// east and south of the grid's middle.
  pub corners: Vec<[f32; 2]>,
  /// The triangles, three corners each, two triangles to a cell, wound counter-clockwise
  /// seen from above, as the ground's are.
  pub indices: Vec<u16>,
}

impl WaterMesh {
  /// The mesh of `grid`: `cells` quads each way, each `across` by `along` meters.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`] when the grid has more corners than a 16-bit index
  /// can name: more than 255 cells a side.
  pub fn build(grid: &WaterGrid) -> Result<Self, RenderError> {
    let corner = |at: u32| {
      u16::try_from(at).map_err(|_| RenderError::UnsupportedWorld {
        what: "the water grid's cells along a side",
        found: grid.cells.to_string(),
        expected: "at most 255, so that 16 bits name every corner",
      })
    };
    let row = grid.cells.saturating_add(1);
    let middle = f64::from(grid.cells) / HALVES;
    let mut mesh = Self {
      corners: Vec::new(),
      indices: Vec::new(),
    };

    // The last corner's number is checked first, so that no arithmetic below can overflow.
    corner(row.saturating_mul(row).saturating_sub(1))?;

    for j in 0..row {
      for i in 0..row {
        mesh.corners.push([
          narrow((f64::from(i) - middle) * grid.across),
          narrow((f64::from(j) - middle) * grid.along),
        ]);
      }
    }

    for j in 0..grid.cells {
      for i in 0..grid.cells {
        let north_west = j * row + i;
        let south_west = north_west + row;

        for at in [
          north_west,
          south_west,
          north_west + 1,
          north_west + 1,
          south_west,
          south_west + 1,
        ] {
          mesh.indices.push(corner(at)?);
        }
      }
    }

    Ok(mesh)
  }
}
