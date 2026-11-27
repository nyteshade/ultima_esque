//! Choosing the cells a frame draws, and how many clumps of each.

use rules::grass::{BLADE_WIDTH, COVER_KINDS};
use world::js_number::{hypot3, to_uint32};
use world::wrap::{nearest_wrapped_delta, wrap_coord};

use super::grass_renderer::{CellDraw, GrassRenderer};
use super::pipelines::GrassValues;
use crate::camera::{Camera, Frustum};
use crate::gpu::Gpu;
use crate::grass::cell_share::{CellSight, cell_share};
use crate::grass::clump_fade::{kept_share, widening};
use crate::grass::grass_focus::GrassFocus;
use crate::narrow::narrow;
use crate::render_error::RenderError;
use crate::scene::{GroundReadiness, SceneReport};

/// Corners of a triangle.
const CORNERS: u32 = 3;

/// The middle of a patch is this share of its side from its corner, and of its heights
/// from its lowest.
const HALVES: f64 = 2.0;

/// What a frame's ground cover is chosen for.
pub(crate) struct GrassView<'frame> {
  /// Where ground cover grows round, or `None` to draw none.
  pub(crate) focus: Option<GrassFocus>,
  /// Where the picture is taken from.
  pub(crate) camera: &'frame Camera,
  /// What the camera sees.
  pub(crate) frustum: &'frame Frustum,
  /// The picture's height, in pixels.
  pub(crate) picture_height_pixels: f64,
  /// The picture's width over its height.
  pub(crate) aspect: f64,
  /// Whether to wait for every cell within range.
  pub(crate) readiness: GroundReadiness,
}

impl GrassRenderer {
  /// Gets the frame's ground cover ready: follows the focus (`GrassRenderer::take_in`),
  /// chooses the patches that are in view and not wholly faded, and of each as many clumps
  /// as show there, and tells the shader where the focus and the camera are. Adds what it
  /// did to `report`.
  ///
  /// # Errors
  ///
  /// As `GrassRenderer::take_in`.
  pub(crate) fn prepare(
    &mut self,
    gpu: &Gpu,
    view: &GrassView<'_>,
    report: &mut SceneReport,
  ) -> Result<(), RenderError> {
    self.blade_draws.clear();
    self.flower_draws.clear();

    let Some(focus) = view.focus else {
      return Ok(());
    };
    let camera = view.camera;
    let (width, depth) = self.map_meters;
    // The focus at its copy nearest the camera, so that the cells round it are the ones
    // the camera sees whichever lap of the map either is on.
    let from_camera = [
      nearest_wrapped_delta(focus.east_meters, camera.east_meters, width),
      nearest_wrapped_delta(focus.south_meters, camera.south_meters, depth),
    ];
    let near = [
      camera.east_meters + from_camera[0],
      camera.south_meters + from_camera[1],
    ];

    report.grass_cells_built += self.take_in(gpu, near, view.readiness)?;

    let sight = CellSight {
      focus: near,
      eye: [
        camera.east_meters,
        camera.height_meters,
        camera.south_meters,
      ],
      picture_height_pixels: view.picture_height_pixels,
      half_height_tangent: Camera::half_extents(view.aspect).1,
    };

    for (patch, cell) in &self.held {
      let Some(instances) = &cell.instances else {
        continue;
      };
      let (tier, key) = *patch;
      let [column, row] = key.map(f64::from);
      let [west, north] = [column * self.cell.width, row * self.cell.depth];
      let [half_wide, half_deep] = tier.span_meters(self.cell).map(|side| side / HALVES);
      let tall = (cell.high - cell.low) / HALVES;

      // The ball round the patch's box, and as far again as its clumps reach beyond their
      // roots at their widest.
      if !view.frustum.intersects_ball(
        [
          narrow(west + half_wide - camera.east_meters),
          narrow(cell.low + tall),
          narrow(north + half_deep - camera.south_meters),
        ],
        narrow(hypot3(half_wide, tall, half_deep) + self.overhang * widening(0.0)),
      ) {
        continue;
      }

      let ranks = tier.ranks();

      for (kind, range) in COVER_KINDS.iter().zip(&cell.ranges) {
        // A crop is drawn with the clump grass is, larger.
        let corners = if kind.flowers {
          self.flowers.corners
        } else {
          self.blades.corners
        };
        let widest = BLADE_WIDTH * (kind.scale[0] + kind.scale[1]);
        let share = kept_share(cell_share(
          *patch, self.cell, cell.low, cell.high, widest, &sight,
        ));
        // The patch holds the clumps of its tier's ranks, in the order of their ranks:
        // those below the share kept are the first so many of them.
        let standing = ((share - ranks.start) / (ranks.end - ranks.start)).clamp(0.0, 1.0);
        let count = f64::from(range.end - range.start);
        // A share of at most a few thousand clumps, rounded up to a whole one.
        let kept = to_uint32((count * standing).ceil()).min(range.end - range.start);

        if kept == 0 {
          continue;
        }

        let draw = CellDraw {
          instances: instances.clone(),
          range: range.start..range.start + kept,
        };

        if kind.flowers {
          self.flower_draws.push(draw);
        } else {
          self.blade_draws.push(draw);
        }

        report.grass_clumps_drawn += kept;
        report.grass_triangles_drawn += u64::from(kept) * u64::from(corners / CORNERS);
        report.triangles_drawn += u64::from(kept) * u64::from(corners / CORNERS);
        report.draw_calls += 1;
      }
    }

    // The camera's place as every shader has it (`FrameUniform::write`), split into its
    // cell and where it is within it.
    let place = [
      wrap_coord(camera.east_meters, width),
      wrap_coord(camera.south_meters, depth),
    ];
    let cell = [
      (place[0] / self.cell.width).floor(),
      (place[1] / self.cell.depth).floor(),
    ];
    let [cells_across, cells_down] = self.cells_across;

    gpu.queue.write_buffer(
      &self.pipeline.values,
      0,
      bytemuck::bytes_of(&GrassValues {
        focus: [
          narrow(from_camera[0]),
          narrow(from_camera[1]),
          if focus.trodden { 1.0 } else { 0.0 },
          0.0,
        ],
        camera_cell: [
          narrow(cell[0]),
          narrow(cell[1]),
          narrow(cells_across),
          narrow(cells_down),
        ],
        within: [
          narrow(place[0] - cell[0] * self.cell.width),
          narrow(place[1] - cell[1] * self.cell.depth),
          0.0,
          0.0,
        ],
      }),
    );

    Ok(())
  }
}
