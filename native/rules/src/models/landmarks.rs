//! The landmark models there are and which have window panes. Mirrors
//! `renderer/models/landmarks/catalog.js`.

use crate::interiors::climate::Climate;

/// What one landmark model is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LandmarkKind {
  /// True if the model has window panes, which are drawn with the window glass and glow
  /// after dark (`lamp_glow::window_glow`).
  pub glass: bool,
}

/// Every landmark model ID the terrain catalog names. Same entries as `LANDMARK_KINDS`
/// in catalog.js, in its order.
pub const LANDMARK_KINDS: [(&str, LandmarkKind); 9] = [
  ("cave", LandmarkKind { glass: false }),
  ("citadel", LandmarkKind { glass: false }),
  ("keep", LandmarkKind { glass: true }),
  ("menhir", LandmarkKind { glass: false }),
  ("ruins", LandmarkKind { glass: false }),
  ("shrine", LandmarkKind { glass: false }),
  ("town", LandmarkKind { glass: true }),
  ("village", LandmarkKind { glass: true }),
  ("waystone", LandmarkKind { glass: false }),
];

/// The climate a landmark is built for when none is given. Same value as
/// `DEFAULT_CLIMATE` in catalog.js.
pub const DEFAULT_CLIMATE: Climate = Climate::Temperate;

/// Says what a landmark model is, by the `model` of a landmark in the manifest. `None`
/// for an ID no builder knows, where `createLandmarkModels` in the JavaScript throws
/// `No landmark model for "<id>"`.
pub fn landmark_kind(id: &str) -> Option<LandmarkKind> {
  LANDMARK_KINDS
    .iter()
    .find(|(known, _)| *known == id)
    .map(|(_, kind)| *kind)
}

/// Names one built model: a landmark is built once for each climate it is met in, and
/// shared after that. With no climate given it is built for [`DEFAULT_CLIMATE`].
pub fn landmark_key(id: &str, climate: Option<Climate>) -> String {
  format!("{id}@{}", climate.unwrap_or(DEFAULT_CLIMATE).id())
}
