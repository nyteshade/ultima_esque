//! What every generator offers.

use crate::model::Model;

use super::detail::Detail;
use super::lod_chain::LodChain;

/// Something that can be built as geometry at any level of detail.
pub trait Modelled {
  /// The thing as a model at one level of detail.
  fn model(&self, detail: Detail) -> Model;

  /// The thing at all four levels, at `quality` (1 is the stock budget).
  fn lods(&self, quality: f64) -> LodChain {
    LodChain::build(quality, |detail| self.model(detail))
  }
}
