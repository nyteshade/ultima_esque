//! One line of the catalog.

use crate::detail::LodChain;

/// One model in the catalog: what it is called and what it costs.
#[derive(Debug, Clone, PartialEq)]
pub struct CatalogEntry {
  /// Its name: the area it belongs to, a slash, and its own name (`prop/broadleaf_a`,
  /// `furniture/table`, `building/cottage`).
  pub name: String,
  /// How many triangles it has at each level of detail, nearest first.
  pub triangles: [usize; 4],
  /// How many triangles it has at each rung a renderer walks (the four levels and the
  /// rung between each two, see [`LodChain::rung`]), nearest first.
  pub rungs: [usize; LodChain::RUNGS],
  /// Its width (x), height (y) and depth (z) at the nearest level, in metres.
  pub size: [f64; 3],
}
