//! Everything that talks to the GPU: the device, the frame's passes, the ground, the avatar,
//! the sky, the water, the shadows, the last steps of a frame and the overlay.
//!
//! This file is the index: one line per file or folder, each holding the one thing it is named
//! for. What needs no GPU (chunk coordinates, meshes and the threads that build them, the
//! chunk cache, the figure's solids and joints, the camera, text layout, the ground each
//! shadow map covers, the weights of the glow) is plain and tested in `tests/`. The rules the picture follows (ground colour, daylight, the figure's parts
//! and pose) are in the `rules` crate; this crate only draws what they answer.
//!
//! - `gpu/`: [`Gpu`], the device and queue, made in one place with the error handler installed.
//! - `render_error.rs`: [`RenderError`], every way drawing can fail.
//! - `camera/`: [`Camera`] and [`Frustum`], where the picture is taken from and what it sees.
//! - `terrain/`: the ground. [`ChunkGrid`], [`ChunkCoord`], [`ChunkPlacement`], [`ChunkMesh`],
//!   [`ChunkBuilder`], [`UploadQueue`], [`ChunkCache`], [`TerrainVertex`], [`chunk_index`],
//!   the coarser levels far chunks are drawn with: [`detail_index`], [`detail_error`], how
//!   far the ground reaches: [`GroundReach`], and the horizon beyond: [`HorizonMesh`].
//!   The grain laid over it: [`rock_grain_pixel`], [`sand_grain_pixel`],
//!   [`soil_grain_pixel`], [`detail_map`], [`GrainSpans`].
//! - `detail/`: [`DetailChooser`], [`ViewScale`] and [`HazeClarity`], the level of detail a
//!   thing is drawn with from its size on screen and what the haze leaves of it.
//! - `life/`: people, animals, birds and fish, drawn by instance on their bones.
//!   [`Living`], [`LivingPose`], [`BoneTurn`], [`bone_matrices`], [`rest_matrices`],
//!   [`LifeGpuVertex`].
//! - `flame/`: the flame drawn at each of the frame's lamps that has one.
//! - `figure/`: the avatar. [`FigureMesh`], [`FigureVertex`], [`FigurePlacement`], [`Solid`],
//!   [`joint_transforms`].
//! - `overlay/`: panels of text over the picture in a built-in font. [`TextPanel`],
//!   [`PanelCorner`], [`PanelStyle`], [`OverlayQuad`], [`layout_panels`], [`glyph_bits`],
//!   [`missing_glyph_bits`], [`font_characters`].
//! - `scene/`: [`Scene`], one frame's picture, with [`SceneFrame`], [`SceneAir`],
//!   [`SceneWater`], [`GroundReadiness`], [`SceneReport`] and [`TargetShape`].
//! - `shadow/`: the sun's four shadow maps. [`ShadowCascade`], [`shadow_cascades`],
//!   [`shadow_reach`], [`GroundSpan`], [`CASCADE_COUNT`], [`CASCADE_RATIO`].
//! - `sky/`: the dome, the stars, the haze, the sun and the moon.
//! - `things/`: what stands on the land, each model uploaded once and every copy drawn by
//!   instance. [`ThingSource`], [`ChunkThings`], [`PlacedThing`], [`LooseThing`], [`ModelId`],
//!   [`ThingVertex`], [`ThingInstance`], [`ThingLevels`], [`LevelFade`], [`LevelDraw`].
//! - `grass/`: grass, wildflowers and crops round the avatar, each patch's clumps built on
//!   other threads and drawn by instance. [`GrassFocus`], [`GrassTier`], [`PatchKey`],
//!   [`FarBlocks`], [`CellBuilder`], [`BuiltCell`], [`CellKey`], [`CoverInstance`],
//!   [`ClumpVertex`], [`clump_vertices`], [`cover_fade`], [`clump_fade`], [`kept_share`],
//!   [`widening`], [`cell_share`], [`CellSight`], [`blade_pixels`], [`seen_share`],
//!   [`clump_overhang`].
//! - `water/`: the sea's surface, a diver's bubbles and the rings on the water.
//!   [`SeaFigures`], [`WaterMesh`], [`BubbleMesh`], [`RingMesh`], [`BubbleInstance`],
//!   [`RingInstance`], [`mip_chain`].
//! - `weather/`: the clouds and their shadows, rain and snow, lightning, the rainbow, the
//!   aurora, shooting stars and chimney smoke. [`SceneWeather`] with [`CloudSky`],
//!   [`SceneFalling`], [`SceneBolt`], [`SceneSmoke`] and [`SmokePuff`]; [`DropInstance`],
//!   [`PuffInstance`], [`AuroraVertex`], [`bolt_corners`], [`aurora_ray_texels`],
//!   [`cloud_map_place`] and [`cloud_map_per_meter`].
//! - `gate/`: the gates of light at the waystones. [`GateOval`], [`OvalMesh`],
//!   [`GateInstance`].
//! - `post/`: soft shadow, glow, the tone curve and the veil a crossing fades through.
//!   [`BloomKernel`].
//! - `target/`: [`OffscreenTarget`], [`WindowSurface`] and [`WindowFrame`], what a scene is
//!   drawn into.
//! - `pass_timer/`: [`PassTimer`], [`TimedPass`], [`FrameTimes`] and [`PassTime`], the GPU
//!   time of each part of a frame.
//! - `picture/`: reading a drawn picture back and writing it as a PNG.
//! - `narrow.rs`: [`narrow`], the one place a double becomes an `f32`.
//! - `shader_source.rs`: `shader_module`, which writes Rust constants into WGSL.
//! - `srgb.rs` and `srgb.wgsl`: the sRGB curve as shaders read it, both ways.
//! - `worker_priority.rs`: [`yield_to_the_frame`], which keeps the builder threads behind
//!   the frame's own.

mod camera;
mod detail;
mod figure;
mod flame;
mod gate;
mod gpu;
mod grass;
mod life;
mod narrow;
mod overlay;
mod pass_timer;
mod picture;
mod post;
mod render_error;
mod scene;
mod shader_source;
mod shadow;
mod sky;
mod srgb;
mod target;
mod terrain;
mod things;
mod water;
mod weather;
mod worker_priority;

pub use camera::{Camera, Frustum};
pub use detail::{DetailChooser, HazeClarity, ViewScale};
pub use figure::{FigureMesh, FigurePlacement, FigureVertex, Solid, joint_transforms};
pub use gate::{GateInstance, GateOval, OvalMesh};
pub use gpu::Gpu;
pub use grass::{
  BlocksStep, BuiltCell, CellBuilder, CellKey, CellSight, ClumpVertex, CoverInstance, FAR_KEPT,
  FAR_REACH_RADII, FarBlocks, GONE_BELOW_BLADE_PIXELS, GrassFocus, GrassTier, PatchKey, THIN_SHARE,
  WHOLE_FROM_BLADE_PIXELS, blade_pixels, cell_share, clump_fade, clump_overhang, clump_vertices,
  cover_fade, kept_share, seen_share, widening,
};
pub use life::{BoneTurn, LifeGpuVertex, Living, LivingPose, bone_matrices, rest_matrices};
pub use narrow::narrow;
pub use overlay::{
  OverlayQuad, PanelCorner, PanelStyle, TextPanel, font_characters, glyph_bits, layout_panels,
  missing_glyph_bits,
};
pub use pass_timer::{FrameTimes, PassTime, PassTimer, TimedPass};
pub use post::BloomKernel;
pub use render_error::RenderError;
pub use scene::{
  GroundReadiness, LEAST_RENDER_SCALE, Lamp, LitRoom, MOST_LAMPS, MOST_OUTDOOR_LAMPS, MOST_ROOMS,
  Scene, SceneAir, SceneFrame, SceneReport, SceneWater, TargetShape,
};
pub use shadow::{
  CASCADE_COUNT, CASCADE_RATIO, GroundSpan, ShadowCascade, shadow_cascades, shadow_reach,
};
pub use target::{OffscreenTarget, WindowFrame, WindowSurface};
pub use terrain::{
  BuiltMesh, COARSER_LEVELS, ChunkBuilder, ChunkCache, ChunkCoord, ChunkGrid, ChunkMesh,
  ChunkPlacement, DETAIL_MAP_CHANNELS, DETAIL_MAP_TEXELS, DETAIL_STRIDES, GrainSpans, GroundReach,
  HorizonMesh, ROCK_GRAIN_TEXELS, SAND_GRAIN_TEXELS, SLOPE_GAIN, SLOPE_ZERO, SOIL_GRAIN_TEXELS,
  TerrainVertex, UploadQueue, chunk_index, detail_error, detail_index, detail_map,
  has_detail_level, rock_grain_pixel, sand_grain_pixel, slope_byte, soil_grain_pixel,
};
pub use things::{
  ChunkThings, GONE_BELOW_PIXELS, GRAIN_CHANNELS, GRAIN_FLAT_SLOPE, GRAIN_RELIEF_METERS,
  GRAIN_SLOPE_GAIN, GRAIN_TEXELS, LEVEL_FADE_SECONDS, LevelDraw, LevelFade, LooseThing, ModelId,
  PlacedThing, THING_LEVELS, ThingInstance, ThingLevels, ThingSource, ThingVertex,
  WHOLE_FROM_PIXELS, distance_to_turned_box, grain_picture, grain_pixel, grain_span, has_grain,
};
pub use water::{
  BubbleInstance, BubbleMesh, RingInstance, RingMesh, SeaFigures, WaterMesh, mip_chain,
};
pub use weather::{
  AuroraVertex, CloudSky, DropInstance, PuffInstance, SceneBolt, SceneFalling, SceneSmoke,
  SceneWeather, SmokePuff, aurora_ray_texels, bolt_corners, cloud_map_per_meter, cloud_map_place,
};
pub use worker_priority::yield_to_the_frame;
