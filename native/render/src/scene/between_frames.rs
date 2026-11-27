//! What is done to a scene between frames: the text shown over it, a model handed over
//! for the frame's loose things, how far off each level of detail is kept, and reading
//! back what culling left.

use models::LodChain;

use super::scene::Scene;
use crate::gpu::Gpu;
use crate::overlay::TextPanel;
use crate::render_error::RenderError;
use crate::things::ModelId;

/// The smallest share of the screen's size along each side the picture is drawn at: a
/// third, below which the picture brought up to the screen is plainly blurred.
pub const LEAST_RENDER_SCALE: f64 = 0.33;

impl Scene {
  /// Replaces the panels of text shown over the picture, sized for a display of `scale`
  /// pixels per CSS pixel: the window's own scale factor, 2 on a Retina display. No panels
  /// shows nothing.
  pub fn show_text(&mut self, gpu: &Gpu, panels: &[TextPanel], scale: f64) {
    self
      .overlay
      .show(gpu, panels, self.screen.width, self.screen.height, scale);
  }

  /// Draws the picture at `scale` of the screen's size along each side (0 to 1, 1 the
  /// screen's own), bringing it up to the screen's size in the last pass: a quarter of the
  /// pixels shaded at a half. A screen whose desktop is drawn at more pixels than its panel
  /// shows (a 4K panel driven at 6400 by 3600) loses nothing it could show at the panel's
  /// share.
  ///
  /// # Errors
  ///
  /// [`RenderError::Gpu`] if wgpu rejected a picture of the new size.
  pub fn set_render_scale(&mut self, gpu: &Gpu, scale: f64) -> Result<(), RenderError> {
    self.render_scale = scale.clamp(LEAST_RENDER_SCALE, 1.0);

    self.resize(gpu, self.screen)
  }

  /// How many copies of models, and how many triangles of them, the last frame drawn put
  /// into the picture once what the frame before hid was left out: read back from the GPU,
  /// blocking until it has finished. For a bench with no window, between frames; what a
  /// frame chose before culling is in its [`SceneReport`].
  ///
  /// # Errors
  ///
  /// Any error of waiting for the GPU or reading the counts back.
  pub fn kept_after_culling(&self, gpu: &Gpu) -> Result<(u64, u64), RenderError> {
    self.things.kept_after_culling(gpu)
  }

  /// Hands over a model for the frame's loose things to be drawn from
  /// (`SceneFrame::loose`), under the number they name it by. A number already taken keeps
  /// the model it has.
  ///
  /// # Errors
  ///
  /// [`RenderError::Gpu`] if wgpu rejected the upload.
  pub fn add_model(&mut self, gpu: &Gpu, id: ModelId, chain: &LodChain) -> Result<(), RenderError> {
    let store = self.things.store_mut();

    store.add(gpu, id, chain)?;
    store.pin(id);

    gpu.check_errors()
  }

  /// Sets how far off each level of detail of what stands on the land is kept: 1 changes
  /// level where the models were built to change, 2 keeps each level out to twice the
  /// distance (`ThingLevels::new`).
  pub fn set_detail(&mut self, detail: f64) {
    self.things.set_detail(detail);
    self.figure.set_detail(detail);
  }
}
