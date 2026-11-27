//! What one frame shows.

use super::ground_readiness::GroundReadiness;
use super::lamp::Lamp;
use super::lit_room::LitRoom;
use super::scene_air::SceneAir;
use super::scene_water::SceneWater;
use crate::camera::Camera;
use crate::figure::FigurePlacement;
use crate::gate::GateOval;
use crate::grass::GrassFocus;
use crate::life::Living;
use crate::things::LooseThing;
use crate::weather::SceneWeather;

/// Everything [`crate::Scene::prepare`] is told about the frame to draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneFrame<'frame> {
  /// Where the picture is taken from.
  pub camera: &'frame Camera,
  /// The hour's light, the weather's haze and how far the view reaches.
  pub air: &'frame SceneAir,
  /// The sea and the rivers: the tide, the waves and what a swimmer has left on them.
  pub water: &'frame SceneWater<'frame>,
  /// The clouds and their shadows, what falls, the lights that cross the sky, chimney
  /// smoke and how wet the ground is.
  pub weather: &'frame SceneWeather<'frame>,
  /// The avatar, or `None` to leave it out: free flight, or looking through its eyes.
  pub figure: Option<&'frame FigurePlacement>,
  /// Everyone and everything else alive the frame shows: townsfolk, travellers, herds,
  /// birds, fish, a camp's flame.
  pub life: &'frame [Living],
  /// Things the frame itself places: a door on its hinges, a mill's sails, a model looked
  /// at alone. What stands in the chunks needs no mention here.
  pub loose: &'frame [LooseThing],
  /// The gates of light that stand open at the waystones. None by day.
  pub gates: &'frame [GateOval],
  /// How far the whole picture is faded to the dark a crossing between gates passes
  /// through, 0 clear to 1 dark (`GateTravelStep::dark`). The overlay stays over it.
  pub dark: f64,
  /// Where grass, flowers and crops grow round, or `None` to leave them out: bare ground
  /// for comparison, or a model looked at alone.
  pub grass: Option<GrassFocus>,
  /// Whether to wait for the ground.
  pub ground: GroundReadiness,
  /// The lamps that shine, the nearest to the camera first: flames, street lamps and the
  /// day at rooms' openings.
  pub lamps: &'frame [Lamp],
  /// The insides of the rooms near the camera, the nearest first, which `lamps` name.
  pub rooms: &'frame [LitRoom],
}
