//! What one frame shows.

use super::ground_readiness::GroundReadiness;
use super::scene_air::SceneAir;
use super::scene_water::SceneWater;
use crate::camera::Camera;
use crate::figure::FigurePlacement;
use crate::grass::GrassFocus;
use crate::things::LooseThing;

/// Everything [`crate::Scene::prepare`] is told about the frame to draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneFrame<'frame> {
  /// Where the picture is taken from.
  pub camera: &'frame Camera,
  /// The hour's light, the weather's haze and how far the view reaches.
  pub air: &'frame SceneAir,
  /// The sea and the rivers: the tide, the waves and what a swimmer has left on them.
  pub water: &'frame SceneWater<'frame>,
  /// The avatar, or `None` to leave it out: free flight, or looking through its eyes.
  pub figure: Option<&'frame FigurePlacement>,
  /// Things the frame itself places: a door on its hinges, a mill's sails, a model looked
  /// at alone. What stands in the chunks needs no mention here.
  pub loose: &'frame [LooseThing],
  /// Where grass, flowers and crops grow round, or `None` to leave them out: bare ground
  /// for comparison, or a model looked at alone.
  pub grass: Option<GrassFocus>,
  /// Whether to wait for the ground.
  pub ground: GroundReadiness,
}
