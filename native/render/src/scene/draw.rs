//! The passes that draw a frame.

use super::depth_buffer::DepthBuffer;
use super::scene::Scene;
use crate::pass_timer::{FrameTiming, SpanPart, TimedPass, writes_of};
use crate::shadow::CASCADE_COUNT;

impl Scene {
  /// Begins the one pass that draws the picture as light: it starts from the backdrop's
  /// colour with nothing nearer than infinity, and when it ends the samples of each pixel
  /// are averaged into the picture the later steps read.
  ///
  /// The ground, the avatar, the sky and the water are all drawn in this one pass. The
  /// picture holds several samples a pixel of half-precision colour and of depth, a quarter
  /// of a gigabyte and an eighth at the display's size, and a pass that ends must write its
  /// samples out for the next to read back in: drawn as four passes, as they were, that was
  /// three such round trips a frame, which cost more than the drawing. Within one pass the
  /// GPU keeps the samples by it, and only the averaged picture and the depth leave it.
  fn picture_pass<'encoder>(
    &self,
    encoder: &'encoder mut wgpu::CommandEncoder,
    timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
  ) -> wgpu::RenderPass<'encoder> {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("picture pass"),
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: &self.picture.samples,
        depth_slice: None,
        resolve_target: Some(&self.picture.resolved),
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Clear(self.backdrop),
          // Only the averaged picture is read afterwards.
          store: wgpu::StoreOp::Discard,
        },
      })],
      depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
        view: &self.depth.view,
        depth_ops: Some(wgpu::Operations {
          load: wgpu::LoadOp::Clear(DepthBuffer::FARTHEST),
          // The soft-shadow pass reads the depth afterwards.
          store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
      }),
      timestamp_writes,
      occlusion_query_set: None,
      multiview_mask: None,
    });

    pass.set_bind_group(0, &self.frame.bind_group, &[]);

    pass
  }

  /// Records every pass of the frame into `encoder`, ending with the one that draws into
  /// `target`: the four shadow maps; the ground, what stands on it, the avatar, the sky, the gates and the water as
  /// light, in one pass; soft shadow and glow; then the picture for the screen with the
  /// overlay over it. Each part
  /// is timed when `timing` is given (see `PassTimer`). `target` must be a view of the
  /// target this scene was made for. `between` is called with the encoder after each part
  /// but the last, and may hand what is recorded so far to the GPU and put a fresh encoder
  /// in its place.
  ///
  /// The window and the picture file both come through here, so they draw the same frame.
  pub(crate) fn draw(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    timing: Option<&FrameTiming<'_>>,
    between: &mut dyn FnMut(&mut wgpu::CommandEncoder),
  ) {
    self.draw_picture(encoder, timing, between);
    between(encoder);
    self.draw_output(encoder, target, timing);
  }

  /// Records every pass of the frame but the last: everything [`Scene::draw`] records up to
  /// the picture for the screen, which needs nothing from the screen. A window records and
  /// submits this before it asks the display for a frame to draw into, so the GPU is at
  /// work on the frame while the display hands one over.
  pub(crate) fn draw_picture(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    timing: Option<&FrameTiming<'_>>,
    between: &mut dyn FnMut(&mut wgpu::CommandEncoder),
  ) {
    for cascade in 0..CASCADE_COUNT {
      if let Some(mut pass) = self.shadows.begin_pass(encoder, cascade, timing) {
        self.terrain.draw_casters(&mut pass, cascade);
        self.things.draw_casters(&mut pass, cascade);
        self.figure.draw_caster(&mut pass);
      }

      between(encoder);
    }

    // What the last frame's surfaces hid is left out of the picture before it is drawn.
    self.things.cull(encoder, timing);
    between(encoder);

    {
      let mut pass = self.picture_pass(
        encoder,
        writes_of(timing, TimedPass::Picture, SpanPart::Whole),
      );

      self.terrain.draw(&mut pass, &self.sea);
      self.things.draw(&mut pass);
      self.grass.draw(&mut pass);
      self.figure.draw(&mut pass);

      // The sky is drawn at the farthest depth and passes only where nothing nearer was
      // drawn, so the GPU shades it for the pixels of the picture that show sky and no
      // others. Under the sea no sky shows: where nothing was drawn the backdrop is already
      // the water's own colour.
      if !self.under_sea {
        self.sky.draw(&mut pass);
        // The aurora, shooting stars, the bolt and the rainbow, behind whatever is laid
        // over the sky later.
        self.weather.draw_sky(&mut pass);
      }

      // The flames of the lamps: light added to what is there, the sky too, so after it.
      self.flames.0.draw(&mut pass, self.flames.1);

      // The gates are light added to what is there, the sky too. Neither they nor the water
      // write depth, so whichever is nearer the eye is drawn last. A gate stands on dry
      // land: from above the sea no water lies between it and the eye, and the sea beyond
      // it must not be laid over its light; from under the sea the surface is always
      // between, and dims it.
      if self.under_sea {
        self.gates.draw(&mut pass);
      }

      // After everything solid, since it is see-through: the bed, the avatar and the sky
      // show through it.
      self.water.draw(&mut pass, &self.sea);

      if !self.under_sea {
        self.gates.draw(&mut pass);
      }

      // Last, laid over everything else: the clouds, which seen from above lie over the
      // sea; chimney smoke; and the rain, nearest the eye of all.
      self.weather.draw_over(&mut pass);
    }

    between(encoder);
    self.occlusion.draw(encoder, &self.frame, timing);
    between(encoder);
    // The picture's depth is what the next frame culls by.
    self.things.remember_surfaces(encoder, timing);
    between(encoder);
    self.bloom.draw(encoder, timing);
  }

  /// Records the last pass of the frame: the picture for the screen, with the overlay over
  /// it, into `target`.
  pub(crate) fn draw_output(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    timing: Option<&FrameTiming<'_>>,
  ) {
    let mut pass = self.output.begin(encoder, target, timing);

    pass.set_bind_group(0, &self.frame.bind_group, &[]);
    self.overlay.draw(&mut pass);
  }
}
